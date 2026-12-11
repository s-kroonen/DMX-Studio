//! The simulator records what it receives, in order and with its time (FR-024).

#![cfg(test)]

mod common;

use common::*;
use output::{Mode, Output, OutputError, Record, RecordKind, Simulator};
use safety::Request;
use venue::BlackoutStage;

#[test]
fn frames_and_device_commands_come_back_in_order_with_their_times() {
    let mut check = check(BlackoutStage::Hard);
    let mut sim = Simulator::new();
    let (frame, _) = check.check(&lit(), 0);
    let first = *frame.slots();
    sim.send(frame, 0).unwrap();
    let (frame, _) = check.check(&Request::new(), FRAME_MS);
    let second = *frame.slots();
    sim.send(frame, FRAME_MS).unwrap();
    sim.device_blackout(2 * FRAME_MS).unwrap();
    assert_eq!(
        sim.records(),
        &[
            Record {
                at: 0,
                kind: RecordKind::Frame(Box::new(first)),
            },
            Record {
                at: FRAME_MS,
                kind: RecordKind::Frame(Box::new(second)),
            },
            Record {
                at: 2 * FRAME_MS,
                kind: RecordKind::DeviceBlackout,
            },
        ]
    );
    assert_eq!(first[0], 255);
    assert_eq!(sim.last_frame(), Some(&second));
}

#[test]
fn slow_mode_stamps_records_later() {
    let mut check = check(BlackoutStage::Hard);
    let mut sim = Simulator::new();
    sim.set_mode(Mode::Slow(40));
    let (frame, _) = check.check(&lit(), 100);
    sim.send(frame, 100).unwrap();
    sim.device_blackout(200).unwrap();
    let times: Vec<_> = sim.records().iter().map(|r| r.at).collect();
    assert_eq!(times, [140, 240]);
}

#[test]
fn fail_and_disconnected_return_errors_and_record_nothing() {
    let mut check = check(BlackoutStage::Hard);
    let mut sim = Simulator::new();
    let (frame, _) = check.check(&lit(), 0);
    sim.set_mode(Mode::Fail);
    assert!(matches!(sim.send(frame, 0), Err(OutputError::Failed(_))));
    assert!(matches!(
        sim.device_blackout(0),
        Err(OutputError::Failed(_))
    ));
    sim.set_mode(Mode::Disconnected);
    assert_eq!(sim.send(frame, 0), Err(OutputError::Disconnected));
    assert_eq!(sim.device_blackout(0), Err(OutputError::Disconnected));
    assert!(sim.records().is_empty());
    assert_eq!(sim.last_frame(), None);
}
