//! A stop the caller reports (`source_stopped`) latches blackout like the 250 ms rule, and the
//! simulator records which slots changed with each frame (DMX-15, research R-4 and R-5).

#![cfg(test)]

mod common;

use common::*;
use output::{Mode, OutputLoop, RecordKind, Simulator};
use safety::{Millis, Stage, Trigger};
use venue::BlackoutStage;

/// A loop with the lamp lit by a request at 0 and one at `FRAME_MS`.
fn lit_loop(stage: BlackoutStage) -> OutputLoop<Simulator> {
    let mut output = OutputLoop::new(check(stage), Simulator::new());
    for now in [0, FRAME_MS] {
        output.request(&lit(), now);
        output.tick(now).unwrap();
    }
    assert_eq!(output.output().last_frame().unwrap()[0], 255, "lamp lit");
    output
}

/// The first four slots of the last frame: the test PAR.
fn par(output: &OutputLoop<Simulator>) -> [u8; 4] {
    let frame = output.output().last_frame().unwrap();
    [frame[0], frame[1], frame[2], frame[3]]
}

fn device_commands(output: &OutputLoop<Simulator>) -> usize {
    let records = output.output().records().iter();
    records
        .filter(|r| r.kind == RecordKind::DeviceBlackout)
        .count()
}

/// FR-022, a clean stop: the next update is a normal blackout that holds the other channels, at
/// a venue whose fault stage is hard; silence after it does not make it hard; the next request
/// lifts it, and the 250 ms rule guards that source again.
#[test]
fn safety_source_stopped_normal_lifts_at_next_request() {
    let mut output = lit_loop(BlackoutStage::Hard);
    let mut now = 2 * FRAME_MS;
    output.source_stopped(Stage::Normal, now);
    let end = now + 2_000;
    while now < end {
        output.tick(now).unwrap();
        assert_eq!(par(&output), [0, 255, 255, 255], "at {now}");
        assert_eq!(output.check().blackout_stage(), Some(Stage::Normal));
        now += FRAME_MS;
    }
    assert_eq!(device_commands(&output), 0);

    let back: Millis = now;
    output.request(&lit(), back);
    output.tick(back).unwrap();
    assert_eq!(output.check().blackout_stage(), None);
    assert_eq!(par(&output), [255; 4]);

    output.tick(back + 249).unwrap();
    assert_eq!(par(&output), [255; 4]);
    output.tick(back + 250).unwrap();
    assert_eq!(output.check().blackout_stage(), Some(Stage::Hard));
    assert_eq!(par(&output), [0; 4]);
}

/// FR-022, a closed connection at the hard stage: the next update is the hard blackout with one
/// device command; requests of the next host leave it dark until the operator releases it.
#[test]
fn safety_source_stopped_hard_waits_for_release() {
    let mut output = lit_loop(BlackoutStage::Hard);
    let mut now = 2 * FRAME_MS;
    let stage = output.check().fault_stage();
    output.source_stopped(stage, now);
    output.tick(now).unwrap();
    assert!(
        output
            .output()
            .last_frame()
            .unwrap()
            .iter()
            .all(|&v| v == 0)
    );
    assert_eq!(device_commands(&output), 1);
    for _ in 0..20 {
        now += FRAME_MS;
        output.request(&lit(), now);
        output.tick(now).unwrap();
        assert_eq!(par(&output), [0; 4], "at {now}");
        assert_eq!(output.check().blackout_stage(), Some(Stage::Hard));
    }
    assert_eq!(device_commands(&output), 1);

    output.check().release();
    now += FRAME_MS;
    output.request(&lit(), now);
    output.tick(now).unwrap();
    assert_eq!(par(&output), [255; 4]);
}

/// A clean stop never weakens a blackout that waits for the operator: neither a hard one nor one
/// the operator asked for lifts at the next request.
#[test]
fn safety_source_stopped_normal_keeps_blackout_that_waits_for_operator() {
    for (stage, trigger) in [
        (Stage::Hard, Trigger::SourceStopped),
        (Stage::Normal, Trigger::Operator),
        (Stage::Normal, Trigger::OutputFault),
    ] {
        let mut output = lit_loop(BlackoutStage::Normal);
        let now = 2 * FRAME_MS;
        output.check().blackout(stage, trigger, now);
        output.source_stopped(Stage::Normal, now);
        output.request(&lit(), now + FRAME_MS);
        output.tick(now + FRAME_MS).unwrap();
        assert_eq!(output.check().blackout_stage(), Some(stage), "{trigger:?}");
        assert_eq!(par(&output)[0], 0, "{trigger:?}");
    }
}

/// FR-012: the changed slots of a frame are the ones that differ from the last frame that went
/// out; the first frame changes every slot.
#[test]
fn simulator_records_changed_slots_of_each_frame() {
    let mut output = lit_loop(BlackoutStage::Hard);
    let mut request = lit();
    request.set(3, 7);

    // A frame that fails is not recorded and is not the frame the next one is compared with.
    output.output_mut().set_mode(Mode::Fail);
    output.request(&request, 2 * FRAME_MS);
    assert!(output.tick(2 * FRAME_MS).is_err());
    output.output_mut().set_mode(Mode::Normal);
    // The hard blackout of the fault, then its device command.
    output.tick(3 * FRAME_MS).unwrap();
    output.check().release();
    output.request(&request, 4 * FRAME_MS);
    output.tick(4 * FRAME_MS).unwrap();
    request.set(1, 8);
    request.set(4, 9);
    output.request(&request, 5 * FRAME_MS);
    output.tick(5 * FRAME_MS).unwrap();

    let simulator = output.output();
    assert_eq!(simulator.records().len(), 6);
    let every: Vec<usize> = (0..512).collect();
    assert_eq!(simulator.changed_slots(0), every, "the first frame");
    assert!(simulator.changed_slots(1).is_empty(), "the same values");
    assert_eq!(simulator.changed_slots(2), [0, 1, 2, 3], "hard blackout");
    assert_eq!(simulator.records()[3].kind, RecordKind::DeviceBlackout);
    assert!(simulator.changed_slots(3).is_empty(), "a device command");
    assert_eq!(simulator.changed_slots(4), [0, 1, 2, 3], "lit again");
    assert_eq!(simulator.changed_slots(5), [0, 3]);
    assert!(simulator.changed_slots(6).is_empty(), "no such record");
}

/// FR-022, FR-023 (DMX-46): a release while the source is still stopped, by either way of
/// stopping and at either stage, never lights its last request: the next update is a normal
/// blackout again, and only a new request lifts it.
#[test]
fn safety_release_while_source_stopped_stays_dark_until_next_request() {
    for told in [true, false] {
        for (venue_stage, stage) in [
            (BlackoutStage::Normal, Stage::Normal),
            (BlackoutStage::Hard, Stage::Hard),
        ] {
            let case = format!("told {told}, {stage:?}");
            let mut output = lit_loop(venue_stage);
            let mut now = 2 * FRAME_MS;
            if told {
                output.source_stopped(stage, now);
            } else {
                now = FRAME_MS + 250;
            }
            output.tick(now).unwrap();
            assert_eq!(output.check().blackout_stage(), Some(stage), "{case}");
            let first = output.output().records().len();

            for _ in 0..3 {
                output.check().release();
                for _ in 0..20 {
                    now += FRAME_MS;
                    output.tick(now).unwrap();
                    assert_eq!(output.check().blackout_stage(), Some(Stage::Normal));
                }
            }
            for record in &output.output().records()[first..] {
                match &record.kind {
                    RecordKind::Frame(slots) => assert_eq!(slots[0], 0, "{case}"),
                    RecordKind::DeviceBlackout => panic!("no device command: {case}"),
                }
            }

            now += FRAME_MS;
            output.request(&lit(), now);
            output.tick(now).unwrap();
            assert_eq!(output.check().blackout_stage(), None, "{case}");
            assert_eq!(par(&output), [255; 4], "{case}");
        }
    }
}
