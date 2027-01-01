//! Pan and tilt in small steps (FR-013, FR-014, SC-006).

#![cfg(test)]

mod common;

use common::*;
use engine::{Engine, Function, Target};
use proptest::prelude::*;
use venue::{BlackoutStage, SafetySettings, Venue, VenueParts};

/// 10,000 cases (SC-006); a coverage build only records which lines run and takes 256, as in
/// the tests of the safety check.
const CASES: u32 = if cfg!(coverage) { 256 } else { 10_000 };

/// Milliseconds between two updates at 44 Hz, rounded up.
const UPDATE: u64 = 23;

/// Degrees in one period at 44 Hz: `head` turns 45 degrees/s on its slower axis; `basic` takes
/// 2 s for a full travel, 135 degrees/s on tilt.
const HEAD_STEP: f64 = 45.0 * 0.022_727;
const BASIC_STEP: f64 = 135.0 * 0.022_727;

fn parts_with_steps() -> VenueParts {
    let mut parts = parts();
    parts.safety.steps = true;
    parts
}

fn stepping() -> Engine {
    Engine::new(Venue::build(parts_with_steps()))
}

fn aim(engine: &mut Engine, name: &str, pan: u16, tilt: u16) {
    engine.set(&fixture(name), Function::Pan, pan).unwrap();
    engine.set(&fixture(name), Function::Tilt, tilt).unwrap();
}

/// Pan and tilt of `head` in a request.
fn head_at(slots: &[u8; 512]) -> (u16, u16) {
    let axis = |slot| u16::from_be_bytes([slots[slot], slots[slot + 1]]);
    (axis(1), axis(3))
}

/// Pan and tilt of `basic`, which has no fine channels.
fn basic_at(slots: &[u8; 512]) -> (u8, u8) {
    (slots[20], slots[21])
}

fn units(degrees: f64, range: f64) -> f64 {
    degrees * 65_535.0 / range
}

/// Updates until nothing moves; the time after it and how many updates moved.
fn settle(engine: &mut Engine, mut now: u64) -> (u64, u32) {
    let mut moved = 0;
    let mut before = *engine.update(now);
    loop {
        now += UPDATE;
        let after = *engine.update(now);
        if after == before {
            return (now, moved);
        }
        moved += 1;
        before = after;
        assert!(moved < 10_000, "never arrives");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// Whatever the targets and the times of the updates: no step is longer than the slower axis
    /// covers in the time since the last one, at most one period, and the head never passes
    /// its target.
    #[test]
    fn safety_steps_never_exceed_slower_axis_per_update(
        moves in prop::collection::vec((any_move(), prop::collection::vec(0u64..60, 1..8)), 1..6)
    ) {
        let mut engine = stepping();
        let mut now = 1_000;
        let mut last = head_at(engine.update(now));
        for ((pan, tilt), waits) in moves {
            aim(&mut engine, "head", pan, tilt);
            for wait in waits {
                now += wait;
                let next = head_at(engine.update(now));
                let degrees = (wait as f64 / 1_000.0 * 45.0).min(HEAD_STEP);
                for (from, to, target, range) in
                    [(last.0, next.0, pan, 540.0), (last.1, next.1, tilt, 270.0)]
                {
                    let step = f64::from(from.abs_diff(to));
                    prop_assert!(step <= units(degrees, range), "{step} in {wait} ms");
                    prop_assert!(to.abs_diff(target) <= from.abs_diff(target));
                }
                last = next;
            }
        }
    }
}

#[test]
fn safety_steps_reach_the_target_at_the_speed_of_the_slower_axis() {
    let mut engine = stepping();
    // 90 degrees of tilt at 45 degrees/s: 2 s, 88 updates.
    aim(&mut engine, "head", 0, units(90.0, 270.0) as u16);
    engine.set(&fixture("head"), Function::Dimmer, 9).unwrap();
    let first = *engine.update(0);
    assert_eq!(first[0], 9, "only pan and tilt take steps");
    let (now, moved) = settle(&mut engine, 0);
    assert!((85..=92).contains(&moved), "{moved} updates");
    let target = (0, units(90.0, 270.0) as u16);
    assert_eq!(head_at(engine.update(now)), target);
}

#[test]
fn safety_steps_use_default_wait_without_head_speed() {
    let mut engine = stepping();
    aim(&mut engine, "basic", u16::MAX, u16::MAX);
    // Full tilt in the default wait of 2 s; pan, twice as far, at the same speed.
    let mut last = basic_at(engine.update(0));
    let mut tilt_time = None;
    for update in 1..400 {
        let next = basic_at(engine.update(update * UPDATE));
        // One coarse value may come on top: there is no fine channel.
        for (from, to, range) in [(last.0, next.0, 540.0), (last.1, next.1, 270.0)] {
            let step = f64::from(from.abs_diff(to));
            assert!(step <= (units(BASIC_STEP, range) / 256.0).ceil());
        }
        if next.1 == 255 {
            tilt_time.get_or_insert(update * UPDATE);
        }
        last = next;
    }
    assert_eq!(last, (255, 255));
    let time = tilt_time.unwrap();
    assert!((1_950..2_200).contains(&time), "{time} ms");
}

#[test]
fn safety_steps_off_for_new_venue_and_old_file() {
    assert!(!SafetySettings::default().steps);
    let mut engine = engine();
    aim(&mut engine, "head", 40_000, 50_000);
    assert_eq!(head_at(engine.update(0)), (40_000, 50_000));
}

#[test]
fn safety_steps_off_sends_target_at_once() {
    let mut engine = engine();
    engine.update(0);
    aim(&mut engine, "head", 40_000, 50_000);
    assert_eq!(head_at(engine.update(0)), (40_000, 50_000));
    aim(&mut engine, "head", 1, 2);
    assert_eq!(head_at(engine.update(1)), (1, 2));
}

#[test]
fn safety_steps_continue_from_last_sent_on_new_target() {
    let mut engine = stepping();
    aim(&mut engine, "head", 60_000, 60_000);
    let mut now = 0;
    for _ in 0..20 {
        now += UPDATE;
        engine.update(now);
    }
    let sent = head_at(engine.update(now));
    assert!(sent.0 > 0 && sent.0 < 60_000);
    aim(&mut engine, "head", 0, 0);
    let next = head_at(engine.update(now + UPDATE));
    assert!(next.0 < sent.0 && next.1 < sent.1, "back at once");
    assert!(f64::from(sent.0 - next.0) <= units(HEAD_STEP, 540.0));
    assert!(f64::from(sent.1 - next.1) <= units(HEAD_STEP, 270.0));
}

/// Steps hold for a blackout of this engine and for one of the output process.
#[test]
fn safety_steps_hold_during_blackout() {
    let status = |blackout| link::Status {
        period_us: 22_727,
        blackout,
        overruns: 0,
    };
    for own in [true, false] {
        let mut engine = stepping();
        aim(&mut engine, "head", 60_000, 60_000);
        engine.update(0);
        let sent = head_at(engine.update(UPDATE));
        if own {
            engine.blackout(BlackoutStage::Normal);
        } else {
            engine.set_output_status(status(Some(BlackoutStage::Hard)));
        }
        aim(&mut engine, "head", 50_000, 50_000);
        for update in 2..100 {
            assert_eq!(head_at(engine.update(update * UPDATE)), sent);
        }
        engine.release();
        engine.set_output_status(status(None));
        let next = head_at(engine.update(100 * UPDATE));
        assert!(next.0 > sent.0, "goes on from there");
        assert!(f64::from(next.0 - sent.0) <= units(HEAD_STEP, 540.0));
    }
}

#[test]
fn safety_steps_stop_when_profile_or_mounting_changes() {
    type Change = fn(&mut VenueParts);
    let changes: [(Change, bool); 5] = [
        (|p| p.fixtures[0].position.x = 1.0, true),
        (|p| p.fixtures[0].invert_pan = true, true),
        (|p| p.fixtures[0].tilt_offset_deg = 5.0, true),
        (|p| p.profiles[0].motion = None, true),
        // Another fixture moves: this head goes on.
        (|p| p.fixtures[1].position.x = 1.0, false),
    ];
    for (index, (change, stops)) in changes.into_iter().enumerate() {
        let mut parts = parts_with_steps();
        assert_eq!(parts.fixtures[0].id, id("head"));
        assert_eq!(parts.profiles[0].id, id("head"));
        let mut engine = stepping();
        aim(&mut engine, "head", 60_000, 60_000);
        engine.update(0);
        let sent = head_at(engine.update(UPDATE));
        change(&mut parts);
        engine.update_venue(Venue::build(parts)).unwrap();
        let (now, moved) = settle(&mut engine, 2 * UPDATE);
        let arrived = head_at(engine.update(now));
        assert_eq!(moved == 0, stops, "change {index}");
        assert_eq!(arrived, if stops { sent } else { (60_000, 60_000) });
        // A new target moves it again.
        aim(&mut engine, "head", 100, 100);
        let (now, _) = settle(&mut engine, now);
        assert_eq!(head_at(engine.update(now)), (100, 100), "change {index}");
    }
}

/// Switching steps on during a show: no jump, and the next move takes steps.
#[test]
fn safety_steps_switched_on_start_from_the_value_last_sent() {
    let mut engine = engine();
    aim(&mut engine, "head", 30_000, 30_000);
    engine.update(0);
    let venue = Venue::build(parts_with_steps());
    engine.update_venue(venue).unwrap();
    assert_eq!(head_at(engine.update(UPDATE)), (30_000, 30_000));
    aim(&mut engine, "head", 60_000, 60_000);
    let next = head_at(engine.update(2 * UPDATE));
    assert!(f64::from(next.0 - 30_000) <= units(HEAD_STEP, 540.0));
}

#[test]
fn safety_steps_never_grow_when_the_clock_steps_back_or_stands_still() {
    let mut engine = stepping();
    aim(&mut engine, "head", 60_000, 60_000);
    engine.update(0);
    let mut last = head_at(engine.update(10_000)).0;
    for now in [10_000, 5_000, 0, 9_999] {
        assert_eq!(head_at(engine.update(now)).0, last, "no time passed");
    }
    // After a long pause one period counts.
    for now in [20_000, 1_000_000] {
        let next = head_at(engine.update(now)).0;
        assert!(next > last);
        assert!(f64::from(next - last) <= units(HEAD_STEP, 540.0));
        last = next;
    }
}

/// A clear and a group value move the head in steps like any other target.
#[test]
fn safety_steps_apply_to_a_clear_and_to_groups() {
    let mut engine = stepping();
    let left = Target::Group(id("left"));
    engine.set(&left, Function::Tilt, 5_000).unwrap();
    let (now, moved) = settle(&mut engine, 0);
    assert!(moved > 5);
    engine.clear(&left).unwrap();
    let (now, moved) = settle(&mut engine, now);
    assert!(moved > 5);
    assert_eq!(head_at(engine.update(now)), (0, 0));
}
