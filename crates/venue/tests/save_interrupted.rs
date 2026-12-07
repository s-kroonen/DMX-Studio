//! A save that stops at any step leaves a complete venue to load (FR-015, SC-004).
#![cfg(test)]

mod common;

use std::fs;

use venue::{Item, SaveError, Stop, Venue, load, save, save_until};

fn earlier_and_later() -> (Venue, Venue) {
    let earlier = common::full_venue();
    let mut parts = common::full_parts();
    if let Some(room) = &mut parts.room {
        room.name = "Later".into();
    }
    (earlier, Venue::build(parts))
}

fn recovered(venue: &Venue) -> bool {
    venue
        .problems()
        .iter()
        .any(|p| p.item == Item::Venue && !p.is_error())
}

#[test]
fn stop_after_writing_the_copy_loads_the_earlier_save() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("stop1").join("venue");
    save(&earlier, &folder).unwrap();
    save_until(&later, &folder, Stop::AfterWritingCopy).unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(venue, earlier);
    assert!(recovered(&venue));
}

#[test]
fn stop_after_moving_the_previous_folder_loads_the_earlier_save() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("stop2").join("venue");
    save(&earlier, &folder).unwrap();
    save_until(&later, &folder, Stop::AfterMovingPrevious).unwrap();
    assert!(!folder.exists());
    let venue = load(&folder).unwrap();
    assert_eq!(venue, earlier);
    assert!(recovered(&venue));
}

#[test]
fn stop_before_cleanup_loads_the_later_save() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("stop3").join("venue");
    save(&earlier, &folder).unwrap();
    save_until(&later, &folder, Stop::BeforeCleanup).unwrap();
    let venue = load(&folder).unwrap();
    assert_eq!(venue, later);
    assert!(recovered(&venue));
    assert!(!folder.with_file_name("venue.previous").exists());
}

#[test]
fn first_save_that_stops_early_loads_nothing_and_says_so() {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch("stop4").join("venue");
    save_until(&earlier, &folder, Stop::AfterWritingCopy).unwrap();
    assert!(load(&folder).is_err());
}

#[test]
fn save_that_cannot_write_its_copy_fails_and_keeps_the_previous_save() {
    let (earlier, later) = earlier_and_later();
    let dir = common::scratch("blocked");
    let folder = dir.join("venue");
    save(&earlier, &folder).unwrap();
    // Something that is not a venue copy where the save writes its copy.
    let blocked = dir.join("venue.saving");
    fs::write(&blocked, "not a folder").unwrap();
    let error: SaveError = save(&later, &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert!(blocked.is_file(), "the file in the way is left alone");
    let venue = load(&folder).unwrap();
    assert_eq!(venue, earlier);
}

#[test]
fn save_below_a_file_fails() {
    let (_, later) = earlier_and_later();
    let file = common::scratch("below-file").join("file");
    fs::write(&file, "x").unwrap();
    assert!(save(&later, &file.join("venue")).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"x");
}

#[test]
fn safety_save_refuses_a_folder_that_is_not_a_venue() {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch("not-venue").join("photos");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("holiday.jpg"), "picture").unwrap();
    let error = save(&earlier, &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert_eq!(fs::read(folder.join("holiday.jpg")).unwrap(), b"picture");
    assert!(!folder.with_file_name("photos.saving").exists());
    assert!(!folder.with_file_name("photos.previous").exists());
}

#[test]
fn save_into_an_empty_folder_works() {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch("empty").join("venue");
    fs::create_dir_all(&folder).unwrap();
    save(&earlier, &folder).unwrap();
    assert_eq!(load(&folder).unwrap(), earlier);
}

#[test]
fn safety_save_refuses_a_previous_folder_that_is_not_a_venue_copy() {
    let (earlier, later) = earlier_and_later();
    let dir = common::scratch("foreign-previous");
    let folder = dir.join("venue");
    save(&earlier, &folder).unwrap();
    let foreign = dir.join("venue.previous");
    fs::create_dir_all(&foreign).unwrap();
    fs::write(foreign.join("notes.txt"), "keep").unwrap();
    let error = save(&later, &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert_eq!(fs::read(foreign.join("notes.txt")).unwrap(), b"keep");
    assert!(!dir.join("venue.saving").exists());
}

#[test]
fn safety_load_leaves_leftovers_that_are_not_venue_copies_alone() {
    let (earlier, _) = earlier_and_later();
    let dir = common::scratch("foreign-leftovers");
    let folder = dir.join("venue");
    save(&earlier, &folder).unwrap();
    for name in ["venue.saving", "venue.previous"] {
        fs::create_dir_all(dir.join(name)).unwrap();
        fs::write(dir.join(name).join("notes.txt"), "keep").unwrap();
    }
    let venue = load(&folder).unwrap();
    assert_eq!(venue, earlier);
    for name in ["venue.saving", "venue.previous"] {
        assert_eq!(fs::read(dir.join(name).join("notes.txt")).unwrap(), b"keep");
    }
    let left_alone = venue
        .problems()
        .iter()
        .filter(|p| p.reason.contains("left alone"))
        .count();
    assert_eq!(left_alone, 2, "{:?}", venue.problems());
}

#[test]
fn safety_load_does_not_restore_a_previous_folder_that_is_not_a_venue() {
    let dir = common::scratch("foreign-restore");
    let folder = dir.join("venue");
    let foreign = dir.join("venue.previous");
    fs::create_dir_all(&foreign).unwrap();
    fs::write(foreign.join("notes.txt"), "keep").unwrap();
    assert!(load(&folder).is_err());
    assert!(!folder.exists());
    assert_eq!(fs::read(foreign.join("notes.txt")).unwrap(), b"keep");
}

#[test]
fn safety_save_keeps_a_file_that_venue_json_does_not_list() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("unlisted").join("venue");
    save(&earlier, &folder).unwrap();
    let added = folder.join("profiles/hand-made.json");
    fs::write(&added, "{}").unwrap();
    let error = save(&later, &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert!(error.message.contains("profiles/hand-made.json"), "{error}");
    assert_eq!(fs::read(&added).unwrap(), b"{}");
    assert_eq!(load(&folder).unwrap(), earlier);
}

#[test]
fn safety_previous_without_venue_json_is_not_a_copy() {
    let (earlier, later) = earlier_and_later();
    let dir = common::scratch("previous-no-master");
    let folder = dir.join("venue");
    save(&earlier, &folder).unwrap();
    let previous = dir.join("venue.previous");
    fs::create_dir_all(&previous).unwrap();
    fs::write(previous.join("room.json"), "{}").unwrap();
    let venue = load(&folder).unwrap();
    assert!(previous.join("room.json").exists(), "load leaves it alone");
    assert!(
        venue
            .problems()
            .iter()
            .any(|p| p.reason.contains("left alone"))
    );
    let error = save(&later, &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert!(previous.join("room.json").exists(), "save leaves it alone");
}

#[test]
fn a_value_that_is_not_finite_refuses_the_save_and_keeps_the_previous_one() {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch("nan").join("venue");
    save(&earlier, &folder).unwrap();
    let mut parts = common::full_parts();
    parts.fixtures[0].position.x = f64::NAN;
    let error = save(&Venue::build(parts), &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert!(error.message.contains("fixtures.json"), "{error}");
    assert_eq!(load(&folder).unwrap(), earlier);
}

#[test]
fn two_profiles_with_one_identifier_refuse_the_save() {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch("twin-profile").join("venue");
    save(&earlier, &folder).unwrap();
    let mut parts = common::full_parts();
    let mut twin = parts.profiles[0].clone();
    twin.name = "other".into();
    parts.profiles.push(twin);
    let error = save(&Venue::build(parts), &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert!(error.message.contains("twice"), "{error}");
    assert_eq!(load(&folder).unwrap(), earlier);
}

#[test]
fn first_save_into_an_empty_folder_that_stops_leaves_no_blocking_copy() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("empty-stop").join("venue");
    fs::create_dir_all(&folder).unwrap();
    save_until(&earlier, &folder, Stop::AfterMovingPrevious).unwrap();
    assert!(load(&folder).is_err(), "no complete save exists yet");
    save(&later, &folder).unwrap();
    assert_eq!(load(&folder).unwrap(), later);
}

#[test]
fn a_file_above_the_read_limit_refuses_the_save() {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch("too-large").join("venue");
    save(&earlier, &folder).unwrap();
    let mut parts = common::full_parts();
    parts.fixtures[0].name = "x".repeat(usize::try_from(venue::MAX_FILE_BYTES).unwrap());
    let error = save(&Venue::build(parts), &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert!(error.message.contains("fixtures.json"), "{error}");
    assert_eq!(load(&folder).unwrap(), earlier);
}

/// Sibling folders of `folder` whose name starts with `<name>.backup-`.
fn backups(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let prefix = format!("{}.backup-", folder.file_name().unwrap().to_str().unwrap());
    let mut found: Vec<_> = fs::read_dir(folder.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.file_name().to_str().unwrap().starts_with(&prefix))
        .map(|e| e.path())
        .collect();
    found.sort();
    found
}

#[test]
fn safety_save_after_a_broken_file_keeps_the_earlier_save_as_a_backup() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("broken-then-save").join("venue");
    save(&earlier, &folder).unwrap();
    let original = fs::read(folder.join("fixtures.json")).unwrap();
    fs::write(folder.join("fixtures.json"), b"[ broken").unwrap();
    let loaded = load(&folder).unwrap();
    assert!(loaded.parts().fixtures.is_empty());
    save(&loaded, &folder).unwrap();
    let kept = backups(&folder);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        fs::read(kept[0].join("fixtures.json")).unwrap(),
        b"[ broken"
    );
    // A save of a venue without unreadable files keeps no backup and leaves the old one alone.
    save(&later, &folder).unwrap();
    assert_eq!(backups(&folder), kept);
    assert_eq!(load(&folder).unwrap(), later);
    // The content before the hand edit is still there to recover by hand.
    fs::write(kept[0].join("fixtures.json"), &original).unwrap();
    assert_eq!(
        load(&kept[0]).unwrap().parts().fixtures,
        earlier.parts().fixtures
    );
}

#[test]
fn safety_save_after_a_hand_edited_zone_rule_keeps_a_backup() {
    for (edit, expected) in [(r#""rule": "dar""#, "unknown rule 'dar'"), ("", "no rule")] {
        let folder = common::scratch("zone-rule-edit").join("venue");
        save(&common::full_venue(), &folder).unwrap();
        let path = folder.join("zones.json");
        let text = fs::read_to_string(&path).unwrap();
        let rule = r#""rule": "dark""#;
        assert!(text.contains(rule), "{text}");
        let edited = if edit.is_empty() {
            // Remove the rule field with the comma before it.
            let at = text.find(rule).unwrap();
            let comma = text[..at].rfind(',').unwrap();
            format!("{}{}", &text[..comma], &text[at + rule.len()..])
        } else {
            text.replace(rule, edit)
        };
        fs::write(&path, &edited).unwrap();
        let loaded = load(&folder).unwrap();
        assert!(
            loaded
                .problems()
                .iter()
                .any(|p| p.reason.contains(expected)),
            "{:?}",
            loaded.problems()
        );
        let zone = |venue: &Venue| {
            venue
                .parts()
                .zones
                .as_ref()
                .unwrap()
                .iter()
                .find(|z| z.id.as_str() == "dark")
                .unwrap()
                .rule()
        };
        assert_eq!(zone(&loaded), venue::Rule::Both);
        save(&loaded, &folder).unwrap();
        // The save writes the safe fallback; the hand edit stays in the backup.
        let kept = backups(&folder);
        assert_eq!(kept.len(), 1, "{expected}: {kept:?}");
        assert_eq!(
            fs::read_to_string(kept[0].join("zones.json")).unwrap(),
            edited
        );
        let again = load(&folder).unwrap();
        assert_eq!(zone(&again), venue::Rule::Both);
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .contains(r#""rule": "both""#)
        );
    }
}

#[test]
fn a_clean_save_keeps_no_backup() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("no-backup").join("venue");
    save(&earlier, &folder).unwrap();
    save(&later, &folder).unwrap();
    assert!(backups(&folder).is_empty());
}

#[test]
fn more_profiles_than_the_master_file_allows_refuse_the_save() {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch("many-profiles").join("venue");
    save(&earlier, &folder).unwrap();
    let mut parts = common::full_parts();
    let template = parts.profiles[0].clone();
    parts.profiles = (0..venue::MAX_FILES)
        .map(|i| {
            let mut p = template.clone();
            p.id = venue::Id::new(&format!("p{i}")).unwrap();
            p
        })
        .collect();
    let error = save(&Venue::build(parts), &folder).unwrap_err();
    assert_eq!(error.step, "check", "{error}");
    assert!(error.message.contains("4096"), "{error}");
    assert_eq!(load(&folder).unwrap(), earlier);
}

#[test]
fn a_write_error_part_way_keeps_the_previous_save() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("write-error").join("venue");
    save(&earlier, &folder).unwrap();
    let error = save_until(&later, &folder, Stop::FailWriting).unwrap_err();
    assert_eq!(error.step, "write", "{error}");
    assert!(
        !folder.with_file_name("venue.saving").exists(),
        "the partial copy is removed"
    );
    assert_eq!(load(&folder).unwrap(), earlier);
}

#[test]
fn a_swap_error_keeps_the_previous_save() {
    let (earlier, later) = earlier_and_later();
    let folder = common::scratch("swap-error").join("venue");
    save(&earlier, &folder).unwrap();
    let error = save_until(&later, &folder, Stop::FailSwapping).unwrap_err();
    assert_eq!(error.step, "swap", "{error}");
    let venue = load(&folder).unwrap();
    assert_eq!(venue, earlier);
    assert!(recovered(&venue));
    save(&later, &folder).unwrap();
    assert_eq!(load(&folder).unwrap(), later);
}

#[test]
fn a_previous_copy_removed_part_way_does_not_block_the_next_save() {
    let (earlier, later) = earlier_and_later();
    let dir = common::scratch("partial-previous");
    let folder = dir.join("venue");
    save(&earlier, &folder).unwrap();
    // What an interrupted removal leaves: venue.json goes last, so it is still there.
    let previous = dir.join("venue.previous");
    fs::create_dir_all(&previous).unwrap();
    fs::copy(folder.join("venue.json"), previous.join("venue.json")).unwrap();
    save(&later, &folder).unwrap();
    assert!(!previous.exists());
    assert_eq!(load(&folder).unwrap(), later);
}

#[cfg(windows)]
#[test]
fn a_leftover_that_cannot_be_removed_does_not_stop_the_load() {
    let (earlier, _) = earlier_and_later();
    let dir = common::scratch("locked-leftover");
    let folder = dir.join("venue");
    save(&earlier, &folder).unwrap();
    let saving = dir.join("venue.saving");
    fs::create_dir_all(&saving).unwrap();
    // A handle that shares nothing, not even delete, blocks the removal on Windows.
    let held = {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .share_mode(0)
            .open(saving.join("room.json"))
            .unwrap()
    };
    let venue = load(&folder).unwrap();
    drop(held);
    assert_eq!(venue, earlier);
    assert!(
        venue
            .problems()
            .iter()
            .any(|p| p.reason.contains("cannot be removed")),
        "{:?}",
        venue.problems()
    );
}

/// A saved venue whose `fixtures.json` is broken by hand.
fn broken_on_disk(name: &str) -> (std::path::PathBuf, Venue) {
    let (earlier, _) = earlier_and_later();
    let folder = common::scratch(name).join("venue");
    save(&earlier, &folder).unwrap();
    fs::write(folder.join("fixtures.json"), b"[ broken").unwrap();
    let loaded = load(&folder).unwrap();
    (folder, loaded)
}

#[test]
fn safety_an_edited_venue_still_keeps_the_unread_file_as_a_backup() {
    let (folder, loaded) = broken_on_disk("rebuilt");
    let mut parts = loaded.parts().clone();
    parts.name = "edited".into();
    save(&Venue::build(parts), &folder).unwrap();
    let kept = backups(&folder);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        fs::read(kept[0].join("fixtures.json")).unwrap(),
        b"[ broken"
    );
}

#[test]
fn safety_a_retried_save_keeps_the_unread_file_as_a_backup() {
    let (folder, loaded) = broken_on_disk("retried");
    // A clean-up that did not happen (a failed backup rename leaves the same state).
    save_until(&loaded, &folder, Stop::BeforeCleanup).unwrap();
    save(&loaded, &folder).unwrap();
    let kept = backups(&folder);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        fs::read(kept[0].join("fixtures.json")).unwrap(),
        b"[ broken"
    );
}

#[test]
fn safety_load_keeps_an_unread_earlier_copy_as_a_backup() {
    let (folder, loaded) = broken_on_disk("load-keeps");
    save_until(&loaded, &folder, Stop::BeforeCleanup).unwrap();
    let venue = load(&folder).unwrap();
    assert!(!folder.with_file_name("venue.previous").exists());
    let kept = backups(&folder);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        fs::read(kept[0].join("fixtures.json")).unwrap(),
        b"[ broken"
    );
    assert!(
        venue
            .problems()
            .iter()
            .any(|p| p.reason.contains("kept as"))
    );
}
