//! `SafetyCheck`: the one place that turns a request into a frame an output accepts, and the
//! order of its rules (FR-001 to FR-023).

use aim::Head;
use venue::{Id, ProgramKind, Venue};

use crate::blackout::{Latch, Stage, Trigger};
use crate::frame::{CheckedFrame, Millis, Request, SLOTS};
use crate::head::HeadState;
use crate::report::{Cause, Entry, Reason, Report};
use crate::tables::{FixtureTable, Rule, Tables, Use, ZoneTable};

/// Where a person or a program asks from (FR-017).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// A person at the host.
    Host,
    /// Anything over the network.
    Remote,
}

/// Which zone protection a switch concerns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// The venue: off, no zone rule acts on any fixture.
    Venue,
    /// One fixture: off, no zone rule acts on it.
    Fixture(Id),
}

/// Why a switch of zone protection is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    /// Only a person at the host switches zone protection off.
    #[error("only a person at the host switches zone protection off")]
    RemoteSwitchOff,
    /// The fixture is not in this check's universe.
    #[error("fixture {0} is not in the venue's universe")]
    UnknownFixture(Id),
}

/// The safety check of one universe. It holds the venue's limits and zones, the state of each
/// head, and the blackout latch, and creates every [`CheckedFrame`]. Every call that depends on
/// time takes the time from the caller; a time before the last one counts as the last one, so a
/// clock that steps back never shortens a wait.
#[derive(Debug, Clone)]
pub struct SafetyCheck {
    tables: Tables,
    heads: Vec<Option<HeadState>>,
    venue_protection: bool,
    fixture_protection: Vec<bool>,
    latch: Option<Latch>,
    frame: CheckedFrame,
    report: Report,
    reasons: [Option<Reason>; SLOTS],
    sent_any: bool,
    last_now: Millis,
}

/// Writes a value and keeps the reason when the value changes.
fn put(
    slots: &mut [u8; SLOTS],
    reasons: &mut [Option<Reason>; SLOTS],
    slot: usize,
    value: u8,
    reason: Reason,
) {
    if slots[slot] != value {
        slots[slot] = value;
        reasons[slot] = Some(reason);
    }
}

/// The values of one fixture: off or unsafe fixtures dark, then the channel limits, the program
/// channels and, while zones protect it, the head.
fn check_fixture(
    tables: &Tables,
    table: &FixtureTable,
    state: Option<&mut HeadState>,
    protected: bool,
    slots: &mut [u8; SLOTS],
    reasons: &mut [Option<Reason>; SLOTS],
    now: Millis,
) {
    let refused = match table.usage {
        Use::Off => Some(Reason::FixtureOff),
        Use::Unsafe(cause) => Some(Reason::Unsafe(cause)),
        Use::On => None,
    };
    if let Some(reason) = refused {
        for slot in table.slots.clone() {
            put(slots, reasons, slot, 0, reason);
        }
        darken(table, slots, reasons, reason);
        return;
    }
    for slot in table.slots.clone() {
        let (min, max) = tables.limits[slot];
        let value = slots[slot].clamp(min, max.max(min));
        put(slots, reasons, slot, value, Reason::Limit { min, max });
    }
    let reset = check_programs(table, protected, slots, reasons);
    let (Some(head), Some(state)) = (table.head.as_ref(), state) else {
        return;
    };
    if reset {
        state.forget(head);
    }
    if protected {
        check_head(&tables.zones, table, head, state, slots, reasons, now);
    }
}

/// Program channels: a program or movement goes to the off value while zones protect the
/// fixture. Returns true when the request starts a reset.
fn check_programs(
    table: &FixtureTable,
    protected: bool,
    slots: &mut [u8; SLOTS],
    reasons: &mut [Option<Reason>; SLOTS],
) -> bool {
    let mut reset = false;
    for program in &table.programs {
        match program.starts(slots[program.slot]) {
            Some(ProgramKind::Program | ProgramKind::Movement) if protected => {
                let off = program.off.unwrap_or(0);
                put(slots, reasons, program.slot, off, Reason::ProgramRefused);
            }
            Some(ProgramKind::Reset) => reset = true,
            _ => {}
        }
    }
    reset
}

/// Pan and tilt of a protected head: the position the zones allow, and the light dark where a
/// beam can reach a zone.
fn check_head(
    zones: &[ZoneTable],
    table: &FixtureTable,
    head: &Head,
    state: &mut HeadState,
    slots: &mut [u8; SLOTS],
    reasons: &mut [Option<Reason>; SLOTS],
    now: Millis,
) {
    let requested = (
        table.pan.map_or(0, |a| a.read(slots)),
        table.tilt.map_or(0, |a| a.read(slots)),
    );
    let step = state.step(table, head, zones, requested, now);
    if step.send != requested {
        let reason = step.moved.unwrap_or(Reason::Moving);
        for (axis, value) in [(table.pan, step.send.0), (table.tilt, step.send.1)] {
            if let Some(axis) = axis {
                let before = *slots;
                axis.write(slots, value);
                for slot in axis.slots() {
                    if slots[slot] != before[slot] {
                        reasons[slot] = Some(reason);
                    }
                }
            }
        }
    }
    if let Some(reason) = step.dark {
        darken(table, slots, reasons, reason);
    }
}

/// Program channels to their off values and dark values on: the light off and nothing started.
fn darken(
    table: &FixtureTable,
    slots: &mut [u8; SLOTS],
    reasons: &mut [Option<Reason>; SLOTS],
    reason: Reason,
) {
    for program in &table.programs {
        put(
            slots,
            reasons,
            program.slot,
            program.off.unwrap_or(0),
            reason,
        );
    }
    for &(slot, value) in &table.dark {
        put(slots, reasons, slot, value, reason);
    }
}

impl SafetyCheck {
    /// Tables from a venue: heads, limits per slot, dark and off values, effective zone rules.
    /// Every head starts with its position unknown.
    pub fn new(venue: &Venue) -> Self {
        let tables = Tables::new(venue);
        let mut check = Self {
            heads: Vec::new(),
            venue_protection: tables.protection,
            fixture_protection: tables.fixtures.iter().map(|f| f.protection).collect(),
            tables,
            latch: None,
            frame: CheckedFrame::zero(),
            report: Report::new(),
            reasons: [None; SLOTS],
            sent_any: false,
            last_now: 0,
        };
        check.heads = check.fresh_heads();
        check
    }

    /// Head states with every position unknown; pan and tilt held at their last sent values.
    fn fresh_heads(&self) -> Vec<Option<HeadState>> {
        let zones = self.tables.zones.len();
        self.tables
            .fixtures
            .iter()
            .map(|table| {
                let head = table.head.as_ref()?;
                let read = |axis: Option<crate::tables::AxisSlots>| {
                    axis.map_or(0, |a| a.read(self.frame.slots()))
                };
                let held = self.sent_any.then(|| (read(table.pan), read(table.tilt)));
                Some(HeadState::new(head, zones, held))
            })
            .collect()
    }

    /// A changed venue: new tables, every head's position unknown, so running programs stop
    /// and their lights stay dark until their position is certain (FR-019). The zone protection
    /// and the fault stage come from the venue.
    pub fn update_venue(&mut self, venue: &Venue) {
        let old = std::mem::replace(&mut self.tables, Tables::new(venue));
        if self.latch.is_some_and(|l| l.stage == Stage::Normal) {
            self.renew_normal_blackout(&old);
        }
        self.venue_protection = self.tables.protection;
        self.fixture_protection = self.tables.fixtures.iter().map(|f| f.protection).collect();
        self.heads = self.fresh_heads();
    }

    /// A normal blackout across a venue change (FR-004, FR-020): a slot keeps its held value only
    /// where the same fixture, with a profile of the same content, the same address, the same
    /// mounting, the same zone rules and output in both venues, owns it, within the new channel
    /// limits; every other slot is 0 (owner, 2026-12-17, 2026-12-18 and 2026-12-19).
    /// Then the dark and program-off values of every fixture of the new venue.
    fn renew_normal_blackout(&mut self, old: &Tables) {
        let held = *self.frame.slots();
        let mut slots = [0; SLOTS];
        let protected_before = |index: usize| {
            self.venue_protection && self.fixture_protection.get(index).copied().unwrap_or(true)
        };
        for table in &self.tables.fixtures {
            let zones_now = || {
                let protected = self.tables.protection && table.protection;
                zone_rules(&self.tables, table, protected)
            };
            let same = table.usage == Use::On
                && old.fixtures.iter().enumerate().any(|(index, before)| {
                    before.usage == Use::On
                        && before.id == table.id
                        && before.profile == table.profile
                        && before.slots == table.slots
                        && before.head == table.head
                        && zone_rules(old, before, protected_before(index)).eq(zones_now())
                });
            if same {
                for slot in table.slots.clone() {
                    let (min, max) = self.tables.limits[slot];
                    slots[slot] = held[slot].clamp(min, max.max(min));
                }
            }
        }
        let mut reasons = [None; SLOTS];
        for table in &self.tables.fixtures {
            darken(
                table,
                &mut slots,
                &mut reasons,
                Reason::Blackout(Stage::Normal),
            );
        }
        *self.frame.slots_mut() = slots;
    }

    fn clock(&mut self, now: Millis) -> Millis {
        self.last_now = self.last_now.max(now);
        self.last_now
    }

    /// The frame for a request at a time, and its report (FR-002 to FR-016, FR-018, FR-023).
    /// While blackout is active the frame is the blackout frame.
    pub fn check(&mut self, request: &Request, now: Millis) -> (&CheckedFrame, &Report) {
        let now = self.clock(now);
        self.report.clear();
        self.reasons = [None; SLOTS];
        if let Some(latch) = self.latch {
            self.reasons = [Some(Reason::Blackout(latch.stage)); SLOTS];
            self.fill_report(request);
            return (&self.frame, &self.report);
        }
        let mut slots = *request.slots();
        let Self {
            tables,
            heads,
            reasons,
            venue_protection,
            fixture_protection,
            ..
        } = self;
        for (slot, owner) in tables.owner.iter().enumerate() {
            if owner.is_none() {
                put(&mut slots, reasons, slot, 0, Reason::Unpatched);
            }
        }
        let zones_exist = !tables.zones.is_empty();
        for (index, table) in tables.fixtures.iter().enumerate() {
            let protected = zones_exist
                && *venue_protection
                && fixture_protection.get(index).copied().unwrap_or(true);
            let state = heads.get_mut(index).and_then(Option::as_mut);
            check_fixture(tables, table, state, protected, &mut slots, reasons, now);
        }
        *self.frame.slots_mut() = slots;
        self.sent_any = true;
        self.fill_report(request);
        (&self.frame, &self.report)
    }

    /// One entry per slot whose value differs from the request.
    fn fill_report(&mut self, request: &Request) {
        for (slot, (&sent, &requested)) in
            self.frame.slots().iter().zip(request.slots()).enumerate()
        {
            if sent != requested {
                self.report.push(Entry {
                    fixture: self.tables.owner[slot],
                    channel: u16::try_from(slot + 1).unwrap_or(u16::MAX),
                    requested,
                    sent,
                    reason: self.reasons[slot].unwrap_or(Reason::Unsafe(Cause::OutsideRange)),
                });
            }
        }
    }

    /// Latches blackout at a stage until it is released (FR-020, FR-021). Normal sets dimmer,
    /// shutter and program channels to their off values and holds the rest; hard sets every
    /// channel to 0. A stronger
    /// stage replaces a weaker one; the trigger decides the release (FR-023).
    pub fn blackout(&mut self, stage: Stage, trigger: Trigger, now: Millis) -> &CheckedFrame {
        self.clock(now);
        let latch = Latch::merge(self.latch, stage, trigger);
        let was_hard = self.latch.is_some_and(|l| l.stage == Stage::Hard);
        self.latch = Some(latch);
        match latch.stage {
            Stage::Hard => *self.frame.slots_mut() = [0; SLOTS],
            Stage::Normal if !was_hard => {
                let mut slots = *self.frame.slots();
                let mut reasons = [None; SLOTS];
                for table in &self.tables.fixtures {
                    darken(
                        table,
                        &mut slots,
                        &mut reasons,
                        Reason::Blackout(Stage::Normal),
                    );
                }
                *self.frame.slots_mut() = slots;
            }
            Stage::Normal => {}
        }
        self.sent_any = true;
        &self.frame
    }

    /// The operator releases blackout. After a hard blackout every head's position is unknown,
    /// because 0 on pan and tilt moved it.
    pub fn release(&mut self) {
        if self.latch.is_some_and(|l| l.stage == Stage::Hard) {
            // In place: a release happens during a show and allocates nothing.
            let slots = *self.frame.slots();
            for (table, state) in self.tables.fixtures.iter().zip(self.heads.iter_mut()) {
                if let (Some(head), Some(state)) = (table.head.as_ref(), state.as_mut()) {
                    let read =
                        |axis: Option<crate::tables::AxisSlots>| axis.map_or(0, |a| a.read(&slots));
                    state.restart(head, Some((read(table.pan), read(table.tilt))));
                }
            }
        }
        self.latch = None;
    }

    /// Requests are back after a stopped source: lifts a normal blackout that only a stopped
    /// source caused; every other blackout waits for [`SafetyCheck::release`] (FR-023).
    pub fn source_returned(&mut self) {
        if self.latch.is_some_and(Latch::lifts_when_requests_return) {
            self.latch = None;
        }
    }

    /// The active blackout stage, if any.
    pub fn blackout_stage(&self) -> Option<Stage> {
        self.latch.map(|l| l.stage)
    }

    /// The venue's blackout stage for faults (FR-022).
    pub fn fault_stage(&self) -> Stage {
        self.tables.fault_stage
    }

    /// Switches zone protection of the venue or of one fixture (FR-017). Switching off is
    /// refused from [`Origin::Remote`]. Switching on makes the positions it concerns unknown, so
    /// running programs stop and those lights stay dark until their position is certain
    /// (FR-019).
    pub fn set_zone_protection(
        &mut self,
        scope: Scope,
        on: bool,
        origin: Origin,
    ) -> Result<(), Refused> {
        if !on && origin == Origin::Remote {
            return Err(Refused::RemoteSwitchOff);
        }
        // A range, not a list: a switch happens during a show and allocates nothing.
        let concerned = match &scope {
            Scope::Venue => {
                let switched_on = on && !self.venue_protection;
                self.venue_protection = on;
                if switched_on {
                    0..self.tables.fixtures.len()
                } else {
                    0..0
                }
            }
            Scope::Fixture(id) => {
                let index = self
                    .tables
                    .index_of(id)
                    .ok_or_else(|| Refused::UnknownFixture(id.clone()))?;
                let was = self.fixture_protection[index];
                self.fixture_protection[index] = on;
                if on && !was { index..index + 1 } else { 0..0 }
            }
        };
        // Each head starts again from the pan and tilt last sent, not from the state it had before
        // protection went off: those values are the ones the head follows, so it moves only
        // after the dark value has acted (FR-009, FR-011).
        let slots = self.frame.slots();
        for index in concerned {
            let table = &self.tables.fixtures[index];
            if let (Some(head), Some(Some(state))) =
                (table.head.as_ref(), self.heads.get_mut(index))
            {
                let read =
                    |axis: Option<crate::tables::AxisSlots>| axis.map_or(0, |a| a.read(slots));
                let held = self.sent_any.then(|| (read(table.pan), read(table.tilt)));
                state.restart(head, held);
            }
        }
        Ok(())
    }

    /// True when zone protection is on for the venue and, with `fixture`, for that fixture.
    pub fn zone_protection(&self, fixture: Option<&Id>) -> bool {
        let fixture_on = fixture
            .and_then(|id| self.tables.index_of(id))
            .is_none_or(|i| self.fixture_protection[i]);
        self.venue_protection && fixture_on
    }

    /// The fixtures of this check's universe, by the index a report [`Entry`] names.
    pub fn fixture_ids(&self) -> impl Iterator<Item = &Id> {
        self.tables.fixtures.iter().map(|f| &f.id)
    }

    /// The index of a fixture in reports.
    pub fn fixture_index(&self, id: &Id) -> Option<usize> {
        self.tables.index_of(id)
    }

    /// The index of a zone in reports.
    pub fn zone_index(&self, id: &Id) -> Option<usize> {
        self.tables.zones.iter().position(|z| &z.id == id)
    }

    /// Readable text for a report entry, with the fixture and zone names (SC-004).
    pub fn describe(&self, entry: &Entry) -> String {
        let fixture = entry
            .fixture
            .and_then(|i| self.tables.fixtures.get(i))
            .map_or_else(|| format!("channel {}", entry.channel), |f| f.name.clone());
        let zone = |i: usize| {
            self.tables
                .zones
                .get(i)
                .map_or_else(|| format!("zone {i}"), |z| z.name.clone())
        };
        let channel = entry.channel;
        match entry.reason {
            Reason::Limit { min, max } => format!(
                "{fixture}: channel {channel} held to its limit {min} to {max} ({} asked, {} sent)",
                entry.requested, entry.sent
            ),
            Reason::FixtureOff => {
                format!("{fixture}: switched off by a problem in the venue; dark values sent")
            }
            Reason::Unpatched => format!("channel {channel} belongs to no fixture; 0 sent"),
            Reason::Unsafe(cause) => {
                let why = match cause {
                    Cause::NotANumber => "a mounting or profile value is not a finite number",
                    Cause::NoProfile => "its profile is missing",
                    Cause::OutsideRange => "a pan or tilt value lies outside its axis",
                };
                format!("{fixture}: unsafe, {why}; dark values sent")
            }
            Reason::DarkZone(z) => format!(
                "{fixture}: dark, its beam can be inside dark zone {}",
                zone(z)
            ),
            Reason::KeepOut(z) => {
                format!("{fixture}: stops at the edge of keep-out zone {}", zone(z))
            }
            Reason::Moving => {
                format!("{fixture}: pan and tilt wait until the dark value has acted")
            }
            Reason::PositionUnknown => {
                format!("{fixture}: dark until the head has surely reached its position")
            }
            Reason::ProgramRefused => format!(
                "{fixture}: built-in program refused while zone protection is on (channel {channel})"
            ),
            Reason::NoWayOut(z) => format!(
                "{fixture}: inside keep-out zone {}; dark, and moves only out of the zone",
                zone(z)
            ),
            Reason::Blackout(Stage::Normal) => format!("{fixture}: normal blackout"),
            Reason::Blackout(Stage::Hard) => format!("{fixture}: hard blackout"),
        }
    }
}

/// The zones that act on a fixture, as shape and rule in venue order: none while zone protection
/// is off for the venue or the fixture (FR-017). Compared across a venue change (FR-020); a zone's
/// id and name do not change where a beam may go, so they are left out.
fn zone_rules<'a>(
    tables: &'a Tables,
    table: &'a FixtureTable,
    protected: bool,
) -> impl Iterator<Item = (&'a venue::Shape, Rule)> {
    tables
        .zones
        .iter()
        .zip(&table.rules)
        .filter(move |(_, rule)| protected && **rule != Rule::default())
        .map(|(zone, rule)| (&zone.shape, *rule))
}
