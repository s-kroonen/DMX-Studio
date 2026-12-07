//! The profile calibration: defaults, round trip, checks and the v1 import (DMX-13 FR-013).
#![cfg(test)]

mod common;

use std::fs;

use venue::{AxisDirection, Calibration, Id, Venue, VenueParts, import_v1, load, save};

/// The full venue parts and the profile id of its first fixture.
fn parts_and_used_profile() -> (VenueParts, Id) {
    let parts = common::full_parts();
    let used = parts.fixtures[0].profile.clone();
    (parts, used)
}

fn fixtures_of(venue: &Venue, profile: &Id) -> Vec<Id> {
    venue
        .parts()
        .fixtures
        .iter()
        .filter(|f| &f.profile == profile)
        .map(|f| f.id.clone())
        .collect()
}

fn profile_index(parts: &VenueParts, profile: &Id) -> usize {
    parts
        .profiles
        .iter()
        .position(|p| &p.id == profile)
        .unwrap()
}

#[test]
fn a_profile_without_calibration_loads_with_the_default() {
    let (parts, _) = parts_and_used_profile();
    let mut json = serde_json::to_value(&parts.profiles[0]).unwrap();
    json.as_object_mut().unwrap().remove("calibration");
    let profile: venue::Profile = serde_json::from_value(json).unwrap();
    let c = profile.calibration;
    assert_eq!((c.pan_reference, c.tilt_reference), (None, None));
    assert_eq!((c.front_deg, c.up_deg), (0.0, 90.0));
    assert_eq!(
        (c.pan_direction, c.tilt_direction),
        (AxisDirection::Normal, AxisDirection::Normal)
    );
}

#[test]
fn the_default_reference_is_the_middle_rounded_down() {
    let (parts, used) = parts_and_used_profile();
    let profile = &parts.profiles[profile_index(&parts, &used)];
    let mut pan = profile.pan.clone().unwrap();
    pan.fine = Some(2);
    assert_eq!(pan.middle(), 32767);
    pan.fine = None;
    assert_eq!(pan.middle(), 127);
}

#[test]
fn every_calibration_field_round_trips_through_save_and_load() {
    let (mut parts, used) = parts_and_used_profile();
    let i = profile_index(&parts, &used);
    parts.profiles[i].calibration = Calibration {
        pan_reference: Some(0),
        tilt_reference: Some(0),
        front_deg: 90.0,
        up_deg: 0.0,
        pan_direction: AxisDirection::Mirrored,
        tilt_direction: AxisDirection::Mirrored,
    };
    let folder = common::scratch("calibration").join("venue");
    save(&Venue::build(parts.clone()), &folder).unwrap();
    let loaded = load(&folder).unwrap();
    assert_eq!(loaded.parts().profiles[i], parts.profiles[i]);
    let text = fs::read_to_string(folder.join(format!("profiles/{used}.json"))).unwrap();
    assert!(text.contains("\"calibration\""), "{text}");
}

#[test]
fn safety_calibration_error_switches_fixtures_off() {
    type Change = fn(&mut Calibration, &mut venue::Profile);
    let cases: [(&str, Change); 7] = [
        ("pan reference 256", |c, p| {
            p.pan.as_mut().unwrap().fine = None;
            c.pan_reference = Some(256);
        }),
        ("tilt reference 300", |c, p| {
            p.tilt.as_mut().unwrap().fine = None;
            c.tilt_reference = Some(300);
        }),
        ("front 361", |c, _| c.front_deg = 361.0),
        ("front NaN", |c, _| c.front_deg = f64::NAN),
        ("up -361", |c, _| c.up_deg = -361.0),
        ("up inf", |c, _| c.up_deg = f64::INFINITY),
        ("up NaN", |c, _| c.up_deg = f64::NAN),
    ];
    for (expected, change) in cases {
        let (mut parts, used) = parts_and_used_profile();
        let i = profile_index(&parts, &used);
        let mut calibration = parts.profiles[i].calibration.clone();
        change(&mut calibration, &mut parts.profiles[i]);
        parts.profiles[i].calibration = calibration;
        let venue = Venue::build(parts);
        let reasons: Vec<&str> = venue
            .problems()
            .iter()
            .filter(|p| p.is_error())
            .map(|p| p.reason.as_str())
            .collect();
        assert!(
            reasons.iter().any(|r| r.contains("calibration")),
            "{expected}: {reasons:?}"
        );
        let fixtures = fixtures_of(&venue, &used);
        assert!(!fixtures.is_empty());
        for fixture in fixtures {
            assert!(!venue.has_output(&fixture), "{expected}: {fixture}");
        }
    }
}

#[test]
fn safety_calibration_unknown_direction_switches_fixtures_off() {
    for field in ["pan_direction", "tilt_direction"] {
        let (mut parts, used) = parts_and_used_profile();
        let i = profile_index(&parts, &used);
        parts.profiles[i].calibration.front_deg = 45.0;
        let folder = common::scratch("calibration-direction").join("venue");
        save(&Venue::build(parts), &folder).unwrap();
        let path = folder.join(format!("profiles/{used}.json"));
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["calibration"][field] = "sideways".into();
        fs::write(&path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
        let venue = load(&folder).unwrap();
        let fixtures = fixtures_of(&venue, &used);
        assert!(!fixtures.is_empty());
        for fixture in fixtures {
            assert!(!venue.has_output(&fixture), "{field}: {fixture}");
        }
    }
}

#[test]
fn the_v1_import_gives_the_default_and_lists_it_as_guessed() {
    let (venue, report) = import_v1(&common::v1_file()).unwrap();
    for profile in &venue.parts().profiles {
        assert_eq!(
            profile.calibration,
            Calibration::default(),
            "{}",
            profile.id
        );
    }
    let notes = report
        .guessed
        .iter()
        .filter(|n| n.path.ends_with(".calibration"))
        .count();
    let heads = venue
        .parts()
        .profiles
        .iter()
        .filter(|p| p.kind == venue::Kind::MovingHead)
        .count();
    assert_eq!(notes, heads);
}
