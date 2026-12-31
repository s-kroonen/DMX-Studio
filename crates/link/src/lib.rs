//! The link between the host and the output process: messages with fixed limits over loopback
//! TCP, after a mutual challenge (DMX-15, research R-2 and R-3).
//!
//! The crate knows neither the engine nor the safety check: the host and the output process both
//! use it, and only the output process links the safety code (ADR 0003).

mod auth;
mod client;
mod read;
mod secret;
mod server;
mod write;
