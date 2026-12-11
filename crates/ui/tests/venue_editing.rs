//! Venue tests: open, new, edit, save, problems and the save question (FR-004, FR-008 to
//! FR-012).

#![cfg(test)]

mod common;

use std::fs;
use std::path::Path;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ui::{Panel, Stored, StudioUi};
use venue::Id;

type Studio = Harness<'static, StudioUi>;

const SIZE: [f32; 2] = [1600.0, 1000.0];

fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

fn menu(harness: &mut Studio, menu: &str, item: &str) {
    harness.get_by_label(menu).click();
    harness.run();
    harness.get_by_label(item).click();
    common::settle(harness);
}

/// Opens `folder` through the File menu and the fake folder dialog.
fn open(harness: &mut Studio, dialogs: &common::FakeDialogs, folder: &Path) {
    dialogs.answer(Some(folder));
    menu(harness, "File", "Open venue");
}

fn set(harness: &mut Studio, field: &str, text: &str) {
    harness.get_by_label(field).set_text_value_accesskit(text);
    common::settle(harness);
}

fn select(harness: &mut Studio, fixture: &str) {
    harness.get_by_label(fixture).click();
    common::settle(harness);
}

fn title_has(harness: &Studio, text: &str) -> bool {
    harness.query_by_label_contains(text).is_some()
}

fn changed(harness: &Studio) -> bool {
    title_has(harness, "(changed)")
}

fn problems_open(harness: &mut Studio) -> bool {
    harness
        .state_mut()
        .dock_mut()
        .find_tab(&Panel::Problems)
        .is_some()
}

/// Edits `fixtures.json` of a venue folder; the file then differs from what `venue.json`
/// recorded, as after a change by hand.
fn edit_fixtures(folder: &Path, change: impl FnOnce(&mut Vec<serde_json::Value>)) {
    let path = folder.join("fixtures.json");
    let mut fixtures: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    change(&mut fixtures);
    fs::write(&path, serde_json::to_vec_pretty(&fixtures).unwrap()).unwrap();
}

fn fixture_named<'a>(
    fixtures: &'a mut [serde_json::Value],
    name: &str,
) -> &'a mut serde_json::Value {
    fixtures.iter_mut().find(|f| f["name"] == name).unwrap()
}

#[test]
fn first_start_with_a_venue_with_problems_opens_the_problems_list() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);
    // The test venue has a faulty profile: the problems list opened; close it.
    assert!(problems_open(&mut harness));
    let dock = harness.state_mut().dock_mut();
    let tab = dock.find_tab(&Panel::Problems).unwrap();
    dock.remove_tab(tab);
    common::settle(&mut harness);
    assert!(!problems_open(&mut harness));
    let layout = harness.state().layout_bytes();

    fs::write(folder.join("groups.json"), b"not json").unwrap();
    let (mut restarted, _dialogs) = common::harness(
        Stored {
            layout: Some(&layout),
            settings: None,
        },
        SIZE,
    );
    common::settle(&mut restarted);
    assert!(title_has(&restarted, "Papa kamer"));
    assert!(problems_open(&mut restarted));
    assert!(
        restarted
            .query_all_by_label_contains("groups.json")
            .next()
            .is_some()
    );
}

#[test]
fn opening_a_venue_with_problems_opens_the_problems_list() {
    let (_temp, folder) = common::test_venue();
    fs::write(folder.join("groups.json"), b"not json").unwrap();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    assert!(!problems_open(&mut harness));

    open(&mut harness, &dialogs, &folder);
    assert!(problems_open(&mut harness));
    assert!(
        harness
            .query_all_by_label_contains("groups.json")
            .next()
            .is_some()
    );
}

#[test]
fn open_create_save_and_save_as() {
    let (temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);

    // New, then save: a venue that was never saved asks for a folder.
    menu(&mut harness, "File", "New venue");
    set(&mut harness, "Venue name", "Grote Zaal");
    harness.get_by_label("Create venue").click();
    common::settle(&mut harness);
    assert!(title_has(&harness, "Grote Zaal"));
    assert!(changed(&harness));
    let new_place = temp.path().join("new");
    fs::create_dir(&new_place).unwrap();
    dialogs.answer(Some(&new_place));
    menu(&mut harness, "File", "Save");
    assert!(!changed(&harness));
    let saved = venue::load(&new_place.join("grote-zaal")).unwrap();
    assert_eq!(saved.parts().name, "Grote Zaal");

    // Open another venue.
    open(&mut harness, &dialogs, &folder);
    assert!(title_has(&harness, "Papa kamer"));
    assert!(harness.query_by_label("Beamz").is_some());

    // Save as: into a subfolder named after the venue.
    let other_place = temp.path().join("other");
    fs::create_dir(&other_place).unwrap();
    dialogs.answer(Some(&other_place));
    menu(&mut harness, "File", "Save as");
    let copy = other_place.join("papa-kamer");
    assert_eq!(
        venue::load(&copy).unwrap(),
        venue::load(&folder).unwrap(),
        "the copy holds the same venue"
    );

    // A cancelled dialog changes nothing.
    dialogs.answer(None);
    menu(&mut harness, "File", "Open venue");
    assert!(title_has(&harness, "Papa kamer"));

    // The next start opens the last venue: the copy.
    select(&mut harness, "Beamz");
    set(&mut harness, "Name", "Beamz copy");
    menu(&mut harness, "File", "Save");
    let layout = harness.state().layout_bytes();
    let (mut restarted, _dialogs) = common::harness(
        Stored {
            layout: Some(&layout),
            settings: None,
        },
        SIZE,
    );
    common::settle(&mut restarted);
    assert!(title_has(&restarted, "Papa kamer"));
    assert!(restarted.query_by_label("Beamz copy").is_some());
    assert!(!changed(&restarted));
}

#[test]
fn missing_last_venue_starts_without_a_venue_and_names_the_folder() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);
    let layout = harness.state().layout_bytes();
    fs::remove_dir_all(&folder).unwrap();

    let (mut restarted, _dialogs) = common::harness(
        Stored {
            layout: Some(&layout),
            settings: None,
        },
        SIZE,
    );
    common::settle(&mut restarted);
    assert!(!title_has(&restarted, "Papa kamer"));
    assert!(
        restarted
            .query_by_label_contains(&folder.display().to_string())
            .is_some()
    );
}

#[test]
fn patch_list_shows_every_fixture_and_marks_no_output() {
    let (_temp, folder) = common::test_venue();
    // Beamz on channel 1 overlaps Moving Head 1 (14 channels from 1): both have no output.
    edit_fixtures(&folder, |fixtures| {
        fixture_named(fixtures, "Beamz")["address"]["channel"] = 1.into();
    });
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);

    for name in ["Moving Head 1", "Moving Head 2", "Beamz"] {
        assert!(harness.query_by_label(name).is_some(), "{name} is missing");
    }
    assert_eq!(harness.query_all_by_label("1/1").count(), 2);
    assert_eq!(harness.query_all_by_label("1/15").count(), 1);
    assert_eq!(harness.query_all_by_label("All lights").count(), 3);
    assert_eq!(harness.query_all_by_label("No output").count(), 2);
    let loaded = venue::load(&folder).unwrap();
    let beamz = loaded
        .parts()
        .profiles
        .iter()
        .find(|p| p.id == id("beamz-mhl108-mkii-11ch"))
        .unwrap();
    assert!(harness.query_by_label(&beamz.name).is_some());
}

#[test]
fn edit_each_field_then_save_and_reload() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);
    let par = venue::load(&folder)
        .unwrap()
        .parts()
        .profiles
        .iter()
        .find(|p| p.id == id("generic-par-rgb-4ch"))
        .unwrap()
        .name
        .clone();

    select(&mut harness, "Moving Head 1");
    set(&mut harness, "Name", "Front left");
    assert!(changed(&harness));
    assert!(
        harness.query_by_label("Front left").is_some(),
        "the patch list shows the change"
    );
    edit_the_rest(&mut harness, &par);

    // Remove Beamz, add a new fixture.
    select(&mut harness, "Beamz");
    harness.get_by_label("Remove fixture").click();
    common::settle(&mut harness);
    assert!(harness.query_by_label("Beamz").is_none());
    harness.get_by_label("Add fixture").click();
    common::settle(&mut harness);

    menu(&mut harness, "File", "Save");
    assert!(!changed(&harness));
    assert_saved_edits(&folder);
}

#[test]
fn add_a_fixture_to_a_group_then_save_and_reload() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);
    let added = id("fixture-1");
    let before = venue::load(&folder).unwrap();
    assert!(
        !before.parts().groups[0].fixtures.contains(&added),
        "the test venue has no fixture-1 in its group"
    );

    harness.get_by_label("Add fixture").click();
    common::settle(&mut harness);
    harness.get_by_label("Member of All lights").click();
    common::settle(&mut harness);
    assert!(changed(&harness));
    menu(&mut harness, "File", "Save");

    let loaded = venue::load(&folder).unwrap();
    let parts = loaded.parts();
    assert!(parts.fixtures.iter().any(|f| f.id == added));
    assert!(
        parts.groups[0].fixtures.contains(&added),
        "the added fixture is a member of All lights after a reload"
    );
}

/// Sets the profile, every number field, both inverts, and takes the fixture out of its group.
fn edit_the_rest(harness: &mut Studio, par: &str) {
    harness.get_by_label("Fixture profile").click();
    harness.run();
    harness.get_by_label(par).click();
    common::settle(harness);
    for (field, value) in [
        ("Universe", "2"),
        ("Channel", "100"),
        ("Position x (m)", "1.5"),
        ("Position y (m)", "-0.5"),
        ("Position z (m)", "0.25"),
        ("Yaw (°)", "90"),
        ("Pitch (°)", "45"),
        ("Roll (°)", "10"),
        ("Pan offset (°)", "-5"),
        ("Tilt offset (°)", "7.5"),
    ] {
        set(harness, field, value);
    }
    harness.get_by_label("Invert pan").click();
    harness.get_by_label("Invert tilt").click();
    common::settle(harness);
    // Out of the group.
    harness.get_by_label("Member of All lights").click();
    common::settle(harness);
}

/// The saved venue has every edit of `edit_each_field_then_save_and_reload`.
fn assert_saved_edits(folder: &std::path::Path) {
    let loaded = venue::load(folder).unwrap();
    let parts = loaded.parts();
    let front = parts
        .fixtures
        .iter()
        .find(|f| f.name == "Front left")
        .unwrap();
    assert_eq!(front.profile, id("generic-par-rgb-4ch"));
    assert_eq!((front.address.universe, front.address.channel), (2, 100));
    assert_eq!(
        (front.position.x, front.position.y, front.position.z),
        (1.5, -0.5, 0.25)
    );
    assert_eq!(
        (
            front.orientation.yaw_deg,
            front.orientation.pitch_deg,
            front.orientation.roll_deg
        ),
        (90.0, 45.0, 10.0)
    );
    assert!(front.invert_pan && front.invert_tilt);
    assert_eq!((front.pan_offset_deg, front.tilt_offset_deg), (-5.0, 7.5));
    assert!(parts.fixtures.iter().all(|f| f.name != "Beamz"));
    let added = parts
        .fixtures
        .iter()
        .find(|f| f.id == id("fixture-1"))
        .expect("the added fixture");
    assert!(
        loaded.has_output(&added.id),
        "the added fixture overlaps nothing"
    );
    let all = &parts.groups[0];
    assert!(!all.fixtures.contains(&front.id));
    assert!(all.fixtures.iter().all(|m| m.as_str() != "fx-7bfa7442"));
}

#[test]
fn letters_in_an_address_show_a_field_error() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);
    select(&mut harness, "Moving Head 2");

    set(&mut harness, "Channel", "1a");
    assert!(harness.query_by_label_contains("whole number").is_some());
    assert!(
        !changed(&harness),
        "the venue keeps the last value that parsed"
    );
    assert!(harness.query_by_label("1/15").is_some());

    set(&mut harness, "Channel", "16");
    assert!(harness.query_by_label_contains("whole number").is_none());
    assert!(harness.query_by_label("1/16").is_some());
    assert!(changed(&harness));
}

#[test]
fn a_change_with_a_problem_shows_it_next_to_the_fixture_and_in_the_list() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);
    select(&mut harness, "Moving Head 2");

    set(&mut harness, "Channel", "1");
    assert_eq!(harness.query_all_by_label("No output").count(), 2);
    harness.state_mut().open_panel(Panel::Problems);
    common::settle(&mut harness);
    // Once in the fixture properties, once in the problems list.
    assert_eq!(
        harness
            .query_all_by_label_contains("shares channels")
            .count(),
        2
    );
}

#[test]
fn problems_list_and_selecting_a_problem_selects_its_fixture() {
    let (_temp, folder) = common::test_venue();
    edit_fixtures(&folder, |fixtures| {
        fixture_named(fixtures, "Beamz")["address"]["channel"] = 600.into();
    });
    fs::write(folder.join("groups.json"), b"not json").unwrap();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);

    assert!(problems_open(&mut harness));
    assert!(
        harness
            .query_all_by_label_contains("groups.json")
            .next()
            .is_some()
    );
    // The reasons wrap under their rows: scroll to the problem as the operator does.
    harness
        .query_all_by_label_contains("fixture fx-7bfa7442")
        .next()
        .expect("a problem of Beamz")
        .scroll_to_me();
    common::settle(&mut harness);
    harness
        .query_all_by_label_contains("fixture fx-7bfa7442")
        .next()
        .expect("a problem of Beamz")
        .click();
    common::settle(&mut harness);
    assert_eq!(
        harness.get_by_label("Name").value().as_deref(),
        Some("Beamz")
    );
}

#[test]
fn close_open_another_and_new_ask_save_discard_or_cancel() {
    let (temp, folder) = common::test_venue();
    let other = temp.path().join("other");
    fs::create_dir(&other).unwrap();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    open(&mut harness, &dialogs, &folder);
    assert!(harness.state_mut().may_close(), "nothing changed");
    select(&mut harness, "Beamz");
    set(&mut harness, "Name", "Beamz 2");
    assert!(changed(&harness));

    // Close: cancel keeps everything.
    assert!(!harness.state_mut().may_close());
    common::settle(&mut harness);
    harness.get_by_label("Cancel").click();
    common::settle(&mut harness);
    assert!(changed(&harness));
    assert!(harness.query_by_label("Beamz 2").is_some());

    // Open another: discard, then the folder dialog.
    let second = other.join("papa-kamer");
    venue::save(&venue::load(&folder).unwrap(), &second).unwrap();
    dialogs.answer(Some(&second));
    menu(&mut harness, "File", "Open venue");
    harness.get_by_label("Discard changes").click();
    common::settle(&mut harness);
    assert!(!changed(&harness));
    assert!(harness.query_by_label("Beamz").is_some());

    // New: save first, then the name.
    select(&mut harness, "Beamz");
    set(&mut harness, "Name", "Beamz 3");
    menu(&mut harness, "File", "New venue");
    harness.get_by_label("Save changes").click();
    common::settle(&mut harness);
    assert_eq!(
        venue::load(&second)
            .unwrap()
            .parts()
            .fixtures
            .iter()
            .filter(|f| f.name == "Beamz 3")
            .count(),
        1
    );
    assert!(harness.query_by_label("Venue name").is_some());
    harness.get_by_label("Cancel new venue").click();
    common::settle(&mut harness);
    assert!(title_has(&harness, "Papa kamer"));

    // Close: discard, then the app may close.
    set(&mut harness, "Name", "Beamz 4");
    assert!(!harness.state_mut().may_close());
    common::settle(&mut harness);
    harness.get_by_label("Discard changes").click();
    common::settle(&mut harness);
    assert!(harness.state_mut().may_close());
}

#[test]
fn failed_save_keeps_changes() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("a-file");
    fs::write(&file, b"").unwrap();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    menu(&mut harness, "File", "New venue");
    set(&mut harness, "Venue name", "Zaal");
    harness.get_by_label("Create venue").click();
    common::settle(&mut harness);

    dialogs.answer(Some(&file));
    menu(&mut harness, "File", "Save");
    assert!(changed(&harness));
    assert!(harness.query_by_label_contains("is not saved").is_some());
    assert!(
        harness
            .query_by_label_contains(&file.display().to_string())
            .is_some()
    );
}

#[test]
fn the_app_keeps_drawing_while_the_folder_dialog_is_open() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    dialogs.hold();
    dialogs.answer(Some(&folder));
    menu(&mut harness, "File", "Open venue");
    for _ in 0..5 {
        harness.step();
    }
    assert!(harness.query_by_label_contains("folder dialog").is_some());
    assert!(!title_has(&harness, "Papa kamer"));

    dialogs.release();
    for _ in 0..3 {
        harness.step();
    }
    common::settle(&mut harness);
    assert!(title_has(&harness, "Papa kamer"));
    assert!(harness.query_by_label_contains("folder dialog").is_none());
}
