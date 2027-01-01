//! The pace of the updates on a fake clock, and the period in use (FR-010, FR-012).

#![cfg(test)]

mod common;

use common::*;
use engine::{Engine, Function, Lateness, Pace, Refused};

fn status(period_us: u32) -> link::Status {
    link::Status {
        period_us,
        blackout: None,
        overruns: 0,
    }
}

/// The updates in one second with a look at the clock every `step` microseconds.
fn updates_in_a_second(engine: &Engine, step: u64) -> usize {
    let mut clock = FakeClock::default();
    let mut pace = Pace::default();
    let mut count = 0;
    while clock.0 < 1_000_000 {
        count += usize::from(pace.poll(clock.0, engine.period_in_use()).is_some());
        clock.advance(step);
    }
    count
}

#[test]
fn one_request_per_period_at_each_rate() {
    let mut engine = engine();
    for hz in 1..=44 {
        engine.set_rate(hz).unwrap();
        for step in [100, 990] {
            let count = updates_in_a_second(&engine, step);
            // The period is rounded down to a microsecond, which can add the last update.
            let hz = usize::from(hz);
            assert!((hz..=hz + 1).contains(&count), "{hz} Hz: {count}");
        }
    }
}

#[test]
fn a_time_that_steps_back_counts_as_the_last_time() {
    let mut pace = Pace::default();
    assert_eq!(pace.poll(50_000, 20_000), Some(0));
    assert_eq!(pace.poll(0, 20_000), None);
    assert_eq!(pace.wait(20_000).as_micros(), 20_000);
    assert_eq!(pace.poll(69_999, 20_000), None);
    assert_eq!(pace.poll(70_500, 20_000), Some(500));
    // The next one is due from the due time, not from the late start.
    assert_eq!(pace.poll(90_000, 20_000), Some(0));
}

#[test]
fn missed_updates_are_left_out() {
    let mut pace = Pace::default();
    pace.poll(0, 20_000);
    assert_eq!(pace.poll(100_000, 20_000), Some(80_000));
    assert_eq!(pace.poll(100_001, 20_000), None, "no burst");
    assert_eq!(pace.poll(120_000, 20_000), Some(0));
}

#[test]
fn a_rate_outside_1_to_44_is_refused() {
    let mut engine = engine();
    assert_eq!(engine.period_in_use(), 22_727);
    engine.set_rate(40).unwrap();
    for hz in [0, 45, 255] {
        assert_eq!(engine.set_rate(hz), Err(Refused::Rate(hz)));
    }
    assert_eq!(engine.period_in_use(), 25_000);
}

#[test]
fn the_engine_follows_the_period_of_the_output_process() {
    let mut engine = engine();
    engine.set_output_status(status(100_000));
    assert_eq!(engine.period_in_use(), 100_000);
    assert_eq!(updates_in_a_second(&engine, 1_000), 10);
    engine.set_rate(5).unwrap();
    assert_eq!(engine.period_in_use(), 200_000, "never above the setting");
    engine.set_rate(44).unwrap();
    engine.set_output_status(status(22_727));
    assert_eq!(engine.period_in_use(), 22_727);
}

#[test]
fn a_live_change_reaches_the_next_request() {
    let mut engine = engine();
    engine.update(0);
    engine.set(&fixture("par-1"), Function::Red, 1).unwrap();
    assert_eq!(engine.update(23)[40], 1);
}

#[test]
fn lateness_gives_percentile_maximum_and_overflow() {
    let mut lateness = Lateness::default();
    assert_eq!(lateness.percentile(99), 0);
    for late in 1..=99 {
        lateness.record(late);
    }
    lateness.record(60_000);
    assert_eq!(lateness.percentile(50), 50);
    assert_eq!(lateness.percentile(99), 99);
    assert_eq!(lateness.percentile(100), 60_000);
    assert_eq!((lateness.overflow, lateness.count), (1, 100));
    assert_eq!(lateness.max_us, 60_000);
}
