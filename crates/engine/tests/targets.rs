//! Live values on a fixture, a selection and a group (FR-001 to FR-005, FR-008, FR-018).

#![cfg(test)]

mod common;

use common::*;
use engine::{Function, Refused, Skipped, Target};
use proptest::prelude::*;
use venue::{Function as V, Venue};

#[test]
fn a_fixture_a_selection_and_a_group_are_targets() {
    let mut engine = engine();
    let one = engine.set(&fixture("par-2"), Function::Dimmer, 10).unwrap();
    assert_eq!((one.set, one.fixtures.len()), (1, 0));
    engine.select(&[id("par-1"), id("head")]).unwrap();
    engine
        .set(&Target::Selection, Function::Dimmer, 20)
        .unwrap();
    assert_eq!(changed(&mut engine), [(1, 20), (40, 20), (50, 10)]);
    engine.deselect(&[id("head")]);
    engine
        .set(&Target::Selection, Function::Dimmer, 30)
        .unwrap();
    assert_eq!(changed(&mut engine), [(1, 20), (40, 30), (50, 10)]);
    engine.set(&group("right"), Function::Dimmer, 40).unwrap();
    assert_eq!(changed(&mut engine), [(1, 20), (40, 40), (50, 40)]);
    engine.clear_selection();
    assert_eq!(engine.selection().count(), 0);
    assert_eq!(sent(&mut engine, 1), 20, "values stay");
}

#[test]
fn each_function_reaches_its_slots() {
    use Function as F;
    let cases = [
        ("par-1", F::Dimmer, 9, vec![(40, 9)]),
        ("par-1", F::Red, 9, vec![(41, 9)]),
        ("par-1", F::Green, 9, vec![(42, 9)]),
        ("par-1", F::Blue, 9, vec![(43, 9)]),
        ("par-1", F::Other(V::Blue), 9, vec![(43, 9)]),
        ("odd", F::Shutter, 9, vec![(60, 9)]),
        // Strobe shares the shutter channel in 100 to 200.
        ("odd", F::Strobe, 0, vec![(60, 100)]),
        ("odd", F::Strobe, 255, vec![(60, 200)]),
        ("odd", F::ColorWheel, 9, vec![(62, 9)]),
        ("odd", F::Custom("haze".into()), 9, vec![(61, 9)]),
        ("odd", F::Channel(2), 9, vec![(61, 9)]),
        ("head", F::Other(V::PanTiltSpeed), 9, vec![(6, 9)]),
    ];
    for (name, function, value, expected) in cases {
        let mut engine = engine();
        engine.set(&fixture(name), function.clone(), value).unwrap();
        assert_eq!(changed(&mut engine), expected, "{name} {function:?}");
    }
}

/// Every function of a one-channel profile, also those no fixture of the venue has.
#[test]
fn white_amber_uv_and_the_other_functions_reach_a_channel() {
    for (function, channel) in [
        (Function::White, V::White),
        (Function::Amber, V::Amber),
        (Function::Uv, V::Uv),
        (Function::Strobe, V::Strobe),
        (Function::Other(V::GoboWheel), V::GoboWheel),
        (Function::Other(V::Zoom), V::Zoom),
    ] {
        let mut parts = parts();
        let par = parts.profiles.iter_mut().find(|p| p.id == id("par"));
        par.unwrap().channels[3].function = channel;
        let mut engine = engine::Engine::new(Venue::build(parts));
        engine.set(&fixture("par-1"), function, 77).unwrap();
        assert_eq!(changed(&mut engine), [(43, 77)], "{channel:?}");
    }
}

#[test]
fn a_mixed_selection_names_the_fixtures_without_the_function() {
    let mut engine = engine();
    engine
        .select(&[id("par-1"), id("head"), id("odd"), id("par-2")])
        .unwrap();
    let skipped = engine.set(&Target::Selection, Function::Red, 5).unwrap();
    let expected = Skipped {
        fixtures: vec![id("head"), id("odd")],
        set: 2,
    };
    assert_eq!(skipped, expected);
    assert_eq!(changed(&mut engine), [(41, 5), (51, 5)]);
}

#[test]
fn pan_and_tilt_split_into_coarse_and_fine() {
    let mut engine = engine();
    engine.set(&fixture("head"), Function::Pan, 0x1234).unwrap();
    engine
        .set(&fixture("head"), Function::Tilt, 0xABCD)
        .unwrap();
    assert_eq!(
        changed(&mut engine),
        [(2, 0x12), (3, 0x34), (4, 0xAB), (5, 0xCD)]
    );
    // No fine channel: the high byte only.
    engine.clear(&fixture("head")).unwrap();
    engine
        .set(&fixture("basic"), Function::Pan, 0x1234)
        .unwrap();
    engine
        .set(&fixture("basic"), Function::Other(V::Tilt), u16::MAX)
        .unwrap();
    assert_eq!(changed(&mut engine), [(21, 0x12), (22, 0xFF)]);
}

#[test]
fn a_group_value_follows_a_change_of_its_members() {
    let mut engine = engine();
    engine.set(&group("left"), Function::Dimmer, 99).unwrap();
    assert_eq!(changed(&mut engine), [(1, 99), (40, 99)]);
    let mut parts = parts();
    parts.groups[0].fixtures = vec![id("par-1"), id("par-2")];
    engine.update_venue(Venue::build(parts)).unwrap();
    assert_eq!(changed(&mut engine), [(40, 99), (50, 99)]);
}

#[test]
fn clearing_returns_the_channels_to_the_defaults() {
    let targets = [fixture("par-1"), Target::Selection, group("left")];
    for target in targets {
        let mut engine = engine();
        engine.select(&[id("par-1")]).unwrap();
        engine.set(&fixture("basic"), Function::Dimmer, 50).unwrap();
        engine.set(&target, Function::Dimmer, 60).unwrap();
        engine.clear(&target).unwrap();
        assert_eq!(changed(&mut engine), [(20, 50)], "{target:?}");
        engine.clear(&fixture("basic")).unwrap();
        assert_eq!(sent(&mut engine, 20), 7, "the profile default");
    }
}

/// A clear reaches the values that came in through a group, and leaves its other members alone.
#[test]
fn clearing_one_member_masks_the_group_value_for_it_only() {
    let mut engine = engine();
    engine.set(&group("right"), Function::Dimmer, 60).unwrap();
    engine.clear(&fixture("par-1")).unwrap();
    assert_eq!(changed(&mut engine), [(50, 60)]);
    engine.set(&group("right"), Function::Red, 61).unwrap();
    assert_eq!(changed(&mut engine), [(41, 61), (50, 60), (51, 61)]);
    // Clearing a group also clears what its members got elsewhere.
    engine.clear(&group("left")).unwrap();
    assert_eq!(changed(&mut engine), [(50, 60), (51, 61)]);
}

#[test]
fn a_wrong_value_or_target_is_refused_and_earlier_values_stay() {
    let mut engine = engine();
    engine.set(&fixture("par-1"), Function::Dimmer, 10).unwrap();
    engine.set(&fixture("head"), Function::Pan, 300).unwrap();
    let before = changed(&mut engine);
    let par = fixture("par-1");
    let refusals = [
        (par.clone(), Function::Dimmer, 256),
        (group("right"), Function::Custom("haze".into()), 256),
        (par.clone(), Function::Channel(1), 256),
    ];
    for (target, function, value) in refusals {
        let result = engine.set(&target, function.clone(), value);
        assert_eq!(result, Err(Refused::OutOfRange { function, value }));
    }
    for function in [
        Function::Channel(0),
        Function::Channel(513),
        Function::Custom(String::new()),
        Function::Other(V::PanFine),
        Function::Other(V::TiltFine),
    ] {
        let result = engine.set(&par, function.clone(), 1);
        assert_eq!(result, Err(Refused::NoSuchFunction(function)));
    }
    let nobody = Err(Refused::UnknownFixture(id("nobody")));
    assert_eq!(engine.set(&fixture("nobody"), Function::Dimmer, 1), nobody);
    let nobody = Err(Refused::UnknownFixture(id("nobody")));
    assert_eq!(engine.clear(&fixture("nobody")), nobody);
    assert_eq!(engine.select(&[id("par-2"), id("nobody")]), nobody);
    assert_eq!(engine.selection().count(), 0, "none of them");
    let none = Err(Refused::UnknownGroup(id("none")));
    assert_eq!(engine.set(&group("none"), Function::Dimmer, 1), none);
    assert_eq!(
        engine.clear(&group("none")),
        Err(Refused::UnknownGroup(id("none")))
    );
    assert_eq!(changed(&mut engine), before);
}

#[test]
fn an_empty_target_changes_nothing_and_says_so() {
    let mut engine = engine();
    for target in [Target::Selection, group("empty")] {
        let skipped = engine.set(&target, Function::Dimmer, 255).unwrap();
        assert_eq!(skipped, Skipped::default());
    }
    assert_eq!(changed(&mut engine), []);
}

proptest! {
    /// Any run of sets ends in the values of the last set per channel.
    #[test]
    fn the_last_set_per_channel_wins(
        steps in prop::collection::vec((any_target(), any_value()), 1..20)
    ) {
        let mut all = engine();
        for (target, (function, value)) in &steps {
            all.set(target, function.clone(), *value).unwrap();
        }
        let mut expected = *engine().update(0);
        for (target, (function, value)) in &steps {
            // The channels of this set alone, found by two values that differ in every byte.
            let mut low = engine();
            let mut high = engine();
            low.set(target, function.clone(), 0).unwrap();
            high.set(target, function.clone(), function.max()).unwrap();
            let mut alone = engine();
            alone.set(target, function.clone(), *value).unwrap();
            let (low, high, alone) = (*low.update(0), *high.update(0), *alone.update(0));
            for slot in 0..512 {
                if low[slot] != high[slot] {
                    expected[slot] = alone[slot];
                }
            }
        }
        prop_assert_eq!(all.update(0), &expected);
    }
}
