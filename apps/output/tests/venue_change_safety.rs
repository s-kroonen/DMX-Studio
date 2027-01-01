//! A request never meets the tables of a venue it was not computed for (FR-021).

#![cfg(test)]

mod common;

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use common::*;
use output::{Output, OutputError};
use output_process::clients::Clients;
use output_process::output_thread::{Command, OutputThread, Shared, StopReason};
use safety::{CheckedFrame, Scope};
use venue::{BlackoutStage, Venue, VenueParts};

/// Passes every frame on to the test.
struct Frames(mpsc::Sender<[u8; 512]>);

impl Output for Frames {
    fn send(&mut self, frame: &CheckedFrame, _now: u64) -> Result<(), OutputError> {
        self.0.send(*frame.slots()).unwrap();
        Ok(())
    }

    fn device_blackout(&mut self, _now: u64) -> Result<(), OutputError> {
        Ok(())
    }
}

/// Blue of the PAR in the venue `plain`.
const WASH_BLUE: usize = 13;

/// An output thread that ticks when the test says so.
struct Bench {
    thread: OutputThread<Frames>,
    shared: Arc<Shared>,
    frames: Receiver<[u8; 512]>,
}

impl Bench {
    /// With a first venue and a first request.
    fn new(venue: VenueParts, slots: &[u8; 512]) -> Self {
        let (sender, frames) = mpsc::channel();
        let shared = Arc::new(Shared::default());
        let clients = Arc::new(Clients::default());
        let thread = OutputThread::new(Frames(sender), Arc::clone(&shared), clients).unwrap();
        let mut bench = Self {
            thread,
            shared,
            frames,
        };
        bench.venue(venue);
        bench.shared.request(slots);
        bench.tick();
        bench
    }

    fn venue(&self, parts: VenueParts) {
        let venue = Box::new(Venue::build(parts));
        self.shared.command(Command::Venue(venue));
    }

    fn tick(&mut self) -> [u8; 512] {
        self.thread.tick();
        self.frames.try_recv().unwrap()
    }
}

/// The venue `plain` with the PAR on the pan channel of the head, and the head elsewhere.
fn patched_again() -> VenueParts {
    let mut parts = venue_parts("plain");
    parts.fixtures[0].address.channel = 100;
    parts.fixtures[1].address.channel = 1;
    parts
}

/// Pan at 128 and blue of the PAR at 9, every light off.
fn aimed() -> [u8; 512] {
    let mut slots = [0; 512];
    slots[PAN - 1] = 128;
    slots[WASH_BLUE - 1] = 9;
    slots
}

#[test]
fn safety_old_request_never_meets_a_new_patch() {
    for waits in [false, true] {
        let mut bench = Bench::new(venue_parts("plain"), &aimed());
        if waits {
            bench.shared.request(&aimed());
        }
        bench.venue(patched_again());
        for _ in 0..3 {
            // In the new venue slot 1 is a dimmer and slot 13 belongs to nothing.
            assert_eq!(bench.tick(), aimed(), "as before");
        }
        // The dimmer of the PAR is at slot 1 in the new venue, and a dark request keeps it dark.
        bench.shared.request(&[0; 512]);
        assert_eq!(bench.tick(), [0; 512]);
        let mut slots = [0; 512];
        slots[PAN - 1] = 7;
        bench.shared.request(&slots);
        assert_eq!(bench.tick()[PAN - 1], 7, "the PAR takes its dimmer");
    }
}

/// The old request lights nothing in the new patch when the host stops before a new one.
#[test]
fn safety_host_that_stops_after_a_venue_lights_nothing() {
    for reason in [StopReason::Bye, StopReason::Closed] {
        let mut bench = Bench::new(venue_parts("plain"), &aimed());
        bench.venue(patched_again());
        bench.shared.command(Command::Stop(reason));
        for _ in 0..3 {
            let slots = bench.tick();
            let pan = if reason == StopReason::Bye { 128 } else { 0 };
            assert_eq!(slots[PAN - 1], pan, "the head keeps its channels");
            assert_eq!(slots[WASH_BLUE - 1], if pan == 0 { 0 } else { 9 });
        }
    }
}

/// A switch of zone protection after a venue counts for that venue.
#[test]
fn safety_protection_switched_after_a_venue_stays_switched() {
    let mut slots = [0; 512];
    let [pan, pan_fine] = dmx(0.0, 540.0).to_be_bytes();
    let [tilt, tilt_fine] = dmx(0.0, 270.0).to_be_bytes();
    slots[..5].copy_from_slice(&[pan, pan_fine, tilt, tilt_fine, 255]);
    let mut unprotected = venue_parts("dark");
    unprotected.safety.zone_protection = false;
    let mut bench = Bench::new(unprotected.clone(), &slots);
    for _ in 0..3 {
        bench.venue(unprotected.clone());
        bench
            .shared
            .command(Command::ZoneProtection(Scope::Venue, false));
        bench
            .shared
            .command(Command::ZoneProtection(Scope::Venue, true));
    }
    bench.shared.request(&slots);
    for _ in 0..3 {
        assert_eq!(bench.tick()[SPOT_DIMMER - 1], 0, "dark in the dark zone");
    }
}

/// Blackout does not wait for the request that follows a venue.
#[test]
fn safety_blackout_right_after_a_venue_goes_out_at_once() {
    let mut slots = [0; 512];
    slots[WASH_DIMMER - 1] = 200;
    let mut bench = Bench::new(venue_parts("plain"), &slots);
    assert_eq!(bench.tick()[WASH_DIMMER - 1], 200);
    bench.venue(patched_again());
    bench
        .shared
        .command(Command::Blackout(BlackoutStage::Normal));
    assert_eq!(bench.tick()[WASH_DIMMER - 1], 0);
}
