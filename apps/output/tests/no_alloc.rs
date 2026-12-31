//! A tick of the output thread allocates nothing (FR-011).

#![cfg(test)]

mod common;

use std::sync::Arc;

use common::*;
use output::{Output, OutputError};
use output_process::clients::Clients;
use output_process::output_thread::{Command, OutputThread, Shared};
use safety::CheckedFrame;
use venue::{BlackoutStage, Venue};

/// Takes frames and keeps nothing.
struct Nothing;

impl Output for Nothing {
    fn send(&mut self, frame: &CheckedFrame, _now: u64) -> Result<(), OutputError> {
        std::hint::black_box(frame.slots());
        Ok(())
    }

    fn device_blackout(&mut self, _now: u64) -> Result<(), OutputError> {
        Ok(())
    }
}

#[test]
fn ten_thousand_ticks_allocate_nothing() {
    let shared = Arc::new(Shared::default());
    let clients = Arc::new(Clients::default());
    let mut thread = OutputThread::new(Nothing, Arc::clone(&shared), clients).unwrap();
    let venue = Venue::build(venue_parts("keep-out"));
    shared.command(Command::Venue(Box::new(venue)));
    let mut slots = [100; 512];
    shared.request(&slots);
    thread.tick();
    let mut run = |command: Option<Command>| {
        if let Some(command) = command {
            shared.command(command);
        }
        let info = allocation_counter::measure(|| {
            for tick in 0..10_000u16 {
                slots[TILT - 1] = tick.to_be_bytes()[0];
                slots[WASH_DIMMER - 1] = tick.to_be_bytes()[1];
                shared.request(&slots);
                thread.tick();
            }
        });
        assert_eq!(info.count_total, 0);
    };
    run(None);
    run(Some(Command::Blackout(BlackoutStage::Normal)));
}
