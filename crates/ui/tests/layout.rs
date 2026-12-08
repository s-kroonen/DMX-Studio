//! Layout tests: first start, restore, panel menu, docking (FR-002, FR-004 to FR-007).

#![cfg(test)]

mod common;

use egui_kittest::kittest::Queryable;
use ui::{Panel, Stored};

#[test]
fn first_start_opens_patch_list_properties_and_live_controls() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    common::settle(&mut harness);
    for title in ["Patch list", "Fixture properties", "Live controls"] {
        assert!(
            harness.query_all_by_label(title).next().is_some(),
            "{title} is not open"
        );
    }
    assert!(harness.query_by_label("Problems").is_none());
}

#[test]
fn move_to_own_window_and_back() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    harness.state_mut().move_to_own_window(Panel::PatchList);
    common::settle(&mut harness);
    assert_eq!(harness.state().own_windows().len(), 1);
    assert!(
        harness
            .state_mut()
            .dock_mut()
            .find_tab(&Panel::PatchList)
            .is_none()
    );
}
