//! Priority layers: per channel the highest layer, within a layer the last change (FR-006,
//! FR-007).

#![cfg(test)]

mod common;

use common::*;
use engine::Function;

#[test]
fn a_higher_layer_wins_per_channel() {
    let mut engine = engine();
    let par = fixture("par-1");
    engine.set_in_test_layer(&par, Function::Red, 200).unwrap();
    engine.set(&par, Function::Red, 10).unwrap();
    engine.set(&par, Function::Green, 11).unwrap();
    engine.set(&group("right"), Function::Red, 12).unwrap();
    // Red of par-1 from the higher layer although live control changed later.
    assert_eq!(changed(&mut engine), [(41, 200), (42, 11), (51, 12)]);
    // A clear takes live values only.
    engine.clear(&par).unwrap();
    assert_eq!(changed(&mut engine), [(41, 200), (51, 12)]);
}

/// Also a value equal to the default wins: 0 in the higher layer is a value.
#[test]
fn a_zero_in_a_higher_layer_wins() {
    let mut engine = engine();
    engine.set(&fixture("par-1"), Function::Red, 10).unwrap();
    engine
        .set_in_test_layer(&fixture("par-1"), Function::Red, 0)
        .unwrap();
    assert_eq!(sent(&mut engine, 41), 0);
}

#[test]
fn within_a_layer_the_last_change_wins() {
    let mut engine = engine();
    engine.set(&fixture("par-1"), Function::Dimmer, 1).unwrap();
    engine.set(&group("left"), Function::Dimmer, 2).unwrap();
    assert_eq!(sent(&mut engine, 40), 2, "group after fixture");
    engine.set(&group("right"), Function::Dimmer, 3).unwrap();
    assert_eq!(sent(&mut engine, 40), 3, "between two groups");
    engine.set(&group("left"), Function::Dimmer, 2).unwrap();
    assert_eq!(sent(&mut engine, 40), 2, "the same value again");
    engine.set(&fixture("par-1"), Function::Dimmer, 1).unwrap();
    assert_eq!(sent(&mut engine, 40), 1, "fixture after group");
    assert_eq!(sent(&mut engine, 1), 2);
    assert_eq!(sent(&mut engine, 50), 3);
    // Two functions of one channel: also the last one.
    engine.set(&fixture("odd"), Function::Strobe, 255).unwrap();
    engine.set(&fixture("odd"), Function::Shutter, 5).unwrap();
    assert_eq!(sent(&mut engine, 60), 5);
}

#[test]
fn a_channel_no_layer_sets_holds_its_default() {
    let request = *engine().update(0);
    for (slot, value) in request.iter().enumerate() {
        let expected = match slot + 1 {
            20 => 7,
            62 => 12,
            _ => 0,
        };
        assert_eq!(*value, expected, "channel {}", slot + 1);
    }
}

#[test]
fn a_fixture_on_universe_2_is_skipped() {
    let mut engine = engine();
    let skipped = engine.set(&fixture("far"), Function::Dimmer, 255).unwrap();
    assert_eq!(skipped.fixtures, [id("far")]);
    assert_eq!(skipped.set, 0);
    assert_eq!(changed(&mut engine), []);
}
