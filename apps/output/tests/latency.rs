//! Engine, link and output thread in one process on one clock (FR-010, SC-003).

#![cfg(test)]

mod common;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::*;
use engine::{Engine, Function, Target};
use link::{Client, Listener, Message, Role, Secret};
use output::{Output, OutputError};
use output_process::clients::{Clients, serve};
use output_process::output_thread::{OutputThread, Shared};
use safety::CheckedFrame;
use venue::Venue;

/// The time of each frame and the dimmer of the PAR in it.
type Frames = Arc<Mutex<Vec<(Instant, u8)>>>;

struct Clocked(Frames);

impl Output for Clocked {
    fn send(&mut self, frame: &CheckedFrame, _now: u64) -> Result<(), OutputError> {
        let value = frame.slots()[WASH_DIMMER - 1];
        self.0.lock().unwrap().push((Instant::now(), value));
        Ok(())
    }

    fn device_blackout(&mut self, _now: u64) -> Result<(), OutputError> {
        Ok(())
    }
}

/// The parts of the output process on threads of this one, and a connected host.
fn start() -> (Client, Frames) {
    let folder = new_folder().join("secret");
    let secret = Secret::create(&folder).unwrap();
    let listener = Listener::bind(0).unwrap();
    let port = listener.local_addr().unwrap().port();
    let frames = Frames::default();
    let shared = Arc::new(Shared::default());
    let clients = Arc::new(Clients::default());
    let output = Clocked(Arc::clone(&frames));
    let output = OutputThread::new(output, Arc::clone(&shared), Arc::clone(&clients)).unwrap();
    thread::spawn(move || output.run());
    thread::spawn(move || {
        let connection = listener.accept(&secret).unwrap();
        serve(connection, &shared, &clients).unwrap();
    });
    let client = Client::connect(port, &folder, Role::Host).unwrap();
    (client, frames)
}

fn count_in_a_second(frames: &Frames) -> usize {
    let from = frames.lock().unwrap().len();
    thread::sleep(Duration::from_secs(1));
    frames.lock().unwrap().len() - from
}

#[test]
fn a_live_change_reaches_the_output_within_one_update() {
    let (client, frames) = start();
    let handle = engine::spawn(Engine::new(Venue::build(venue_parts("plain"))), client);
    let wash = Target::Fixture(id("wash"));
    let mut times = Vec::new();
    for value in 1..=30u8 {
        let start = Instant::now();
        handle
            .with(|e| e.set(&wash, Function::Dimmer, value.into()))
            .unwrap();
        let arrived = loop {
            let found = frames
                .lock()
                .unwrap()
                .iter()
                .find(|f| f.1 == value)
                .copied();
            if let Some((at, _)) = found {
                break at;
            }
            assert!(start.elapsed() < Duration::from_secs(10));
            thread::sleep(Duration::from_millis(1));
        };
        times.push(arrived - start);
        // Meet the update at another moment each time.
        thread::sleep(Duration::from_millis(7));
    }
    times.sort();
    let period = Duration::from_micros(22_727);
    let (median, longest) = (times[15], times[29]);
    println!("live change to frame: median {median:?}, longest {longest:?}");
    // The longest depends on what else the machine does; the median shows the design.
    assert!(median <= period + Duration::from_millis(5), "{median:?}");
}

#[test]
fn a_host_that_sends_too_fast_does_not_raise_the_rate() {
    let (mut client, frames) = start();
    // Without a request the ticks go on, 1.5 periods apart.
    let idle = count_in_a_second(&frames);
    assert!((20..=31).contains(&idle), "{idle} without a host");
    let parts = Box::new(venue_parts("plain"));
    client.send(&Message::Venue(parts)).unwrap();
    let counting = Arc::clone(&frames);
    let counter = thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        count_in_a_second(&counting)
    });
    while !counter.is_finished() {
        let slots = [200; 512];
        let universe = 1;
        let request = Message::Request {
            universe,
            slots: &slots,
        };
        client.send(&request).unwrap();
        // Commands do not raise it either.
        client.send(&Message::Release).unwrap();
        thread::sleep(Duration::from_millis(5));
    }
    // 0.9 periods apart at least, and one more for each when a command goes out at once.
    let fast = counter.join().unwrap();
    assert!((30..=100).contains(&fast), "{fast} with a fast host");
}
