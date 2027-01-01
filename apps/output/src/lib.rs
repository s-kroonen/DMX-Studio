//! The output process: it owns the output, checks every request of the host with the safety
//! check and turns every fault into blackout (DMX-15, FR-020 to FR-022, ADR 0003).
//!
//! The library holds the parts, so that tests reach them without a second process; the binary
//! `output-process` only starts them.

pub mod args;
pub mod clients;
pub mod notes;
pub mod output_thread;
pub mod rate;
pub mod records;
