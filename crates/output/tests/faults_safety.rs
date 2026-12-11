//! Faults reach blackout at the venue's stage, on the caller's clock (FR-021, FR-022, FR-023,
//! SC-003).

#![cfg(test)]

mod common;

use common::*;
use output::{Mode, OutputLoop, RecordKind, Simulator};
use safety::{Millis, Stage, Trigger};
use venue::BlackoutStage;

/// A loop with requests every frame and the lamp lit, from 0 to `until`.
fn running(stage: BlackoutStage, until: Millis) -> OutputLoop<Simulator> {
    let mut output = OutputLoop::new(check(stage), Simulator::new());
    let mut now = 0;
    while now <= until {
        output.request(&lit(), now);
        output.tick(now).unwrap();
        now += FRAME_MS;
    }
    assert_eq!(output.output().last_frame().unwrap()[0], 255, "lamp lit");
    output
}

/// The first record at or after `from` whose frame has the lamp dark, and its time.
fn first_dark_after(output: &OutputLoop<Simulator>, from: Millis) -> Option<Millis> {
    output
        .output()
        .records()
        .iter()
        .find_map(|r| match &r.kind {
            RecordKind::Frame(slots) if r.at >= from && slots[0] == 0 => Some(r.at),
            _ => None,
        })
}

/// True when the frame is the hard blackout frame of the test venue: every slot 0.
fn is_hard(slots: &[u8; 512]) -> bool {
    slots.iter().all(|&v| v == 0)
}

/// FR-022, SC-003: a failing output reaches the venue's stage (hard by default) within 1 s:
/// the next frame that goes out is the blackout frame.
#[test]
fn safety_new_venue_output_failure_reaches_hard_blackout_within_1s() {
    let mut output = running(BlackoutStage::Hard, 230);
    let failed_at = 253;
    output.output_mut().set_mode(Mode::Fail);
    output.request(&lit(), failed_at);
    assert!(output.tick(failed_at).is_err());
    assert_eq!(output.check().blackout_stage(), Some(Stage::Hard));
    let mut now = failed_at;
    for _ in 0..10 {
        now += FRAME_MS;
        output.request(&lit(), now);
        assert!(output.tick(now).is_err(), "retried every tick");
    }
    output.output_mut().set_mode(Mode::Normal);
    now += FRAME_MS;
    output.request(&lit(), now);
    output.tick(now).unwrap();
    let frame = output.output().last_frame().unwrap();
    assert!(is_hard(frame));
    assert!(now - failed_at <= 1_000);
}

/// FR-022: after a disconnect the first frame on reconnect is the blackout frame, and it stays
/// until the operator releases it.
#[test]
fn safety_disconnect_reaches_blackout_after_reconnect_first() {
    let mut output = running(BlackoutStage::Normal, 230);
    let lost_at = 253;
    output.output_mut().set_mode(Mode::Disconnected);
    output.request(&lit(), lost_at);
    assert!(output.tick(lost_at).is_err());
    let records = output.output().records().len();
    output.output_mut().set_mode(Mode::Normal);
    let back_at = lost_at + 5 * FRAME_MS;
    for frame in 0..20 {
        let now = back_at + frame * FRAME_MS;
        output.request(&lit(), now);
        output.tick(now).unwrap();
    }
    let after: Vec<_> = output.output().records()[records..].to_vec();
    assert!(!after.is_empty());
    for record in &after {
        match &record.kind {
            RecordKind::Frame(slots) => assert_eq!(slots[0], 0, "dark at {}", record.at),
            RecordKind::DeviceBlackout => panic!("no device command at the normal stage"),
        }
    }
    assert_eq!(output.check().blackout_stage(), Some(Stage::Normal));
}

/// FR-022, SC-003: a source that stops reaches the venue's stage within 1 s.
#[test]
fn safety_stopped_source_reaches_venue_stage_within_1s() {
    for (stage, expected) in [
        (BlackoutStage::Hard, Stage::Hard),
        (BlackoutStage::Normal, Stage::Normal),
    ] {
        let mut output = running(stage, 230);
        let last_request = 230;
        let mut now = last_request;
        while now < last_request + 2_000 {
            now += FRAME_MS;
            output.tick(now).unwrap();
        }
        let dark = first_dark_after(&output, last_request).unwrap();
        assert!(dark - last_request <= 1_000, "{stage:?}: dark at {dark}");
        assert!(dark - last_request >= 250, "{stage:?}: dark at {dark}");
        assert_eq!(output.check().blackout_stage(), Some(expected));
    }
}

/// FR-021: after a hard blackout frame the device blackout command follows, once, for a fault
/// and for the operator.
#[test]
fn safety_hard_blackout_sends_device_command_after_frame() {
    // A fault.
    let mut output = running(BlackoutStage::Hard, 230);
    output.output_mut().set_mode(Mode::Fail);
    assert!(output.tick(253).is_err());
    output.output_mut().set_mode(Mode::Normal);
    // The operator, on a fresh loop.
    let mut operated = running(BlackoutStage::Normal, 230);
    operated
        .check()
        .blackout(Stage::Hard, Trigger::Operator, 240);
    for loop_ in [&mut output, &mut operated] {
        let start = loop_.output().records().len();
        for frame in 0..5 {
            let now = 276 + frame * FRAME_MS;
            loop_.request(&lit(), now);
            loop_.tick(now).unwrap();
        }
        let kinds: Vec<_> = loop_.output().records()[start..]
            .iter()
            .map(|r| &r.kind)
            .collect();
        let RecordKind::Frame(first) = kinds[0] else {
            panic!("a frame first")
        };
        assert!(is_hard(first));
        assert_eq!(kinds[1], &RecordKind::DeviceBlackout);
        let commands = kinds
            .iter()
            .filter(|k| ***k == RecordKind::DeviceBlackout)
            .count();
        assert_eq!(commands, 1);
    }
}

/// FR-023: a normal blackout from a stopped source lifts when requests come back.
#[test]
fn safety_normal_blackout_from_stopped_source_lifts_when_requests_return() {
    let mut output = running(BlackoutStage::Normal, 230);
    let mut now = 230;
    for _ in 0..30 {
        now += FRAME_MS;
        output.tick(now).unwrap();
    }
    assert_eq!(output.check().blackout_stage(), Some(Stage::Normal));
    now += FRAME_MS;
    output.request(&lit(), now);
    output.tick(now).unwrap();
    assert_eq!(output.check().blackout_stage(), None);
    assert_eq!(output.output().last_frame().unwrap()[0], 255);
}

/// FR-023: a hard blackout, or one from an output fault, waits for the operator even when
/// requests come back and the output works again.
#[test]
fn safety_hard_or_output_fault_blackout_waits_for_operator() {
    // A stopped source at the hard stage.
    let mut stopped = running(BlackoutStage::Hard, 230);
    let mut now = 230;
    for _ in 0..30 {
        now += FRAME_MS;
        stopped.tick(now).unwrap();
    }
    // An output fault at the normal stage.
    let mut faulty = running(BlackoutStage::Normal, 230);
    faulty.output_mut().set_mode(Mode::Fail);
    assert!(faulty.tick(253).is_err());
    faulty.output_mut().set_mode(Mode::Normal);
    for output in [&mut stopped, &mut faulty] {
        let stage = output.check().blackout_stage();
        assert!(stage.is_some());
        for frame in 1..=20 {
            let at = now + frame * FRAME_MS;
            output.request(&lit(), at);
            output.tick(at).unwrap();
            assert_eq!(output.output().last_frame().unwrap()[0], 0, "at {at}");
        }
        assert_eq!(output.check().blackout_stage(), stage);
        output.check().release();
        let at = now + 21 * FRAME_MS;
        output.request(&lit(), at);
        output.tick(at).unwrap();
        assert_eq!(output.output().last_frame().unwrap()[0], 255);
    }
}
