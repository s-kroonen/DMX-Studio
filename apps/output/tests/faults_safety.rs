//! A host that crashes, hangs or stops leaves the lights dark in time (FR-022).

#![cfg(test)]

mod common;

use common::*;
use link::{Message, Role};
use venue::BlackoutStage;

/// Three updates at 44 Hz. The 250 ms rule of a silent host takes longer, so a blackout within
/// this time comes from the closed connection.
const NEXT_UPDATE_MS: u64 = 80;

#[test]
fn host_process() {
    run_host();
}

/// A running host with the head and the PAR lit; the index of a lit record.
fn lit_host(output: &OutputProcess, venue: &str) -> (Host, usize) {
    let mut host = Host::start(output, venue);
    host.run(&["aim 40 255", "set wash dimmer 200"]);
    let lit = output.wait_for(0, "lit", |r| {
        r.value(SPOT_DIMMER) == Some(255) && r.value(WASH_DIMMER) == Some(200)
    });
    (host, lit)
}

/// The index of the first dark record after `from`, and its time after that record.
fn dark_after(output: &OutputProcess, from: usize) -> (usize, u64) {
    let dark = output.wait_for(from, "dark", |r| !r.is_lit());
    let records = output.records();
    (dark, records[dark].at() - records[from].at())
}

/// From `dark` on every frame is dark; true when all of them hold every channel at 0.
fn stays_dark(output: &OutputProcess, dark: usize) -> bool {
    let records = output.more(30);
    let frames: Vec<_> = records[dark..].iter().filter_map(Record::slots).collect();
    assert!(records[dark..].iter().all(|r| !r.is_lit()));
    frames.iter().all(|slots| **slots == [0; 512])
}

#[test]
fn safety_killed_host_blacks_out_at_next_update() {
    let output = OutputProcess::start();
    let (mut host, _) = lit_host(&output, "plain");
    host.kill();
    let last = output.records().len() - 1;
    let (dark, after) = dark_after(&output, last);
    assert!(after <= NEXT_UPDATE_MS, "{after} ms");
    assert!(stays_dark(&output, dark), "a hard blackout sends 0");
    let device = output.records().iter().any(|r| r.slots().is_none());
    assert!(device, "the device blackout follows");
}

#[test]
fn safety_closed_connection_blacks_out_at_fault_stage() {
    for (name, hard) in [("plain", true), ("normal-fault", false)] {
        let output = OutputProcess::start();
        let mut host = output.client(Role::Host);
        let venue = Box::new(venue_parts(name));
        host.send(&Message::Venue(venue)).unwrap();
        let mut slots = [0; 512];
        slots[TILT - 1] = 100;
        slots[SPOT_DIMMER - 1] = 255;
        slots[WASH_DIMMER - 1] = 200;
        let request = Message::Request {
            universe: 1,
            slots: &slots,
        };
        let deadline = Deadline::new();
        while !output.records().iter().any(|r| r.value(5) == Some(255)) {
            deadline.check("lit");
            host.send(&request).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        host.close();
        let last = output.records().len() - 1;
        let (dark, after) = dark_after(&output, last);
        assert!(after <= NEXT_UPDATE_MS, "{name}: {after} ms");
        assert_eq!(stays_dark(&output, dark), hard, "{name}");
        let tilt = output.records()[dark].value(TILT);
        assert_eq!(tilt, Some(if hard { 0 } else { 100 }), "{name}");
    }
}

#[test]
fn safety_silent_host_blacks_out_within_one_second() {
    let output = OutputProcess::start();
    let (mut host, _) = lit_host(&output, "plain");
    host.run(&["freeze"]);
    let last = output.records().len() - 1;
    let (dark, after) = dark_after(&output, last);
    assert!(after <= 1_000, "{after} ms");
    assert!(stays_dark(&output, dark), "the hard fault stage");
}

#[test]
fn safety_bye_gives_normal_blackout_and_keeps_aim() {
    let output = OutputProcess::start();
    let (mut host, lit) = lit_host(&output, "plain");
    host.run(&["bye"]);
    let last = output.records().len() - 1;
    let (dark, after) = dark_after(&output, last.saturating_sub(1).max(lit));
    assert!(after <= NEXT_UPDATE_MS, "{after} ms");
    assert!(!stays_dark(&output, dark), "pan and tilt stay");
    let records = output.records();
    let tilt = |i: usize| records[i].slots().map(|slots| axis(slots, TILT));
    for index in dark..records.len() {
        assert_eq!(tilt(index), tilt(lit), "no device blackout, same aim");
    }
}

#[test]
fn safety_bye_blackout_lifts_at_next_host_request() {
    let output = OutputProcess::start();
    let (mut host, lit) = lit_host(&output, "plain");
    host.run(&["bye"]);
    let dark = output.wait_for(lit, "dark", Record::is_dark);
    stays_dark(&output, dark);
    let mut next = Host::start(&output, "plain");
    next.run(&["set wash dimmer 99"]);
    output.wait_for(dark, "the next host", |r| r.value(WASH_DIMMER) == Some(99));
}

#[test]
fn safety_hard_blackout_after_crash_stays_for_next_host() {
    let output = OutputProcess::start();
    let (mut host, _) = lit_host(&output, "plain");
    host.kill();
    let (dark, _) = dark_after(&output, output.records().len() - 1);
    let mut next = Host::start(&output, "plain");
    next.run(&["set wash dimmer 99"]);
    assert!(stays_dark(&output, dark), "until a person releases it");
    next.run(&["release"]);
    output.wait_for(dark, "released", |r| r.value(WASH_DIMMER) == Some(99));
}

/// DMX-46 end to end: a release while no host is there does not bring back the old values.
#[test]
fn safety_old_values_never_return_without_a_request() {
    let output = OutputProcess::start();
    let (mut host, _) = lit_host(&output, "plain");
    host.kill();
    let (dark, _) = dark_after(&output, output.records().len() - 1);
    let mut next = output.client(Role::Host);
    next.send(&Message::Release).unwrap();
    stays_dark(&output, dark);
    drop(next);
    stays_dark(&output, dark);
}

#[test]
fn safety_no_host_holds_normal_blackout() {
    let output = OutputProcess::start();
    let watcher = output.client(Role::Watcher);
    let mut receiver = watcher.receiver().unwrap();
    let deadline = Deadline::new();
    let status = loop {
        deadline.check("the status");
        if let Message::Status(status) = receiver.read().unwrap() {
            break status;
        }
    };
    assert_eq!(status.blackout, Some(BlackoutStage::Normal));
    let records = output.more(30);
    for record in records {
        assert_eq!(record.slots(), Some(&[0; 512]), "no device blackout");
    }
}
