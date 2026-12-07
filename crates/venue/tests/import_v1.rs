//! Import of the real v1 venue file (FR-017, FR-018, SC-001).
#![cfg(test)]

mod common;

use venue::{Kind, ProgramKind, import_v1, load, save};

#[test]
fn v1_file_imports_fixtures_groups_profiles_and_room() {
    let (venue, _) = import_v1(&common::v1_file()).unwrap();
    let parts = venue.parts();
    let addresses: Vec<(&str, u16, u16)> = parts
        .fixtures
        .iter()
        .map(|f| (f.name.as_str(), f.address.universe, f.address.channel))
        .collect();
    assert_eq!(
        addresses,
        [
            ("Moving Head 1", 1, 1),
            ("Beamz", 1, 29),
            ("Moving Head 2", 1, 15)
        ]
    );
    let head = &parts.fixtures[0];
    assert_eq!(
        (head.position.x, head.position.y, head.position.z),
        (0.981, 0.239, 0.334)
    );
    assert_eq!(head.orientation.pitch_deg, 180.0);
    assert_eq!(parts.groups.len(), 1);
    assert_eq!(parts.groups[0].fixtures.len(), 3);
    assert_eq!(parts.profiles.len(), 8);
    assert!(parts.profiles.iter().any(|p| p.kind == Kind::Laser));
    let room = parts.room.as_ref().unwrap();
    assert_eq!((room.name.as_str(), room.floor.len()), ("Papa kamer", 6));
    assert_eq!(parts.id.as_str(), "papa-kamer");
}

#[test]
fn v1_venue_has_one_error_on_an_unused_profile_and_drives_its_fixtures() {
    let (venue, _) = import_v1(&common::v1_file()).unwrap();
    let errors: Vec<String> = venue
        .problems()
        .iter()
        .filter(|p| p.is_error())
        .map(ToString::to_string)
        .collect();
    // The cheap par shares channel 1 between dimmer and strobe without value ranges; no fixture
    // uses it.
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(
        errors[0].contains("cheap-par-shared-dimmer-strobe-4ch"),
        "{errors:#?}"
    );
    assert!(
        venue
            .parts()
            .fixtures
            .iter()
            .all(|f| venue.has_output(&f.id))
    );
}

#[test]
fn report_lists_skipped_parts_and_guesses() {
    let (_, report) = import_v1(&common::v1_file()).unwrap();
    let skipped: Vec<&str> = report.skipped.iter().map(|n| n.path.as_str()).collect();
    for path in [
        "animations",
        "patterns",
        "audio",
        "room.objects",
        "room.animation_points",
    ] {
        assert!(skipped.contains(&path), "{path} in {skipped:?}");
    }
    let dark_guesses = report
        .guessed
        .iter()
        .filter(|n| n.path.ends_with(".dark"))
        .count();
    assert_eq!(dark_guesses, 8, "one dark guess per profile");
    let mut skipped_sorted = skipped.clone();
    skipped_sorted.sort_unstable();
    assert_eq!(
        skipped_sorted,
        [
            "animations",
            "audio",
            "fixture_profiles[1].channels.strobe",
            "fixture_profiles[2].role_ranges.strobe",
            "patterns",
            "room.animation_points",
            "room.objects",
        ],
        "the whole skipped list"
    );
    let mut guessed: Vec<&str> = report.guessed.iter().map(|n| n.path.as_str()).collect();
    guessed.sort_unstable();
    assert_eq!(
        guessed,
        [
            "fixture_profiles[0].calibration",
            "fixture_profiles[0].channels[11]",
            "fixture_profiles[0].channels[9]",
            "fixture_profiles[0].dark",
            "fixture_profiles[1].dark",
            "fixture_profiles[2].channels[20]",
            "fixture_profiles[2].channels[21]",
            "fixture_profiles[2].dark",
            "fixture_profiles[3].channels[1]",
            "fixture_profiles[3].dark",
            "fixture_profiles[4].calibration",
            "fixture_profiles[4].channels[16]",
            "fixture_profiles[4].dark",
            "fixture_profiles[5].dark",
            "fixture_profiles[6].calibration",
            "fixture_profiles[6].channels[11]",
            "fixture_profiles[6].channels[12]",
            "fixture_profiles[6].channels[13]",
            "fixture_profiles[6].channels[14]",
            "fixture_profiles[6].dark",
            "fixture_profiles[7].dark",
            "room.name",
        ],
        "the whole guessed list"
    );
    assert!(
        report
            .guessed
            .iter()
            .any(|n| n.text.contains("start program"))
    );
    assert!(
        report
            .guessed
            .iter()
            .any(|n| n.text.contains("start reset"))
    );
}

#[test]
fn v1_profiles_carry_shared_channels_parts_and_program_ranges() {
    let (venue, _) = import_v1(&common::v1_file()).unwrap();
    let profiles = &venue.parts().profiles;
    let find = |id: &str| profiles.iter().find(|p| p.id.as_str() == id).unwrap();
    let head = find("generic-rgbw-moving-head-14ch");
    let shared = head.channels.iter().find(|c| c.number == 6).unwrap();
    assert_eq!(
        shared.ranges.len(),
        2,
        "dimmer and strobe ranges on channel 6"
    );
    assert_eq!(head.dark[0].channel, 6);
    assert!(
        head.program_ranges
            .iter()
            .any(|r| r.channel == 14 && r.kind == ProgramKind::Reset)
    );
    let bar = find("eurolite-kls-120-fx-21ch");
    assert!(bar.parts.len() >= 2);
    let program = bar.program_ranges.iter().find(|r| r.channel == 21).unwrap();
    assert_eq!((program.min, program.kind), (10, ProgramKind::Program));
    assert!(
        bar.program_ranges
            .iter()
            .any(|r| r.channel == 20 && r.kind == ProgramKind::Movement)
    );
}

#[test]
fn safety_laser_profile_saves_and_loads_without_loss() {
    let (venue, _) = import_v1(&common::v1_file()).unwrap();
    let folder = common::scratch("laser").join("venue");
    save(&venue, &folder).unwrap();
    let back = load(&folder).unwrap();
    let laser = |v: &venue::Venue| {
        v.parts()
            .profiles
            .iter()
            .find(|p| p.kind == Kind::Laser)
            .cloned()
            .unwrap()
    };
    assert_eq!(laser(&back), laser(&venue));
}

#[test]
fn safety_v1_safety_zones_switch_all_off_with_an_error() {
    let text = std::fs::read_to_string(common::v1_file()).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["room"]["safety_zones"] = serde_json::json!([{"name": "door", "points": []}]);
    let file = common::scratch("v1-zones").join("v1.json");
    std::fs::write(&file, serde_json::to_vec(&value).unwrap()).unwrap();
    let (venue, report) = import_v1(&file).unwrap();
    assert!(
        report
            .skipped
            .iter()
            .any(|n| n.path == "room.safety_zones[0]")
    );
    assert!(
        venue
            .problems()
            .iter()
            .any(|p| p.is_error() && p.reason.contains("safety zones"))
    );
    assert!(
        venue
            .parts()
            .fixtures
            .iter()
            .all(|f| !venue.has_output(&f.id))
    );
    let folder = file.with_file_name("venue");
    save(&venue, &folder).unwrap();
    let loaded = load(&folder).unwrap();
    assert!(
        loaded
            .parts()
            .fixtures
            .iter()
            .all(|f| !loaded.has_output(&f.id))
    );
}

#[test]
fn safety_a_v1_channel_with_two_functions_switches_its_fixtures_off() {
    let json = r#"{"version":1,"room":{"name":"R","dimensions":{"width":4,"depth":4,"height":3},
        "floor_points":[{"x":-2,"y":-2},{"x":2,"y":-2},{"x":2,"y":2},{"x":-2,"y":2}],
        "fixtures":[{"id":"fx","name":"F","profile_id":"p","universe":1,"start_address":1,
          "position":{"x":0,"y":0,"z":1},"orientation":{"yaw_deg":0,"pitch_deg":0,"roll_deg":0},
          "pan_offset_deg":0,"tilt_offset_deg":0}]},
        "fixture_profiles":[{"id":"p","name":"P","fixture_type":"par","channel_count":2,
          "channels":{"dimmer":1,"strobe":1,"red":2}}]}"#;
    let dir = common::scratch("shared-channel");
    let file = dir.join("v1.json");
    std::fs::write(&file, json).unwrap();
    let (venue, report) = import_v1(&file).unwrap();
    assert!(
        report
            .skipped
            .iter()
            .any(|n| n.path.ends_with("channels.strobe"))
    );
    let id = &venue.parts().fixtures[0].id;
    assert!(!venue.has_output(id), "{:?}", venue.problems());
    let folder = dir.join("venue");
    venue::save(&venue, &folder).unwrap();
    assert!(
        !venue::load(&folder).unwrap().has_output(id),
        "stays off after a save and a load"
    );
}
