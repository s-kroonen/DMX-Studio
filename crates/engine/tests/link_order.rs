//! What the engine thread sends, in order, to an output process that only listens (FR-009,
//! FR-021, contracts/link-protocol.md "Order").

#![cfg(test)]

mod common;

use std::path::Path;
use std::thread;
use std::time::Duration;

use common::*;
use engine::{Engine, EngineHandle, Function, LinkState};
use link::{Client, Connection, Kind, Listener, Message, Role, Secret};
use venue::BlackoutStage;

/// A connected engine and the other end of its link.
fn connected(engine: Engine) -> (EngineHandle, Connection) {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "dmx-engine-{}-{:?}",
        std::process::id(),
        thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    let secret = Secret::create(&folder).unwrap();
    let listener = Listener::bind(0).unwrap();
    let port = listener.local_addr().unwrap().port();
    let accept = thread::spawn(move || listener.accept(&secret).unwrap());
    let client = Client::connect(port, &folder, Role::Host).unwrap();
    let handle = engine::spawn(engine, client);
    (handle, accept.join().unwrap())
}

/// The kind of the next message and the value of channel 40 when it is a request.
fn next(connection: &Connection) -> (Kind, Option<u8>) {
    let mut buffer = Vec::new();
    let message = connection.read(&mut buffer).unwrap();
    let value = match &message {
        Message::Request { universe: 1, slots } => Some(slots[39]),
        _ => None,
    };
    (message.kind(), value)
}

fn answer_venue(connection: &Connection) {
    let problems = Message::VenueProblems {
        count: 0,
        codes: Vec::new(),
    };
    connection.write(&mut Vec::new(), &problems).unwrap();
}

#[test]
fn safety_engine_sends_the_venue_first_and_waits_for_its_answer() {
    let mut engine = engine();
    engine.blackout(BlackoutStage::Hard);
    let (handle, connection) = connected(engine);
    assert_eq!(next(&connection).0, Kind::Venue);
    assert_eq!(next(&connection).0, Kind::Blackout, "held over a new link");
    thread::sleep(Duration::from_millis(100));
    assert_eq!(handle.link_state(), LinkState::Starting);
    answer_venue(&connection);
    assert_eq!(next(&connection).0, Kind::Request);
    assert_eq!(handle.link_state(), LinkState::Running);
}

/// At 1 Hz the output process holds a request of up to a second ago when the release comes.
#[test]
fn safety_engine_sends_current_values_right_before_a_release() {
    let mut engine = engine();
    engine.set_rate(1).unwrap();
    engine.set(&fixture("par-1"), Function::Dimmer, 1).unwrap();
    let (handle, connection) = connected(engine);
    next(&connection);
    answer_venue(&connection);
    assert_eq!(next(&connection), (Kind::Request, Some(1)));
    for value in 2..12 {
        handle.with(|engine| {
            engine.blackout(BlackoutStage::Normal);
            engine
                .set(&fixture("par-1"), Function::Dimmer, value)
                .unwrap();
            engine.release();
        });
        let mut last = None;
        loop {
            match next(&connection) {
                (Kind::Request, seen) => last = seen,
                (Kind::Release, _) => break,
                (kind, _) => assert_eq!(kind, Kind::Blackout),
            }
        }
        assert_eq!(last, u8::try_from(value).ok(), "the request before it");
    }
}

#[test]
fn safety_engine_says_bye_last_and_only_on_a_clean_stop() {
    let (mut handle, connection) = connected(engine());
    next(&connection);
    answer_venue(&connection);
    next(&connection);
    handle.stop();
    assert_eq!(handle.link_state(), LinkState::Stopped);
    let mut last = Kind::Venue;
    let mut buffer = Vec::new();
    while let Ok(message) = connection.read(&mut buffer) {
        assert_ne!(last, Kind::Bye);
        last = message.kind();
    }
    assert_eq!(last, Kind::Bye);

    let (handle, connection) = connected(engine());
    next(&connection);
    answer_venue(&connection);
    drop(handle);
    while let Ok(message) = connection.read(&mut buffer) {
        assert_ne!(message.kind(), Kind::Bye, "a dropped handle is a crash");
    }
}

#[test]
fn a_lost_link_keeps_the_live_values_and_reports_it() {
    let (handle, connection) = connected(engine());
    handle.with(|e| e.set(&fixture("par-1"), Function::Dimmer, 9).unwrap());
    connection.close();
    while handle.link_state() == LinkState::Starting {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(matches!(handle.link_state(), LinkState::Lost(_)));
    assert_eq!(handle.with(|e| sent(e, 40)), 9);
}

/// A clean stop before the output process answered the venue is no crash (FR-022).
#[test]
fn safety_engine_says_bye_when_it_stops_before_the_venue_answer() {
    let (mut handle, connection) = connected(engine());
    assert_eq!(next(&connection).0, Kind::Venue);
    handle.stop();
    assert_eq!(handle.link_state(), LinkState::Stopped);
    assert_eq!(next(&connection).0, Kind::Bye);
}
