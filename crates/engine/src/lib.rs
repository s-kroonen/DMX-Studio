//! The engine: live values on fixtures, selections and groups become one request of 512 slots
//! per update (DMX-15). It reaches the hardware only through the link to the output process and
//! depends on neither the safety check nor an output (FR-015, ASR-3, ADR 0003).

mod layers;
mod mode;
mod steps;
mod target;
mod update_loop;
mod value;
