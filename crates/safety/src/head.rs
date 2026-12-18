//! The state of one head between frames: where it can be, where it goes, and when its light is
//! surely dark (FR-005, FR-009, FR-011, FR-012, FR-014, research R-3, R-7).

use aim::{Head, PanTilt};

use crate::frame::Millis;
use crate::keep_out::{blocking_zone, cut, escape};
use crate::region::{PanTiltBox, UPDATE_MS, hits, shrink, travel_ms};
use crate::report::{Cause, Reason};
use crate::tables::{FixtureTable, Rule, ZoneTable};

/// What one frame sends for a head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    /// Pan and tilt DMX values to send.
    pub send: (u16, u16),
    /// Why pan and tilt differ from the request.
    pub moved: Option<Reason>,
    /// Why the light is dark; `None` lets the requested values through.
    pub dark: Option<Reason>,
}

/// One head between frames.
#[derive(Debug, Clone)]
pub(crate) struct HeadState {
    /// Every position the head can have at the time of the last frame.
    pub region: PanTiltBox,
    /// The last position sent; `None` while the position is unknown and nothing was aimed yet.
    pub target: Option<PanTilt>,
    /// From this time the head is surely at `target`.
    pub settled_at: Millis,
    /// The box the head could be in when `target` was sent, and the time it was sent: the
    /// region shrinks from it toward the target as time passes.
    pub moved_from: PanTiltBox,
    pub moved_at: Millis,
    /// The target before `target`, which the head moves toward until the frame arrives.
    pub moved_toward: Option<PanTilt>,
    /// The position was unknown at the last commit (start-up, reset, venue change): dark until
    /// the head has surely arrived.
    pub uncertain: bool,
    /// Since when the dark value goes out; `None` while lit.
    pub dark_since: Option<Millis>,
    /// Why the light is dark; kept until the head has settled (research R-7).
    pub dark_for: Option<Reason>,
    /// The pan and tilt DMX values last sent; `None` before the first frame.
    pub held: Option<(u16, u16)>,
    /// The region the zone answers belong to.
    cached: Option<PanTiltBox>,
    /// Per zone: a beam of the cached region can reach it. Sized once, so a frame does not
    /// allocate.
    zone_hits: Vec<bool>,
}

impl HeadState {
    /// A head with its position unknown. A light without pan and tilt has one position, known.
    pub fn new(head: &Head, zones: usize, held: Option<(u16, u16)>) -> Self {
        Self::with_buffer(head, vec![false; zones], held)
    }

    /// The same head with its position unknown again, reusing its zone buffer: no allocation,
    /// for a release after hard blackout.
    pub fn restart(&mut self, head: &Head, held: Option<(u16, u16)>) {
        let zone_hits = std::mem::take(&mut self.zone_hits);
        *self = Self::with_buffer(head, zone_hits, held);
    }

    fn with_buffer(head: &Head, zone_hits: Vec<bool>, held: Option<(u16, u16)>) -> Self {
        let mut state = Self {
            region: PanTiltBox::full(head),
            target: None,
            settled_at: 0,
            moved_from: PanTiltBox::full(head),
            moved_at: 0,
            moved_toward: None,
            uncertain: true,
            dark_since: None,
            dark_for: None,
            held,
            cached: None,
            zone_hits,
        };
        state.forget(head);
        state
    }

    /// The position becomes unknown (FR-012, FR-019): the whole range, dark until the head has
    /// surely reached its next target.
    pub fn forget(&mut self, head: &Head) {
        if head.pan_limits_deg().is_none() && head.tilt_limits_deg().is_none() {
            let fixed = PanTilt {
                pan_deg: 0.0,
                tilt_deg: 0.0,
            };
            self.region = PanTiltBox::point(fixed);
            self.target = Some(fixed);
            self.uncertain = false;
        } else {
            self.region = PanTiltBox::full(head);
            self.target = None;
            self.uncertain = true;
        }
        self.settled_at = 0;
    }

    /// Per zone, whether a beam in the region can reach it; the last answer is kept.
    fn hits_of(&mut self, head: &Head, zones: &[ZoneTable], region: PanTiltBox) -> &[bool] {
        if self.cached != Some(region) {
            for (hit, zone) in self.zone_hits.iter_mut().zip(zones) {
                *hit = hits(head, region, &zone.shape);
            }
            self.cached = Some(region);
        }
        &self.zone_hits
    }

    /// Why the light must be dark with the head anywhere in `region`.
    fn dark_reason(
        &mut self,
        head: &Head,
        zones: &[ZoneTable],
        rules: &[Rule],
        region: PanTiltBox,
    ) -> Option<Reason> {
        if self.uncertain {
            return Some(Reason::PositionUnknown);
        }
        let found = self.hits_of(head, zones, region);
        let keep_out = found
            .iter()
            .zip(rules)
            .position(|(hit, rule)| *hit && rule.keep_out);
        let dark = found
            .iter()
            .zip(rules)
            .position(|(hit, rule)| *hit && rule.dark);
        keep_out
            .map(Reason::NoWayOut)
            .or(dark.map(Reason::DarkZone))
    }

    /// True when the dark value has surely acted (research R-7): its frame reaches the head up to
    /// one update late, the same as in [`shrink`], and the light is dark the dimmer response time
    /// after that, or, without one, within one more update. A move frame that arrives on time
    /// therefore never meets a light that is still on (owner, 2026-12-10).
    fn dark_ready(&self, table: &FixtureTable, now: Millis) -> bool {
        let response = match table.dimmer_response_ms {
            0 => UPDATE_MS,
            ms => Millis::from(ms),
        };
        self.dark_since
            .is_some_and(|since| now >= since.saturating_add(UPDATE_MS).saturating_add(response))
    }

    /// Dark, pan and tilt held: for a request the check cannot judge.
    fn hold_dark(&mut self, reason: Reason, requested: (u16, u16), now: Millis) -> Step {
        self.dark_since.get_or_insert(now);
        self.dark_for = Some(reason);
        let send = self.held.unwrap_or(requested);
        self.held = Some(send);
        Step {
            send,
            moved: (send != requested).then_some(reason),
            dark: Some(reason),
        }
    }

    /// The state at the frame's time: held values within the channel limits, and the region of a
    /// head that has settled or is still moving.
    fn advance(&mut self, table: &FixtureTable, head: &Head, now: Millis) {
        // Channel limits win over every keep-out move (FR-002, owner 2026-12-10): values held
        // from before a venue change or a hard blackout come back within them.
        if let Some(held) = self.held {
            self.held = Some(within_limits(table, held));
        }
        if let Some(target) = self.target {
            if now >= self.settled_at {
                self.region = PanTiltBox::point(target);
                self.uncertain = false;
            } else if !self.uncertain {
                // An uncertain head is dark and keeps its target until it settles, so its
                // region only shrinks once the position is certain; the zone answers of the
                // unchanged region come from the cache.
                let elapsed = now.saturating_sub(self.moved_at);
                self.region = shrink(
                    table,
                    head,
                    self.moved_from,
                    self.moved_toward,
                    target,
                    elapsed,
                );
            }
        }
    }

    /// One frame for this head: the pan and tilt to send and whether the light is dark.
    pub fn step(
        &mut self,
        table: &FixtureTable,
        head: &Head,
        zones: &[ZoneTable],
        requested: (u16, u16),
        now: Millis,
    ) -> Step {
        let rules = table.rules.as_slice();
        self.advance(table, head, now);
        let Ok(desired) = head.to_degrees(requested.0, requested.1) else {
            return self.hold_dark(Reason::Unsafe(Cause::OutsideRange), requested, now);
        };

        // Where the head goes: the request, cut at a keep-out edge, or out of a keep-out zone.
        let current = self.region;
        let inside = blocking_zone_cached(self, head, zones, rules, current);
        let (goal, mut moved) = match inside {
            Some(zone) => {
                // No way out (FR-014): a move only to a position outside every keep-out zone. A
                // move out that has started keeps its target until the head has surely arrived:
                // its path from an uncertain position to a second target is not known.
                let free = blocking_zone(head, PanTiltBox::point(desired), zones, rules).is_none();
                let goal = if let Some(target) = self.target {
                    Some(target)
                } else if free {
                    Some(desired)
                } else {
                    // Only positions within the channel limits; none left: dark, no way out.
                    allowed_box(table, head)
                        .and_then(|allowed| current.intersect(allowed))
                        .and_then(|range| escape(head, desired, range, zones, rules))
                };
                match goal {
                    Some(goal) => (goal, (goal != desired).then_some(Reason::NoWayOut(zone))),
                    None => return self.hold_dark(Reason::NoWayOut(zone), requested, now),
                }
            }
            None if self.target == Some(desired) => (desired, None),
            None => {
                let from = self.target.unwrap_or(desired);
                let (goal, zone) = cut(head, current, from, desired, zones, rules);
                (goal, zone.map(Reason::KeepOut))
            }
        };

        // The DMX values to send, and the position they really aim at: a cut point rounds
        // toward the start of the move, so the head never passes the point the search found.
        let (send, goal) = if goal == desired {
            (requested, desired)
        } else {
            let from = self.target.unwrap_or(goal);
            match dmx_toward(head, goal, from) {
                Some(found) => found,
                None => {
                    return self.hold_dark(Reason::Unsafe(Cause::OutsideRange), requested, now);
                }
            }
        };

        // A cut or escape point rounds to DMX values; one that leaves a channel limit does not go
        // out (FR-002).
        if within_limits(table, send) != send {
            return self.hold_dark(Reason::Unsafe(Cause::OutsideRange), requested, now);
        }

        if self.target != Some(goal) {
            let next = current.with(goal);
            let next_dark = self.dark_reason(head, zones, rules, next);
            if next_dark.is_some()
                && !self.dark_ready(table, now)
                && let Some(held) = self.held
            {
                // Dark before the move (FR-009, FR-011): pan and tilt wait for the dark value.
                self.dark_since.get_or_insert(now);
                self.dark_for = next_dark;
                return Step {
                    send: held,
                    moved: (held != requested).then_some(moved.unwrap_or(Reason::Moving)),
                    dark: next_dark,
                };
            }
            self.moved_toward = self.target;
            self.target = Some(goal);
            self.region = next;
            self.moved_from = next;
            self.moved_at = now;
            self.settled_at = now.saturating_add(travel_ms(table, head, next));
        }

        let region = self.region;
        let found = self.dark_reason(head, zones, rules, region);
        // Light back only when settled (research R-7): a light that went dark stays dark until the
        // head is surely at its target, even when the shrinking region clears the zone earlier.
        let dark = match found {
            None if self.dark_since.is_some() && now < self.settled_at => self.dark_for,
            found => found,
        };
        match dark {
            Some(reason) => {
                self.dark_since.get_or_insert(now);
                self.dark_for = Some(reason);
            }
            None => {
                self.dark_since = None;
                self.dark_for = None;
            }
        }
        if send == requested {
            moved = None;
        }
        self.held = Some(send);
        Step { send, moved, dark }
    }
}

/// Pan and tilt DMX values with each channel held to its limit.
fn within_limits(table: &FixtureTable, (pan, tilt): (u16, u16)) -> (u16, u16) {
    (
        table.pan.map_or(pan, |axis| axis.limit(pan)),
        table.tilt.map_or(tilt, |axis| axis.limit(tilt)),
    )
}

/// The positions within the channel limits of pan and tilt; `None` when the aim maths refuses.
/// Degrees rise with the DMX value, so the lowest and highest values give the corners.
fn allowed_box(table: &FixtureTable, head: &Head) -> Option<PanTiltBox> {
    let range = |axis: Option<crate::tables::AxisSlots>| axis.map_or((0, 0), |a| a.range());
    let ((pan_low, pan_high), (tilt_low, tilt_high)) = (range(table.pan), range(table.tilt));
    let low = head.to_degrees(pan_low, tilt_low).ok()?;
    let high = head.to_degrees(pan_high, tilt_high).ok()?;
    let full = PanTiltBox::full(head);
    Some(PanTiltBox {
        pan: if table.pan.is_some() {
            (low.pan_deg, high.pan_deg)
        } else {
            full.pan
        },
        tilt: if table.tilt.is_some() {
            (low.tilt_deg, high.tilt_deg)
        } else {
            full.tilt
        },
    })
}

/// The DMX values nearest to `goal`, each axis rounded toward `from` where the nearest value
/// lies beyond `goal`, and the position they aim at. `None` when the aim maths refuses.
fn dmx_toward(head: &Head, goal: PanTilt, from: PanTilt) -> Option<((u16, u16), PanTilt)> {
    let aim = head.to_dmx(goal).ok()?;
    let reached = head
        .to_degrees(aim.dmx.pan.unwrap_or(0), aim.dmx.tilt.unwrap_or(0))
        .ok()?;
    // Degrees rise with the DMX value, so one step back toward `from` undoes an overshoot.
    let back = |value: Option<u16>, reached: f64, goal: f64, from: f64| -> u16 {
        let Some(value) = value else { return 0 };
        if goal > from && reached > goal {
            value.saturating_sub(1)
        } else if goal < from && reached < goal {
            value.saturating_add(1)
        } else {
            value
        }
    };
    let pan = back(aim.dmx.pan, reached.pan_deg, goal.pan_deg, from.pan_deg);
    let tilt = back(aim.dmx.tilt, reached.tilt_deg, goal.tilt_deg, from.tilt_deg);
    let at = head.to_degrees(pan, tilt).ok()?;
    Some(((pan, tilt), at))
}

/// The first keep-out zone the head's current region reaches, from the cached zone answers.
fn blocking_zone_cached(
    state: &mut HeadState,
    head: &Head,
    zones: &[ZoneTable],
    rules: &[Rule],
    region: PanTiltBox,
) -> Option<usize> {
    state
        .hits_of(head, zones, region)
        .iter()
        .zip(rules)
        .position(|(hit, rule)| *hit && rule.keep_out)
}
