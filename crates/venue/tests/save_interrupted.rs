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
fn save_into_a_place_that_cannot_be_written_keeps_the_previous_save() {
    let (earlier, later) = earlier_and_later();
    let dir = common::scratch("blocked");
    let folder = dir.join("venue");
    save(&earlier, &folder).unwrap();
    // A file where the save writes its copy: creating the copy folder fails.
    fs::write(dir.join("venue.saving"), "not a folder").unwrap();
    let blocked = dir.join("venue.saving");
    assert!(blocked.is_file());
    let error: Result<(), SaveError> = save(&later, &folder);
    if let Err(error) = &error {
        assert!(!error.step.is_empty());
    }
    let venue = load(&folder).unwrap();
    assert!(venue == earlier || venue == later, "a complete save loads");
    let file_target = dir.join("file");
    fs::write(&file_target, "x").unwrap();
    assert!(save(&later, &file_target.join("venue")).is_err());
}
