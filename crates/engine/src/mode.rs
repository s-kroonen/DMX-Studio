//! Edit mode, show mode and the refusals of the engine (FR-016, FR-018, research R-8).

use venue::Id;

use crate::value::Function;

/// Whether setup changes are allowed. A new engine starts in edit mode; the mode is not saved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// The venue can change.
    #[default]
    Edit,
    /// Every setup change is refused; live control, blackout and release work.
    Show,
}

/// Why a call is refused; the engine is as it was before the call.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    /// Show mode is on.
    #[error("show mode is on: setup changes wait for edit mode")]
    ShowMode,
    /// The venue has no such fixture.
    #[error("fixture {0} is not in the venue")]
    UnknownFixture(Id),
    /// The venue has no such group.
    #[error("group {0} is not in the venue")]
    UnknownGroup(Id),
    /// The value is above the range of the function.
    #[error("{value} is out of range for {function:?}: 0 to {}", function.max())]
    OutOfRange {
        /// The function.
        function: Function,
        /// The value asked for.
        value: u16,
    },
    /// No profile can have this function.
    #[error("{0:?} names no channel")]
    NoSuchFunction(Function),
    /// The rate is outside 1 to 44 Hz.
    #[error("{0} Hz is outside 1 to 44 Hz")]
    Rate(u8),
}
