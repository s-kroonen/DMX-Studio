//! Outputs of checked frames (DMX-14): the [`Output`] trait, a [`Simulator`] that records what
//! it receives, and the [`OutputLoop`] that checks each request and turns every fault into
//! blackout (FR-022, FR-024, ADR 0003).
//!
//! An output accepts only a [`safety::CheckedFrame`], and only the safety check creates one
//! (FR-001, ASR-3). A frame cannot be built by hand:
//!
//! ```compile_fail,E0451
//! let frame = safety::CheckedFrame { slots: [0; 512] };
//! ```
//!
//! The same values as a request, which an output does not accept, compile:
//!
//! ```
//! let request = safety::Request::from_slots([0; 512]);
//! ```
//!
//! No constructor from bytes exists:
//!
//! ```compile_fail,E0599
//! let frame = safety::CheckedFrame::from_slots([0; 512]);
//! ```
//!
//! The request type has one:
//!
//! ```
//! let request = safety::Request::from_slots([0; 512]);
//! let _ = request.slots();
//! ```
//!
//! This crate holds no serial code; the DMX4ALL driver implements [`Output`] in a later item.

mod output_loop;
mod simulator;

pub use output_loop::{OutputLoop, SOURCE_TIMEOUT_MS};
pub use simulator::{Mode, Record, RecordKind, Simulator};

use safety::{CheckedFrame, Millis};

/// Why an output could not send.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutputError {
    /// The output failed.
    #[error("the output failed: {0}")]
    Failed(String),
    /// The device is not connected.
    #[error("the device is disconnected")]
    Disconnected,
}

/// Something that sends checked frames to lights.
pub trait Output {
    /// Sends one frame at a time from the caller's clock.
    fn send(&mut self, frame: &CheckedFrame, now: Millis) -> Result<(), OutputError>;

    /// Sends the device's own blackout command, after a hard blackout frame (FR-021).
    fn device_blackout(&mut self, now: Millis) -> Result<(), OutputError>;
}
