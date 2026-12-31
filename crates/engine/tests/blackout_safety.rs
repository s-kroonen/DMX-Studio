//! Blackout of the engine: sent once, requests go on, live values stay (FR-009).

#![cfg(test)]

mod common;

use common::*;
use engine::{Control, Engine, Function, Mode};
use venue::BlackoutStage::{Hard, Normal};

fn controls(engine: &mut Engine) -> Vec<Control> {
    std::iter::from_fn(|| engine.take_control()).collect()
}

#[test]
fn safety_engine_blackout_sends_blackout_once_and_keeps_requests() {
    for stage in [Normal, Hard] {
        for mode in [Mode::Edit, Mode::Show] {
            let mut engine = engine();
            engine.set_mode(mode);
            engine.set(&fixture("par-1"), Function::Red, 9).unwrap();
            engine.blackout(stage);
            assert_eq!(engine.blackout_stage(), Some(stage));
            assert_eq!(controls(&mut engine), [Control::Blackout(stage)]);
            for now in 0..100 {
                assert_eq!(
                    engine.update(now)[40],
                    9,
                    "the output process holds it dark"
                );
                assert_eq!(controls(&mut engine), []);
            }
        }
    }
}

#[test]
fn safety_engine_sets_during_blackout_change_layers_only() {
    let mut engine = engine();
    engine.blackout(Normal);
    controls(&mut engine);
    engine.set(&group("right"), Function::Dimmer, 255).unwrap();
    engine.clear(&fixture("par-1")).unwrap();
    assert_eq!(changed(&mut engine), [(50, 255)]);
    assert_eq!(controls(&mut engine), [], "no release");
    assert_eq!(engine.blackout_stage(), Some(Normal));
}

#[test]
fn safety_engine_release_sends_current_values() {
    let mut engine = engine();
    engine.set(&fixture("par-1"), Function::Dimmer, 1).unwrap();
    engine.blackout(Hard);
    engine.set(&fixture("par-1"), Function::Dimmer, 2).unwrap();
    engine.release();
    assert_eq!(engine.blackout_stage(), None);
    assert_eq!(
        controls(&mut engine),
        [Control::Blackout(Hard), Control::Release]
    );
    assert_eq!(sent(&mut engine, 40), 2);
}

#[test]
fn safety_engine_normal_blackout_does_not_weaken_a_hard_one() {
    let mut engine = engine();
    engine.blackout(Normal);
    engine.blackout(Hard);
    engine.blackout(Normal);
    assert_eq!(engine.blackout_stage(), Some(Hard));
}

/// Release also answers a blackout that a fault caused in the output process, which this engine
/// did not ask for.
#[test]
fn safety_engine_release_without_own_blackout_is_sent() {
    let mut engine = engine();
    engine.release();
    assert_eq!(controls(&mut engine), [Control::Release]);
}
