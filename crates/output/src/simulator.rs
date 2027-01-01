//! An output without hardware: it records every frame and device command with its time, and can
//! be slow, fail or disconnect on request (FR-024).

use safety::{CheckedFrame, Millis, SLOTS};

use crate::{Output, OutputError};

/// How the simulator behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Records at the time it is called.
    #[default]
    Normal,
    /// Records this many milliseconds later than it is called.
    Slow(Millis),
    /// Refuses with [`OutputError::Failed`] and records nothing.
    Fail,
    /// Refuses with [`OutputError::Disconnected`] and records nothing.
    Disconnected,
}

/// What a record holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordKind {
    /// A frame's values; slot 0 is channel 1. Boxed: the simulator records in tests, never in
    /// the output loop of real hardware.
    Frame(Box<[u8; SLOTS]>),
    /// The device blackout command.
    DeviceBlackout,
}

/// One thing the simulator received, with the time it took effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The time on the caller's clock, plus the delay in `Slow` mode.
    pub at: Millis,
    /// What it received.
    pub kind: RecordKind,
}

/// An output that records instead of sending.
#[derive(Debug, Clone, Default)]
pub struct Simulator {
    mode: Mode,
    records: Vec<Record>,
}

impl Simulator {
    /// A simulator in normal mode with no records.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets how it behaves from the next call on.
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// Every record, in the order received.
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// The last frame received.
    pub fn last_frame(&self) -> Option<&[u8; SLOTS]> {
        last_frame(&self.records)
    }

    /// The slots of the frame at `index` in [`Simulator::records`] whose value differs from the
    /// frame recorded before it: the ones a driver writes. Every slot for the first frame; none
    /// for a device command or an index without a record.
    pub fn changed_slots(&self, index: usize) -> Vec<usize> {
        let Some(RecordKind::Frame(slots)) = self.records.get(index).map(|r| &r.kind) else {
            return Vec::new();
        };
        let before = last_frame(&self.records[..index]);
        (0..SLOTS)
            .filter(|&slot| before.is_none_or(|before| before[slot] != slots[slot]))
            .collect()
    }

    fn record(&mut self, now: Millis, kind: RecordKind) -> Result<(), OutputError> {
        let at = match self.mode {
            Mode::Normal => now,
            Mode::Slow(delay) => now.saturating_add(delay),
            Mode::Fail => return Err(OutputError::Failed("simulated failure".into())),
            Mode::Disconnected => return Err(OutputError::Disconnected),
        };
        self.records.push(Record { at, kind });
        Ok(())
    }
}

/// The last frame among the records.
fn last_frame(records: &[Record]) -> Option<&[u8; SLOTS]> {
    records.iter().rev().find_map(|r| match &r.kind {
        RecordKind::Frame(slots) => Some(&**slots),
        RecordKind::DeviceBlackout => None,
    })
}

impl Output for Simulator {
    fn send(&mut self, frame: &CheckedFrame, now: Millis) -> Result<(), OutputError> {
        self.record(now, RecordKind::Frame(Box::new(*frame.slots())))
    }

    fn device_blackout(&mut self, now: Millis) -> Result<(), OutputError> {
        self.record(now, RecordKind::DeviceBlackout)
    }
}
