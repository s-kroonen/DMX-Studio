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
fn v1_venue_has_no_errors_and_drives_its_fixtures() {
    let (venue, _) = import_v1(&common::v1_file()).unwrap();
    let errors: Vec<_> = venue.problems().iter().filter(|p| p.is_error()).collect();
    assert!(errors.is_empty(), "{errors:#?}");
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
