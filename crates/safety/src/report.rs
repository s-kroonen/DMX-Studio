//! The report of a frame: every value the check changed, with the reason (FR-016, SC-004).

use crate::blackout::Stage;
use crate::frame::SLOTS;

/// Why a fixture counts as unsafe (FR-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// A mounting or profile value is not a finite number, so the aim maths refuses the head.
    NotANumber,
    /// The fixture's profile is missing.
    NoProfile,
    /// A pan or tilt value lies outside the axis.
    OutsideRange,
}

/// Why the check changed a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Clamped to the channel limit.
    Limit {
        /// Lowest allowed value.
        min: u8,
        /// Highest allowed value.
        max: u8,
    },
    /// The venue switched the fixture off.
    FixtureOff,
    /// The slot belongs to no fixture.
    Unpatched,
    /// The fixture counts as unsafe.
    Unsafe(Cause),
    /// The beam can be inside this dark zone (index into the venue's zones).
    DarkZone(usize),
    /// The move stops at the edge of this keep-out zone.
    KeepOut(usize),
    /// Pan and tilt wait until the dark value has acted.
    Moving,
    /// The position of the head is not certain yet.
    PositionUnknown,
    /// A built-in program is refused while zone protection is on.
    ProgramRefused,
    /// The head is inside this keep-out zone: dark, and moves only out of it.
    NoWayOut(usize),
    /// Blackout is active at this stage.
    Blackout(Stage),
}

/// One changed value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The fixture (index into [`crate::SafetyCheck::fixture_ids`]); `None` for a slot without a
    /// fixture.
    pub fixture: Option<usize>,
    /// The channel, 1 to 512.
    pub channel: u16,
    /// The value the source asked for.
    pub requested: u8,
    /// The value that goes out.
    pub sent: u8,
    /// Why it changed.
    pub reason: Reason,
}

/// Every value the check changed in one frame. Its capacity is one entry per slot, set once,
/// so a frame never allocates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    entries: Vec<Entry>,
}

impl Report {
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::with_capacity(SLOTS),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
    }

    /// Adds an entry; at most one per slot, so the capacity is never exceeded.
    pub(crate) fn push(&mut self, entry: Entry) {
        if self.entries.len() < SLOTS {
            self.entries.push(entry);
        }
    }

    /// The entries, in channel order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The entry of a channel, if the check changed it.
    pub fn entry(&self, channel: u16) -> Option<&Entry> {
        self.entries.iter().find(|e| e.channel == channel)
    }

    /// True when the check changed nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
