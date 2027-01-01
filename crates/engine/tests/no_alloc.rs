//! An update allocates nothing (FR-011, SC-002).

#![cfg(test)]

mod common;

use common::*;
use engine::{Function, Lateness, Pace};
use venue::BlackoutStage;

#[test]
fn ten_thousand_updates_allocate_nothing() {
    let mut parts = parts();
    parts.safety.steps = true;
    let mut engine = engine::Engine::new(venue::Venue::build(parts));
    engine.set(&group("left"), Function::Dimmer, 200).unwrap();
    engine.set(&group("right"), Function::Red, 100).unwrap();
    engine.set(&fixture("head"), Function::Pan, 40_000).unwrap();
    let mut pace = Pace::default();
    let mut lateness = Lateness::default();
    let mut run = |engine: &mut engine::Engine| {
        let info = allocation_counter::measure(|| {
            for update in 0..10_000u64 {
                let period = engine.period_in_use();
                if let Some(late) = pace.poll(update * u64::from(period), period) {
                    lateness.record(late);
                }
                std::hint::black_box(engine.update(update));
                std::hint::black_box(engine.take_control());
            }
        });
        assert_eq!(info.count_total, 0);
    };
    run(&mut engine);
    engine.blackout(BlackoutStage::Normal);
    run(&mut engine);
    engine.release();
    engine.set(&fixture("head"), Function::Tilt, 1).unwrap();
    run(&mut engine);
}
