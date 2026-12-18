//! Save and load give an equal venue (FR-012, FR-022, SC-002, SC-005).
#![cfg(test)]

mod common;

use std::time::Instant;

use proptest::prelude::*;
use venue::{
    Fixture, Group, Id, Orientation, Point3, RawAddress, Rule, Shape, StoredRule, Venue, Zone,
    load, save,
};

#[test]
fn full_venue_comes_back_equal() {
    let venue = common::full_venue();
    let folder = common::scratch("full").join("venue");
    save(&venue, &folder).unwrap();
    let back = load(&folder).unwrap();
    assert_eq!(back, venue);
    assert_eq!(back.problems(), venue.problems());
}

#[test]
fn saved_folder_loads_complete_without_a_library() {
    let venue = common::full_venue();
    let folder = common::scratch("no-library").join("venue");
    save(&venue, &folder).unwrap();
    let back = load(&folder).unwrap();
    assert_eq!(back.parts().profiles.len(), 8);
    let source = back.parts().profiles[0].source.clone().unwrap();
    assert_eq!((source.library_id.as_str(), source.revision), ("lib-1", 3));
}

#[test]
fn saving_twice_keeps_one_folder() {
    let venue = common::full_venue();
    let dir = common::scratch("twice");
    let folder = dir.join("venue");
    save(&venue, &folder).unwrap();
    save(&venue, &folder).unwrap();
    let names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(names, ["venue"]);
    assert_eq!(load(&folder).unwrap(), venue);
}

#[test]
fn files_are_lf_indented_json_sorted_by_id() {
    let mut parts = common::full_parts();
    parts.fixtures.reverse();
    let folder = common::scratch("layout").join("venue");
    save(&Venue::build(parts), &folder).unwrap();
    for name in [
        "venue.json",
        "fixtures.json",
        "room.json",
        "zones.json",
        "groups.json",
    ] {
        let text = std::fs::read_to_string(folder.join(name)).unwrap();
        assert!(!text.contains('\r'), "{name} has no CR");
        assert!(
            text.ends_with("}\n") || text.ends_with("]\n"),
            "{name} ends with a newline"
        );
        assert!(text.contains("\n  "), "{name} is indented");
    }
    let fixtures = std::fs::read_to_string(folder.join("fixtures.json")).unwrap();
    let a = fixtures.find("fx-0dbdb872").unwrap();
    let b = fixtures.find("fx-7bfa7442").unwrap();
    assert!(a < b, "fixtures sorted by id");
}

fn fixture_strategy() -> impl Strategy<Value = Fixture> {
    (
        1u16..4,
        1u16..=498,
        -2.0f64..2.0,
        -2.0f64..2.0,
        0.0f64..2.0,
        -360.0f64..=360.0,
        any::<bool>(),
    )
        .prop_map(|(universe, channel, x, y, z, yaw, invert)| Fixture {
            id: Id::new("fx").unwrap(),
            name: format!("Fixture {channel}"),
            profile: Id::new("generic-par-rgb-4ch").unwrap(),
            address: RawAddress { universe, channel },
            position: Point3 { x, y, z },
            orientation: Orientation {
                yaw_deg: yaw,
                pitch_deg: 180.0,
                roll_deg: 0.0,
            },
            invert_pan: invert,
            invert_tilt: !invert,
            pan_offset_deg: yaw / 2.0,
            tilt_offset_deg: 0.0,
            limits: Vec::new(),
            default_wait_ms: venue::DEFAULT_WAIT_MS,
            zone_protection: true,
        })
}

fn rule_strategy() -> impl Strategy<Value = StoredRule> {
    prop_oneof![
        Just(StoredRule::Known(Rule::Dark)),
        Just(StoredRule::Known(Rule::KeepOut)),
        Just(StoredRule::Known(Rule::Both)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn generated_venues_come_back_equal(
        fixtures in prop::collection::vec(fixture_strategy(), 0..20),
        rules in prop::collection::vec(rule_strategy(), 0..5),
        height in 0.5f64..10.0,
    ) {
        let mut parts = common::full_parts();
        parts.fixtures = fixtures
            .into_iter()
            .enumerate()
            .map(|(i, mut f)| { f.id = Id::new(&format!("fx-{i}")).unwrap(); f })
            .collect();
        parts.groups = vec![Group {
            id: Id::new("all").unwrap(),
            name: "All".into(),
            color: "#123abc".into(),
            fixtures: parts.fixtures.iter().map(|f| f.id.clone()).collect(),
        }];
        if let Some(room) = &mut parts.room { room.size.height = height; }
        parts.zones = Some(rules.into_iter().enumerate().map(|(i, rule)| Zone {
            id: Id::new(&format!("z-{i}")).unwrap(),
            name: format!("Zone {i}"),
            shape: Shape::Box { min: Point3 { x: 0.0, y: 0.0, z: 0.0 }, max: Point3 { x: 1.0, y: 1.0, z: height } },
            rule,
        }).collect());
        let venue = Venue::build(parts);
        let folder = common::scratch("generated").join("venue");
        save(&venue, &folder).unwrap();
        let back = load(&folder).unwrap();
        prop_assert_eq!(&back, &venue);
        let _ = std::fs::remove_dir_all(folder.parent().unwrap());
    }
}

/// SC-005: run on the venue laptop with
/// `cargo test -p venue --release --locked -- --ignored large_venue_timing --nocapture`.
#[test]
#[ignore = "timing run for SC-005; run on the venue laptop"]
fn large_venue_timing() {
    let mut parts = common::full_parts();
    let template = parts.fixtures[0].clone();
    let profile = parts.profiles[0].clone();
    parts.profiles = (0..50)
        .map(|i| {
            let mut p = profile.clone();
            p.id = Id::new(&format!("profile-{i}")).unwrap();
            p
        })
        .collect();
    parts.fixtures = (0..200u16)
        .map(|i| {
            let mut f = template.clone();
            f.id = Id::new(&format!("fx-{i}")).unwrap();
            f.profile = Id::new(&format!("profile-{}", i % 50)).unwrap();
            f.address = RawAddress {
                universe: 1 + i / 36,
                channel: 1 + (i % 36) * 14,
            };
            f
        })
        .collect();
    parts.groups = (0..20)
        .map(|i| Group {
            id: Id::new(&format!("g-{i}")).unwrap(),
            name: format!("Group {i}"),
            color: "#ff0000".into(),
            fixtures: parts
                .fixtures
                .iter()
                .step_by(i + 1)
                .map(|f| f.id.clone())
                .collect(),
        })
        .collect();
    let zone = parts.zones.as_ref().unwrap()[0].clone();
    parts.zones = Some(
        (0..50)
            .map(|i| {
                let mut z = zone.clone();
                z.id = Id::new(&format!("z-{i}")).unwrap();
                z
            })
            .collect(),
    );
    let venue = Venue::build(parts);
    let folder = common::scratch("large").join("venue");
    let start = Instant::now();
    save(&venue, &folder).unwrap();
    let saved = start.elapsed();
    let start = Instant::now();
    let back = load(&folder).unwrap();
    let loaded = start.elapsed();
    println!("large venue: save {saved:?}, load {loaded:?}");
    assert_eq!(back, venue);
    assert!(saved.as_secs_f64() < 1.0 && loaded.as_secs_f64() < 1.0);
}
