//! The frame a source asks for, and the checked frame an output accepts (research R-1, R-2).

/// Milliseconds of a monotonic clock the caller reads; the safety check never reads a clock.
pub type Millis = u64;

/// The slots of one DMX universe.
pub const SLOTS: usize = 512;

/// The channel values a source asks for, one universe, before the check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request {
    slots: [u8; SLOTS],
}

impl Default for Request {
    fn default() -> Self {
        Self::new()
    }
}

impl Request {
    /// A request with every channel at 0.
    pub const fn new() -> Self {
        Self { slots: [0; SLOTS] }
    }

    /// A request with these values; slot 0 is channel 1.
    pub const fn from_slots(slots: [u8; SLOTS]) -> Self {
        Self { slots }
    }

    /// Sets a channel, 1 to 512; returns false for a channel outside that range.
    pub fn set(&mut self, channel: u16, value: u8) -> bool {
        match slot(channel) {
            Some(i) => {
                self.slots[i] = value;
                true
            }
            None => false,
        }
    }

    /// The value of a channel, 1 to 512.
    pub fn get(&self, channel: u16) -> Option<u8> {
        slot(channel).map(|i| self.slots[i])
    }

    /// Every value; slot 0 is channel 1.
    pub fn slots(&self) -> &[u8; SLOTS] {
        &self.slots
    }
}

/// The values of one universe after the safety check. Only [`crate::SafetyCheck`] creates one:
/// the field is private and no constructor is public (FR-001, ASR-3). A copy of a checked frame
/// is still checked, so it is `Clone`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedFrame {
    slots: [u8; SLOTS],
}

impl CheckedFrame {
    /// The frame with every channel at 0; only the check uses it.
    pub(crate) const fn zero() -> Self {
        Self { slots: [0; SLOTS] }
    }

    /// Every value; slot 0 is channel 1.
    pub fn slots(&self) -> &[u8; SLOTS] {
        &self.slots
    }

    /// The value of a channel, 1 to 512.
    pub fn get(&self, channel: u16) -> Option<u8> {
        slot(channel).map(|i| self.slots[i])
    }

    /// The values to write; only the check holds a mutable frame.
    pub(crate) fn slots_mut(&mut self) -> &mut [u8; SLOTS] {
        &mut self.slots
    }
}

/// The slot index of a channel, 1 to 512.
fn slot(channel: u16) -> Option<usize> {
    let index = usize::from(channel).checked_sub(1)?;
    (index < SLOTS).then_some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_count_from_1_to_512() {
        let mut request = Request::new();
        assert!(!request.set(0, 1));
        assert!(!request.set(513, 1));
        assert!(request.set(1, 7) && request.set(512, 9));
        assert_eq!(request.slots()[0], 7);
        assert_eq!(request.get(512), Some(9));
        assert_eq!(request.get(0), None);
    }
}
