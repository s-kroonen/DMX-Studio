//! Files edited, removed, added or broken outside the studio (FR-013, FR-014, FR-019, FR-020,
//! FR-024).
#![cfg(test)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use venue::{Item, MAX_FILE_BYTES, Refused, Venue, load, save};

fn saved() -> PathBuf {
    let folder = common::scratch("edits").join("venue");
    save(&common::full_venue(), &folder).unwrap();
    folder
}

fn warnings_about(venue: &Venue, path: &str) -> usize {
    venue
        .problems()
        .iter()
        .filter(|p| !p.is_error() && p.item == Item::File(path.into()))
        .count()
}

fn errors_about(venue: &Venue, path: &str) -> usize {
    venue
        .problems()
        .iter()
        .filter(|p| p.is_error() && p.item == Item::File(path.into()))
        .count()
}

fn all_off(venue: &Venue) -> bool {
    venue
        .parts()
        .fixtures
        .iter()
        .all(|f| !venue.has_output(&f.id))
}

fn some_on(venue: &Venue) -> bool {
    venue
        .parts()
        .fixtures
        .iter()
        .any(|f| venue.has_output(&f.id))
}

fn edit_master(folder: &Path, change: impl Fn(&mut serde_json::Value)) {
    let path = folder.join("venue.json");
    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    change(&mut value);
    fs::write(path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
}

#[test]
fn clean_save_loads_without_problems_and_with_output() {
    let venue = load(&saved()).unwrap();
    assert_eq!(venue.problems(), common::full_venue().problems());
    assert!(some_on(&venue));
}

#[test]
fn changed_file_gives_a_checksum_warning_and_is_still_checked() {
    let folder = saved();
    let path = folder.join("room.json");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("Papa kamer", "Edited");
    fs::write(&path, text).unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(warnings_about(&venue, "room.json"), 1);
    assert_eq!(venue.parts().room.as_ref().unwrap().name, "Edited");
}

#[test]
fn safety_file_not_in_the_master_file_is_not_read() {
    let folder = saved();
    let errors = |venue: &venue::Venue| -> Vec<venue::Problem> {
        venue
            .problems()
            .iter()
            .filter(|p| p.is_error())
            .cloned()
            .collect()
    };
    let before = errors(&load(&folder).unwrap());
    fs::write(folder.join("notes.json"), "{ not json").unwrap();
    fs::write(folder.join("profiles/extra.json"), "{}").unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(warnings_about(&venue, "notes.json"), 1);
    assert_eq!(warnings_about(&venue, "profiles/extra.json"), 1);
    assert_eq!(errors(&venue), before, "unlisted files add no error");
}

#[test]
fn safety_path_outside_folder_refuses_venue() {
    for path in [
        "../outside.json",
        "/etc/passwd.json",
        "C:/x.json",
        "profiles/../../x.json",
    ] {
        let folder = saved();
        edit_master(&folder, |m| m["files"][0]["path"] = path.into());
        assert!(
            matches!(load(&folder), Err(Refused::PathOutsideFolder { .. })),
            "{path}"
        );
    }
}

#[test]
fn newer_format_version_is_refused_naming_both_versions() {
    let folder = saved();
    edit_master(&folder, |m| m["format_version"] = 7.into());
    let error = load(&folder).unwrap_err();
    assert_eq!(error, Refused::NewerVersion { found: 7, known: 1 });
    let text = error.to_string();
    assert!(text.contains('7') && text.contains('1'));
}

#[test]
fn missing_or_broken_master_file_refuses_venue() {
    let folder = saved();
    fs::write(folder.join("venue.json"), "{").unwrap();
    assert!(matches!(load(&folder), Err(Refused::MasterFile { .. })));
    fs::remove_file(folder.join("venue.json")).unwrap();
    assert!(matches!(load(&folder), Err(Refused::NoMasterFile { .. })));
}

#[test]
fn oversized_file_is_an_error_before_parsing() {
    let folder = saved();
    let big = vec![b' '; usize::try_from(MAX_FILE_BYTES).unwrap() + 1];
    fs::write(folder.join("groups.json"), &big).unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(errors_about(&venue, "groups.json"), 1);
    fs::write(folder.join("venue.json"), &big).unwrap();
    assert!(matches!(load(&folder), Err(Refused::TooLarge { .. })));
}

#[test]
fn empty_files_are_errors_never_a_panic() {
    for path in [
        "room.json",
        "fixtures.json",
        "groups.json",
        "zones.json",
        "profiles/generic-rgbw-moving-head-14ch.json",
    ] {
        let folder = saved();
        fs::write(folder.join(path), "").unwrap();
        let venue = load(&folder).unwrap();
        assert_eq!(errors_about(&venue, path), 1, "{path}");
    }
    let folder = saved();
    fs::write(folder.join("venue.json"), "").unwrap();
    assert!(matches!(load(&folder), Err(Refused::MasterFile { .. })));
}

#[test]
fn safety_folder_in_place_of_the_zones_file_switches_all_off() {
    let folder = saved();
    fs::remove_file(folder.join("zones.json")).unwrap();
    fs::create_dir(folder.join("zones.json")).unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(errors_about(&venue, "zones.json"), 1);
    assert!(all_off(&venue));
}

#[test]
fn unknown_field_is_an_error_for_that_file() {
    let folder = saved();
    let path = folder.join("room.json");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replacen('{', "{\"extra\": 1,", 1);
    fs::write(&path, text).unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(errors_about(&venue, "room.json"), 1);
}

/// One run per file kind: the file missing, then the file broken.
fn each_way(path: &str, check: impl Fn(&Venue)) {
    let folder = saved();
    fs::remove_file(folder.join(path)).unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(errors_about(&venue, path), 1, "{path} missing");
    check(&venue);
    let folder = saved();
    fs::write(folder.join(path), "[{ broken").unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(errors_about(&venue, path), 1, "{path} broken");
    check(&venue);
}

#[test]
fn safety_missing_zones_file_switches_all_off() {
    let folder = saved();
    fs::remove_file(folder.join("zones.json")).unwrap();
    let venue = load(&folder).unwrap();
    assert!(venue.parts().zones.is_none() && all_off(&venue));
}

#[test]
fn safety_broken_zones_file_switches_all_off() {
    each_way("zones.json", |venue| assert!(all_off(venue)));
}

#[test]
fn safety_missing_room_file_switches_all_off() {
    let folder = saved();
    fs::remove_file(folder.join("room.json")).unwrap();
    let venue = load(&folder).unwrap();
    assert!(venue.parts().room.is_none() && all_off(&venue));
}

#[test]
fn safety_broken_room_file_switches_all_off() {
    each_way("room.json", |venue| assert!(all_off(venue)));
}

#[test]
fn safety_zones_file_left_out_of_master_switches_all_off() {
    let folder = saved();
    edit_master(&folder, |m| {
        let files = m["files"].as_array_mut().unwrap();
        files.retain(|f| f["kind"] != "zones");
    });
    let venue = load(&folder).unwrap();
    assert!(all_off(&venue));
}

#[test]
fn broken_fixtures_file_loads_no_fixtures() {
    each_way("fixtures.json", |venue| {
        assert!(venue.parts().fixtures.is_empty())
    });
}

#[test]
fn broken_groups_file_loads_no_groups_and_fixtures_keep_output() {
    each_way("groups.json", |venue| {
        assert!(venue.parts().groups.is_empty());
        assert!(some_on(venue));
    });
}

#[test]
fn safety_broken_profile_file_switches_its_fixtures_off() {
    let profile = "profiles/generic-rgbw-moving-head-14ch.json";
    each_way(profile, |venue| {
        let heads: Vec<_> = venue
            .parts()
            .fixtures
            .iter()
            .filter(|f| f.profile.as_str() == "generic-rgbw-moving-head-14ch")
            .collect();
        assert_eq!(heads.len(), 2);
        assert!(heads.iter().all(|f| !venue.has_output(&f.id)));
        assert!(
            venue.has_output(&common::id("fx-7bfa7442")),
            "the Beamz keeps its output"
        );
    });
}
