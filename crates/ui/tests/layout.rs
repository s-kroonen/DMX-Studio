//! Layout tests: first start, restore, panel menu, docking (FR-002, FR-004 to FR-007).

#![cfg(test)]

mod common;

use egui_dock::{Node, SurfaceIndex};
use egui_kittest::kittest::Queryable;
use ui::{PANEL_MIN_SIZE, Panel, Stored};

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

/// Every panel's place: `None` when closed, else whether it is in the main dock.
fn places(harness: &mut egui_kittest::Harness<'_, ui::StudioUi>) -> Vec<(Panel, Option<bool>)> {
    Panel::ALL
        .into_iter()
        .map(|panel| {
            let in_dock = harness
                .state_mut()
                .dock_mut()
                .find_tab(&panel)
                .map(|path| path.surface == SurfaceIndex::main());
            let own = harness
                .state()
                .own_windows()
                .iter()
                .any(|window| window.panel == panel);
            (panel, in_dock.or(own.then_some(false)))
        })
        .collect()
}

#[test]
fn layout_round_trip() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    common::settle(&mut harness);
    {
        let dock = harness.state_mut().dock_mut();
        // Stack the problems list on the patch list.
        let (node, _) = dock.main_surface().find_tab(&Panel::PatchList).unwrap();
        dock.main_surface_mut()[node].append_tab(Panel::Problems);
        // Float the live controls.
        let path = dock.find_tab(&Panel::LiveControls).unwrap();
        dock.remove_tab(path);
        dock.add_window(vec![Panel::LiveControls]);
    }
    harness
        .state_mut()
        .move_to_own_window(Panel::FixtureProperties);
    common::settle(&mut harness);
    let before = places(&mut harness);
    let stored = harness.state().layout_bytes();

    let (mut restored, _dialogs) = common::harness(
        Stored {
            layout: Some(&stored),
            settings: None,
        },
        [1280.0, 800.0],
    );
    common::settle(&mut restored);
    assert_eq!(places(&mut restored), before);
    assert_eq!(
        restored
            .state_mut()
            .dock_mut()
            .main_surface()
            .find_tab(&Panel::Problems),
        restored
            .state_mut()
            .dock_mut()
            .main_surface()
            .find_tab(&Panel::PatchList)
            .map(|(node, _)| (node, 1.into())),
        "the tab group is gone"
    );
    let again: serde_json::Value =
        serde_json::from_slice(&restored.state().layout_bytes()).unwrap();
    let first: serde_json::Value = serde_json::from_slice(&stored).unwrap();
    assert_eq!(again, first);
}

#[test]
fn broken_layout_gives_first_start_and_one_notice() {
    let (mut harness, _dialogs) = common::harness(
        Stored {
            layout: Some(b"{ not json"),
            settings: None,
        },
        [1280.0, 800.0],
    );
    common::settle(&mut harness);
    assert_eq!(
        places(&mut harness),
        vec![
            (Panel::PatchList, Some(true)),
            (Panel::FixtureProperties, Some(true)),
            (Panel::LiveControls, Some(true)),
            (Panel::Problems, None),
        ]
    );
    let notice = harness.query_by_label_contains("first-start places");
    assert!(notice.is_some(), "no notice");
    harness.get_by_label("Dismiss notice").click();
    common::settle(&mut harness);
    assert!(
        harness
            .query_by_label_contains("first-start places")
            .is_none()
    );
}

#[test]
fn closed_panel_comes_back_from_the_view_menu() {
    for panel in Panel::ALL {
        let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
        common::settle(&mut harness);
        if let Some(path) = harness.state_mut().dock_mut().find_tab(&panel) {
            harness.state_mut().dock_mut().remove_tab(path);
        }
        common::settle(&mut harness);
        assert!(harness.query_by_label(panel.title()).is_none());

        harness.get_by_label("View").click();
        common::settle(&mut harness);
        harness.get_by_label(panel.title()).click();
        common::settle(&mut harness);
        let path = harness.state_mut().dock_mut().find_tab(&panel);
        assert_eq!(
            path.map(|path| path.surface),
            Some(SurfaceIndex::main()),
            "{panel:?} did not come back docked"
        );
    }
}

#[test]
fn every_panel_closed_then_reopened_from_the_view_menu() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    for panel in Panel::ALL {
        if let Some(path) = harness.state_mut().dock_mut().find_tab(&panel) {
            harness.state_mut().dock_mut().remove_tab(path);
        }
    }
    common::settle(&mut harness);
    for panel in [
        Panel::Problems,
        Panel::FixtureProperties,
        Panel::LiveControls,
        Panel::PatchList,
    ] {
        harness.get_by_label("View").click();
        common::settle(&mut harness);
        harness.get_by_label(panel.title()).click();
        common::settle(&mut harness);
    }
    assert!(
        places(&mut harness)
            .iter()
            .all(|(_, place)| *place == Some(true))
    );
}

#[test]
fn view_menu_leaves_an_own_window_panel_in_its_window() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    harness.state_mut().move_to_own_window(Panel::PatchList);
    common::settle(&mut harness);
    harness.state_mut().open_panel(Panel::PatchList);
    common::settle(&mut harness);
    assert_eq!(harness.state().own_windows().len(), 1);
    assert_eq!(places(&mut harness)[0], (Panel::PatchList, Some(false)));
}

#[test]
fn dock_stack_float_and_dock_again() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    common::settle(&mut harness);
    // Stack: the fixture properties join the patch list's tab group.
    {
        let dock = harness.state_mut().dock_mut();
        let path = dock.find_tab(&Panel::FixtureProperties).unwrap();
        dock.remove_tab(path);
        let (node, _) = dock.main_surface().find_tab(&Panel::PatchList).unwrap();
        dock.main_surface_mut()[node].append_tab(Panel::FixtureProperties);
    }
    common::settle(&mut harness);
    let dock = harness.state_mut().dock_mut();
    assert_eq!(
        dock.find_tab(&Panel::FixtureProperties)
            .map(|path| path.node),
        dock.find_tab(&Panel::PatchList).map(|path| path.node)
    );
    // Float the live controls.
    {
        let dock = harness.state_mut().dock_mut();
        let path = dock.find_tab(&Panel::LiveControls).unwrap();
        dock.remove_tab(path);
        dock.add_window(vec![Panel::LiveControls]);
    }
    common::settle(&mut harness);
    assert!(harness.query_all_by_label("Live controls").next().is_some());
    assert_eq!(places(&mut harness)[2], (Panel::LiveControls, Some(false)));
    // Dock it again below the patch list.
    {
        let dock = harness.state_mut().dock_mut();
        let path = dock.find_tab(&Panel::LiveControls).unwrap();
        dock.remove_tab(path);
        let (node, _) = dock.main_surface().find_tab(&Panel::PatchList).unwrap();
        dock.main_surface_mut()
            .split_below(node, 0.5, vec![Panel::LiveControls]);
    }
    common::settle(&mut harness);
    assert_eq!(places(&mut harness)[2], (Panel::LiveControls, Some(true)));
}

/// The full rectangles of every tab group in the main dock.
fn leaf_rects(harness: &mut egui_kittest::Harness<'_, ui::StudioUi>) -> Vec<egui::Rect> {
    harness
        .state_mut()
        .dock_mut()
        .main_surface()
        .iter()
        .filter_map(|node| node.get_leaf().map(|leaf| leaf.rect))
        .collect()
}

#[test]
fn panels_keep_their_minimum_size() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    harness.state_mut().open_panel(Panel::Problems);
    common::settle(&mut harness);
    for surface in harness.state_mut().dock_mut().iter_surfaces_mut() {
        for node in surface.iter_nodes_mut() {
            if let Node::Horizontal(split) | Node::Vertical(split) = node {
                split.fraction = 0.01;
            }
        }
    }
    common::settle(&mut harness);
    let rects = leaf_rects(&mut harness);
    assert_eq!(rects.len(), 4);
    for rect in rects {
        assert!(
            rect.width() >= PANEL_MIN_SIZE.x - 1.0 && rect.height() >= PANEL_MIN_SIZE.y - 1.0,
            "{rect:?}"
        );
    }

    // At the smallest window three columns of 240 do not fit; each keeps an equal share.
    harness.set_size(egui::vec2(640.0, 400.0));
    common::settle(&mut harness);
    for rect in leaf_rects(&mut harness) {
        assert!(rect.width() >= 180.0 && rect.height() >= 80.0, "{rect:?}");
    }
}

#[test]
fn own_window_has_the_window_buttons_of_the_main_window() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    common::settle(&mut harness);
    let count = |harness: &egui_kittest::Harness<'_, ui::StudioUi>, name: &str| {
        harness.query_all_by_label(name).count()
    };
    for name in ["Minimise", "Maximise", "Close"] {
        assert_eq!(count(&harness, name), 1, "{name}");
    }
    harness.state_mut().move_to_own_window(Panel::PatchList);
    common::settle(&mut harness);
    for name in ["Minimise", "Maximise", "Close"] {
        assert_eq!(count(&harness, name), 2, "{name} in the own window");
    }
}

#[test]
fn frame_time_shows_in_the_title_from_the_view_menu() {
    let (mut harness, _dialogs) = common::harness(Stored::default(), [1280.0, 800.0]);
    common::settle(&mut harness);
    assert!(harness.query_by_label_contains(" fps").is_none());

    for on in [true, false] {
        harness.get_by_label("View").click();
        common::settle(&mut harness);
        harness.get_by_label("Show frame time").click();
        for _ in 0..5 {
            harness.step();
        }
        common::settle(&mut harness);
        assert_eq!(
            harness.query_by_label_contains(" fps").is_some(),
            on,
            "frame time in the title: {on}"
        );
    }
}
