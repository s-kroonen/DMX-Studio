//! The safety check (DMX-14): the one place that turns the channel values a source asks for into
//! a [`CheckedFrame`], the only frame an output accepts (constitution VII, ASR-3, ADR 0003).
//!
//! In order, per frame: slots without a fixture to 0; fixtures the venue switched off, or that
//! count as unsafe, to their dark values; every value within its channel limit; built-in programs
//! refused while zone protection is on; then, per head, the zone rules: no position whose beam
//! can enter a keep-out zone, the light dark whenever its beam can be inside a dark zone, dark
//! before a move and until the head has surely arrived. Blackout replaces all of it while it is
//! active.
//!
//! Time comes from the caller as [`Millis`]; the crate never reads a clock. After
//! [`SafetyCheck::new`], `check`, `blackout` and `release` do not allocate.

mod blackout;
mod check;
mod frame;
mod head;
mod keep_out;
mod region;
mod report;
mod tables;
#[cfg(test)]
mod test_venue;

pub use blackout::{Stage, Trigger};
pub use check::{Origin, Refused, SafetyCheck, Scope};
pub use frame::{CheckedFrame, Millis, Request, SLOTS};
pub use report::{Cause, Entry, Reason, Report};
