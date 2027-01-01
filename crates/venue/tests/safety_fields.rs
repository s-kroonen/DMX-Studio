//! The venue fields of the safety check (DMX-14 FR-002, FR-012, FR-017, FR-025): they save and
//! load, older folders load with the defaults, and faulty values are errors.
#![cfg(test)]

mod common;

use std::path::Path;

use venue::{
    BlackoutStage, DEFAULT_WAIT_MS, FixtureLimit, Item, Limit, Motion, Problem, ProgramKind,
    ProgramRange, SafetySettings, Venue, VenueParts, load, save,
};

/// The full venue with the moving head of the v1 file as its first fixture's profile.
fn parts() -> VenueParts {
    common::full_parts()
}

/// Index of the first fixture and of its profile.
fn first(parts: &VenueParts) -> (usize, usize) {
    let fixture = &parts.fixtures[0];
    let profile = parts
        .profiles
        .iter()
        .position(|p| p.id == fixture.profile)
        .unwrap();
    (0, profile)
}

fn errors_about(venue: &Venue, item: &Item) -> Vec<String> {
    venue
        .problems()
        .iter()
        .filter(|p| p.is_error() && &p.item == item)
        .map(|p| p.reason.clone())
        .collect()
}

#[test]
fn every_new_field_comes_back_equal() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    parts.safety = SafetySettings {
        zone_protection: false,
        fault_blackout: BlackoutStage::Normal,
        steps: true,
    };
    let profile = &mut parts.profiles[p];
    profile.channels[0].limit = Some(Limit { min: 10, max: 200 });
    profile.motion = Some(Motion {
        pan_deg_per_s: profile.pan.as_ref().map(|_| 180.0),
        tilt_deg_per_s: profile.tilt.as_ref().map(|_| 90.0),
    });
    profile.dimmer_response_ms = Some(120);
    let channel = profile.channels[0].number;
    let fixture = &mut parts.fixtures[f];
    fixture.limits = vec![FixtureLimit {
        channel,
        min: 20,
        max: 100,
    }];
    fixture.default_wait_ms = 4_500;
    fixture.zone_protection = false;
    let venue = Venue::build(parts);
    let folder = common::scratch("safety-fields").join("venue");
    save(&venue, &folder).unwrap();
    let back = load(&folder).unwrap();
    assert_eq!(back, venue);
    assert_eq!(back.parts().safety, venue.parts().safety);
}

#[test]
fn folders_saved_before_load_with_the_defaults() {
    for system in ["saved-on-windows", "saved-on-linux"] {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join(system)
            .join("papa-kamer");
        let venue = load(&folder).unwrap();
        let parts = venue.parts();
        assert_eq!(parts.safety, SafetySettings::default(), "{system}");
        assert!(parts.safety.zone_protection);
        assert_eq!(parts.safety.fault_blackout, BlackoutStage::Hard);
        assert!(!parts.safety.steps, "{system}");
        for fixture in &parts.fixtures {
            assert!(fixture.limits.is_empty());
            assert_eq!(fixture.default_wait_ms, DEFAULT_WAIT_MS);
            assert!(fixture.zone_protection);
        }
        for profile in &parts.profiles {
            assert!(profile.motion.is_none() && profile.dimmer_response_ms.is_none());
            assert!(profile.channels.iter().all(|c| c.limit.is_none()));
        }
    }
}

#[test]
fn default_values_are_left_out_of_the_files() {
    let venue = common::full_venue();
    let folder = common::scratch("safety-defaults").join("venue");
    save(&venue, &folder).unwrap();
    for file in ["venue.json", "fixtures.json"] {
        let text = std::fs::read_to_string(folder.join(file)).unwrap();
        for field in [
            "safety",
            "limits",
            "default_wait_ms",
            "zone_protection",
            "fault_blackout",
            "steps",
        ] {
            assert!(!text.contains(field), "{file} holds {field}");
        }
    }
}

#[test]
fn safety_profile_limit_min_above_max_is_an_error() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    parts.profiles[p].channels[0].limit = Some(Limit { min: 200, max: 100 });
    let fixture = parts.fixtures[f].id.clone();
    let profile = parts.profiles[p].id.clone();
    let venue = Venue::build(parts);
    assert!(
        errors_about(&venue, &Item::Profile(profile))
            .iter()
            .any(|r| r.contains("limit 200 to 100"))
    );
    assert!(!venue.has_output(&fixture));
}

#[test]
fn safety_fixture_limit_wider_than_profile_switches_fixture_off() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    let channel = parts.profiles[p].channels[0].number;
    parts.profiles[p].channels[0].limit = Some(Limit { min: 10, max: 200 });
    parts.fixtures[f].limits = vec![FixtureLimit {
        channel,
        min: 5,
        max: 100,
    }];
    let fixture = parts.fixtures[f].id.clone();
    let venue = Venue::build(parts.clone());
    assert!(
        errors_about(&venue, &Item::Fixture(fixture.clone()))
            .iter()
            .any(|r| r.contains("not inside 10 to 200"))
    );
    assert!(!venue.has_output(&fixture));

    parts.fixtures[f].limits[0].min = 10;
    assert!(Venue::build(parts).has_output(&fixture));
}

#[test]
fn safety_fixture_limit_on_unknown_channel_switches_fixture_off() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    let outside = parts.profiles[p].channel_count + 1;
    parts.fixtures[f].limits = vec![FixtureLimit {
        channel: outside,
        min: 0,
        max: 10,
    }];
    let fixture = parts.fixtures[f].id.clone();
    let venue = Venue::build(parts);
    assert!(
        errors_about(&venue, &Item::Fixture(fixture.clone()))
            .iter()
            .any(|r| r.contains("outside the profile"))
    );
    assert!(!venue.has_output(&fixture));
}

#[test]
fn safety_fixture_limit_channel_twice_is_an_error() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    let channel = parts.profiles[p].channels[0].number;
    let limit = FixtureLimit {
        channel,
        min: 0,
        max: 10,
    };
    parts.fixtures[f].limits = vec![limit, limit];
    let fixture = parts.fixtures[f].id.clone();
    let venue = Venue::build(parts);
    assert!(
        errors_about(&venue, &Item::Fixture(fixture.clone()))
            .iter()
            .any(|r| r.contains("listed twice"))
    );
    assert!(!venue.has_output(&fixture));
}

#[test]
fn safety_program_channel_without_off_value_is_an_error() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    let profile = &mut parts.profiles[p];
    let channel = profile.channels[0].number;
    profile.program_ranges.push(ProgramRange {
        channel,
        min: 0,
        max: 255,
        kind: ProgramKind::Program,
    });
    let fixture = parts.fixtures[f].id.clone();
    let profile = parts.profiles[p].id.clone();
    let venue = Venue::build(parts);
    assert!(
        errors_about(&venue, &Item::Profile(profile))
            .iter()
            .any(|r| r.contains("no off value"))
    );
    assert!(!venue.has_output(&fixture));
}

#[test]
fn program_off_value_is_the_default_or_the_lowest_value_outside() {
    let mut profile = parts().profiles[first(&parts()).1].clone();
    let channel = profile.channels[0].number;
    profile.channels[0].default = 3;
    profile.program_ranges = vec![ProgramRange {
        channel,
        min: 10,
        max: 255,
        kind: ProgramKind::Program,
    }];
    assert_eq!(profile.program_off_value(channel), Some(3));
    profile.program_ranges[0].min = 0;
    profile.program_ranges[0].max = 7;
    assert_eq!(profile.program_off_value(channel), Some(8));
}

#[test]
fn safety_motion_speed_zero_or_not_finite_is_an_error() {
    for speed in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut parts = parts();
        let (f, p) = first(&parts);
        assert!(
            parts.profiles[p].pan.is_some(),
            "the test needs a moving head"
        );
        parts.profiles[p].motion = Some(Motion {
            pan_deg_per_s: Some(speed),
            tilt_deg_per_s: None,
        });
        let fixture = parts.fixtures[f].id.clone();
        let profile = parts.profiles[p].id.clone();
        let venue = Venue::build(parts);
        assert!(
            errors_about(&venue, &Item::Profile(profile))
                .iter()
                .any(|r| r.contains("pan speed")),
            "{speed}"
        );
        assert!(!venue.has_output(&fixture), "{speed}");
    }
}

#[test]
fn safety_dimmer_response_out_of_range_is_an_error() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    parts.profiles[p].dimmer_response_ms = Some(10_001);
    let fixture = parts.fixtures[f].id.clone();
    let venue = Venue::build(parts.clone());
    assert!(!venue.has_output(&fixture));
    parts.profiles[p].dimmer_response_ms = Some(10_000);
    assert!(Venue::build(parts).has_output(&fixture));
}

#[test]
fn safety_default_wait_out_of_range_is_an_error() {
    let mut parts = parts();
    let (f, _) = first(&parts);
    parts.fixtures[f].default_wait_ms = 60_001;
    let fixture = parts.fixtures[f].id.clone();
    let venue = Venue::build(parts.clone());
    assert!(
        errors_about(&venue, &Item::Fixture(fixture.clone()))
            .iter()
            .any(|r| r.contains("default wait"))
    );
    assert!(!venue.has_output(&fixture));
    parts.fixtures[f].default_wait_ms = 60_000;
    assert!(Venue::build(parts).has_output(&fixture));
}

#[test]
fn dimmer_dark_value_other_than_0_is_a_warning() {
    let mut parts = parts();
    let (f, p) = first(&parts);
    let profile = &mut parts.profiles[p];
    let dimmer = profile
        .dark
        .iter_mut()
        .find(|d| {
            matches!(
                profile_function(&profile.channels, d.channel),
                Some(venue::Function::Dimmer)
            )
        })
        .unwrap();
    dimmer.value = 255;
    let fixture = parts.fixtures[f].id.clone();
    let profile = parts.profiles[p].id.clone();
    let venue = Venue::build(parts);
    let warning = venue
        .problems()
        .iter()
        .find(|p| p.item == Item::Profile(profile.clone()))
        .unwrap();
    assert!(!warning.is_error() && warning.reason.contains("hard blackout sends 0"));
    assert!(venue.has_output(&fixture));
}

fn profile_function(channels: &[venue::Channel], number: u16) -> Option<venue::Function> {
    channels
        .iter()
        .find(|c| c.number == number)
        .map(|c| c.function)
}

#[test]
fn safety_protection_off_warns_for_venue_and_fixture() {
    let mut parts = parts();
    let (f, _) = first(&parts);
    parts.safety.zone_protection = false;
    parts.fixtures[f].zone_protection = false;
    let fixture = parts.fixtures[f].id.clone();
    let venue = Venue::build(parts);
    let warns = |item: Item| {
        venue.problems().iter().any(|p: &Problem| {
            !p.is_error() && p.item == item && p.reason.contains("zone protection")
        })
    };
    assert!(warns(Item::Venue));
    assert!(warns(Item::Fixture(fixture.clone())));
    assert!(venue.has_output(&fixture));
}

/// A fixture that hangs inside a keep-out zone, or within 5 cm of it, gets a warning that names
/// the zone; 10 cm away it does not (owner, 2026-12-09).
#[test]
fn safety_fixture_inside_keep_out_zone_warns() {
    let warned = |x: f64| {
        let mut parts = parts();
        parts.fixtures[0].position = venue::Point3 { x, y: 1.2, z: 1.0 };
        let fixture = parts.fixtures[0].id.clone();
        let venue = Venue::build(parts);
        venue.problems().iter().any(|p: &Problem| {
            !p.is_error()
                && p.item == Item::Fixture(fixture.clone())
                && p.reason.contains("keep-out zone corner")
        })
    };
    // The "corner" prism spans x -1.2 to -0.8 at y 1.2.
    assert!(warned(-0.9), "inside");
    assert!(warned(-0.77), "3 cm outside");
    assert!(!warned(-0.7), "10 cm outside");
}

/// A fixture on a universe the output does not drive gets a warning (owner, 2026-12-09).
#[test]
fn safety_fixture_on_undriven_universe_warns() {
    let mut parts = parts();
    parts.fixtures[0].address.universe = 2;
    let fixture = parts.fixtures[0].id.clone();
    let venue = Venue::build(parts);
    let warnings: Vec<_> = venue
        .problems()
        .iter()
        .filter(|p| !p.is_error() && p.item == Item::Fixture(fixture.clone()))
        .map(|p| p.reason.clone())
        .collect();
    assert!(
        warnings
            .iter()
            .any(|r| r.contains("universe 2 has no output")),
        "{warnings:?}"
    );
    let driven = Venue::build(common::full_parts());
    assert!(
        !driven
            .problems()
            .iter()
            .any(|p| p.reason.contains("has no output")),
        "no warning on universe 1"
    );
}

/// A limit on a program channel that excludes its off value is an error, in the profile and in
/// the fixture, and the fixture has no output: blackout and a refused program send the off
/// value (owner, 2026-12-10).
#[test]
fn safety_limit_that_excludes_the_program_off_value_is_an_error() {
    // Program channel: 10 to 255 start a program, so the off value is the default 3.
    let program_parts = || {
        let mut parts = parts();
        let (_, p) = first(&parts);
        let profile = &mut parts.profiles[p];
        profile.channels[0].default = 3;
        let channel = profile.channels[0].number;
        profile.program_ranges.push(ProgramRange {
            channel,
            min: 10,
            max: 255,
            kind: ProgramKind::Program,
        });
        parts
    };
    let excluded = |venue: &Venue, item: Item| {
        errors_about(venue, &item)
            .iter()
            .any(|r| r.contains("excludes the off value 3"))
    };

    let mut parts = program_parts();
    let (f, p) = first(&parts);
    parts.profiles[p].channels[0].limit = Some(Limit { min: 5, max: 255 });
    let (fixture, profile) = (parts.fixtures[f].id.clone(), parts.profiles[p].id.clone());
    let venue = Venue::build(parts);
    assert!(excluded(&venue, Item::Profile(profile)), "profile limit");
    assert!(!venue.has_output(&fixture));

    let mut parts = program_parts();
    let (f, p) = first(&parts);
    let channel = parts.profiles[p].channels[0].number;
    parts.fixtures[f].limits = vec![FixtureLimit {
        channel,
        min: 4,
        max: 255,
    }];
    let fixture = parts.fixtures[f].id.clone();
    let venue = Venue::build(parts);
    assert!(
        excluded(&venue, Item::Fixture(fixture.clone())),
        "fixture limit"
    );
    assert!(!venue.has_output(&fixture));

    // A limit that keeps the off value is fine.
    let mut parts = program_parts();
    let (f, p) = first(&parts);
    parts.profiles[p].channels[0].limit = Some(Limit { min: 0, max: 200 });
    let fixture = parts.fixtures[f].id.clone();
    assert!(Venue::build(parts).has_output(&fixture));
}

/// FR-022: a new venue, and a folder saved before the setting existed, use hard blackout on a
/// fault, with zone protection on.
#[test]
fn safety_new_venue_uses_hard_blackout_on_a_fault() {
    let settings = SafetySettings::default();
    assert_eq!(settings.fault_blackout, BlackoutStage::Hard);
    assert!(settings.zone_protection);
    let parsed: SafetySettings = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed, settings);
}

/// DMX-15 R-3: the parts cross the link to the output process as JSON; no value changes on the way,
/// and a field the parts do not have is refused.
#[test]
fn venue_parts_come_back_equal_from_json() {
    let mut parts = parts();
    parts.fixtures[0].position.x = 0.1 + 0.2;
    parts.safety.zone_protection = false;
    let json = serde_json::to_string(&parts).unwrap();
    let back: VenueParts = serde_json::from_str(&json).unwrap();
    assert_eq!(back, parts);
    parts.room = None;
    parts.zones = None;
    let json = serde_json::to_string(&parts).unwrap();
    assert_eq!(serde_json::from_str::<VenueParts>(&json).unwrap(), parts);

    let unknown = json.replacen('{', r#"{"extra":1,"#, 1);
    assert!(serde_json::from_str::<VenueParts>(&unknown).is_err());
}

/// Steps off stay out of the file also when another setting is in it, so a venue of DMX-14 saves
/// the same bytes.
#[test]
fn steps_are_in_the_file_only_when_on() {
    for steps in [false, true] {
        let mut parts = parts();
        parts.safety.zone_protection = false;
        parts.safety.steps = steps;
        let folder = common::scratch("safety-steps").join("venue");
        save(&Venue::build(parts), &folder).unwrap();
        let text = std::fs::read_to_string(folder.join("venue.json")).unwrap();
        assert!(text.contains("zone_protection"));
        assert_eq!(text.contains("steps"), steps);
        assert_eq!(load(&folder).unwrap().parts().safety.steps, steps);
    }
}
