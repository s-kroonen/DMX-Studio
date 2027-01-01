//! Moves in small steps (FR-013, research R-7): with steps on, pan and tilt go toward their
//! target by at most what the slower axis of the head covers since the last update, so the head
//! keeps up and the safety check sees short moves.

use venue::{Axis, Fixture, Id, Profile, Venue};

use crate::SLOTS;
use crate::layers::slot;
use crate::target::{fixture, profile};

/// One axis of a head in the request.
#[derive(Debug, Clone, Copy)]
struct Track {
    coarse: usize,
    fine: Option<usize>,
    /// 16-bit values per degree.
    per_degree: f64,
    /// The value last sent.
    last: u16,
    /// A target that no longer counts: the head stays until another one is set.
    dropped: Option<u16>,
}

impl Track {
    fn new(fixture: &Fixture, axis: Option<&Axis>, table: &[u8; SLOTS]) -> Option<Self> {
        let axis = axis?;
        let mut track = Self {
            coarse: slot(fixture, axis.coarse)?,
            fine: axis.fine.and_then(|channel| slot(fixture, channel)),
            per_degree: f64::from(u16::MAX) / axis.range_deg,
            last: 0,
            dropped: None,
        };
        track.last = track.read(table);
        Some(track)
    }

    fn read(&self, slots: &[u8; SLOTS]) -> u16 {
        u16::from_be_bytes([slots[self.coarse], self.fine.map_or(0, |fine| slots[fine])])
    }

    /// Moves by at most `degrees` toward the value in `slots` and puts the new value there.
    fn step(&mut self, degrees: f64, slots: &mut [u8; SLOTS]) {
        let mut target = self.read(slots);
        if self.dropped == Some(target) {
            target = self.last;
        } else {
            self.dropped = None;
        }
        // Rounded down, so a step is never longer; one unit, about 0.01 degree, is the
        // shortest. The conversion ends at the highest value.
        let units = if degrees > 0.0 {
            ((degrees * self.per_degree) as u16).max(1)
        } else {
            0
        };
        self.last = if target > self.last {
            target.min(self.last.saturating_add(units))
        } else {
            target.max(self.last.saturating_sub(units))
        };
        let [high, low] = self.last.to_be_bytes();
        slots[self.coarse] = high;
        if let Some(fine) = self.fine {
            slots[fine] = low;
        }
    }
}

/// A head with its speed and the values last sent.
#[derive(Debug, Clone)]
struct Head {
    fixture: Id,
    pan: Option<Track>,
    tilt: Option<Track>,
    /// The slower axis, in degrees per second.
    speed: f64,
}

impl Head {
    fn new(fixture: &Fixture, profile: &Profile, table: &[u8; SLOTS]) -> Option<Self> {
        let pan = Track::new(fixture, profile.pan.as_ref(), table);
        let tilt = Track::new(fixture, profile.tilt.as_ref(), table);
        if pan.is_none() && tilt.is_none() {
            return None;
        }
        // Without a speed in the profile, a full travel takes the default wait.
        let wait_s = f64::from(fixture.default_wait_ms) / 1_000.0;
        let speed = |axis: &Option<Axis>, given: Option<f64>| {
            let axis = axis.as_ref()?;
            Some(given.unwrap_or(axis.range_deg / wait_s))
        };
        let motion = profile.motion;
        let speeds = [
            speed(&profile.pan, motion.and_then(|m| m.pan_deg_per_s)),
            speed(&profile.tilt, motion.and_then(|m| m.tilt_deg_per_s)),
        ];
        Some(Self {
            fixture: fixture.id.clone(),
            pan,
            tilt,
            speed: speeds.into_iter().flatten().fold(f64::INFINITY, f64::min),
        })
    }

    fn tracks(&mut self) -> impl Iterator<Item = &mut Track> {
        self.pan.iter_mut().chain(&mut self.tilt)
    }
}

/// The heads of the venue and what they were sent last.
#[derive(Debug, Clone, Default)]
pub(crate) struct Steps {
    heads: Vec<Head>,
    /// The time of the last update in microseconds; never goes back.
    last: Option<u64>,
}

impl Steps {
    /// The heads of a new engine: nothing was sent, so they start at the values of `table`.
    pub fn new(venue: &Venue, table: &[u8; SLOTS]) -> Self {
        Self {
            heads: heads(venue, table),
            last: None,
        }
    }

    /// The heads of the venue `after` in place of those of `before`. A head goes on from the
    /// values last sent; one whose profile or mounting changed stays there until it gets
    /// another target, because the old target points somewhere else.
    pub fn change_venue(&mut self, before: &Venue, after: &Venue, table: &[u8; SLOTS]) {
        let old = std::mem::replace(&mut self.heads, heads(after, table));
        for head in &mut self.heads {
            let Some(old) = old.iter().find(|old| old.fixture == head.fixture) else {
                continue;
            };
            let stays = is_same_head(before, after, &head.fixture);
            for (track, old) in [(&mut head.pan, old.pan), (&mut head.tilt, old.tilt)] {
                let (Some(track), Some(old)) = (track.as_mut(), old) else {
                    continue;
                };
                track.dropped = if stays {
                    old.dropped
                } else {
                    Some(track.read(table))
                };
                track.last = old.last;
            }
        }
    }

    /// Replaces pan and tilt in `slots` by the next step at a time; `period` bounds the time a
    /// step covers, both in microseconds. On `hold` the heads stay at the values last sent.
    pub fn apply(&mut self, now: u64, period: u32, hold: bool, slots: &mut [u8; SLOTS]) {
        let period = u64::from(period);
        let passed = self
            .last
            .map_or(period, |last| now.saturating_sub(last).min(period));
        self.last = Some(now.max(self.last.unwrap_or(0)));
        let seconds = if hold {
            0.0
        } else {
            passed as f64 / 1_000_000.0
        };
        for head in &mut self.heads {
            let degrees = head.speed * seconds;
            for track in head.tracks() {
                track.step(degrees, slots);
            }
        }
    }

    /// The clock of the caller starts again: the next step covers one period.
    pub fn restart_clock(&mut self) {
        self.last = None;
    }

    /// Steps are off: `slots` goes out as it is, and later steps start from it.
    pub fn follow(&mut self, now: u64, slots: &[u8; SLOTS]) {
        self.last = Some(now.max(self.last.unwrap_or(0)));
        for track in self.heads.iter_mut().flat_map(Head::tracks) {
            track.last = track.read(slots);
            track.dropped = None;
        }
    }
}

fn heads(venue: &Venue, table: &[u8; SLOTS]) -> Vec<Head> {
    let fixtures = venue.parts().fixtures.iter();
    fixtures
        .filter_map(|fixture| Head::new(fixture, profile(venue, &fixture.profile)?, table))
        .collect()
}

/// True when the fixture has the same profile and mounting in both venues.
fn is_same_head(before: &Venue, after: &Venue, id: &Id) -> bool {
    let (Some(old), Some(new)) = (fixture(before, id), fixture(after, id)) else {
        return false;
    };
    old.position == new.position
        && old.orientation == new.orientation
        && (old.invert_pan, old.invert_tilt) == (new.invert_pan, new.invert_tilt)
        && old.pan_offset_deg == new.pan_offset_deg
        && old.tilt_offset_deg == new.tilt_offset_deg
        && profile(before, &old.profile) == profile(after, &new.profile)
}
