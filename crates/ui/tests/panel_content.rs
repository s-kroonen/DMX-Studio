//! The content of every panel at every window size: each control keeps the height of one row,
//! and the fields of the fixture properties use the width of their panel.

#![cfg(test)]

mod common;

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use ui::{Panel, Stored, StudioUi};

/// The tallest a control may be: one row of text with its margins.
const ROW_HEIGHT_MAX: f32 = 32.0;

/// How far a field may end from the right edge of its panel (margin and scroll bar).
const FIELD_GAP_MAX: f32 = 32.0;

/// A field ends at least this far inside the right edge of its panel: the panel's margin.
const FIELD_GAP_MIN: f32 = 4.0;

const CONTROLS: [Role; 5] = [
    Role::Button,
    Role::CheckBox,
    Role::ComboBox,
    Role::TextInput,
    Role::ListBoxOption,
];

/// Window sizes in points, each on a display of 1, 1.5 and 2 pixels per point.
const SIZES: [[f32; 2]; 3] = [[1600.0, 1000.0], [1280.0, 800.0], [640.0, 400.0]];
const SCALES: [f32; 3] = [1.0, 1.5, 2.0];

fn every_size() -> impl Iterator<Item = ([f32; 2], f32)> {
    SIZES
        .into_iter()
        .flat_map(|size| SCALES.into_iter().map(move |scale| (size, scale)))
}

/// A workspace of `size` points at `scale` pixels per point, with the test venue open, every panel docked and a fixture selected.
fn workspace(size: [f32; 2], scale: f32) -> (tempfile::TempDir, Harness<'static, StudioUi>) {
    let (temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::scaled_harness(Stored::default(), size, scale);
    common::settle(&mut harness);
    dialogs.answer(Some(&folder));
    harness.get_by_label("File").click();
    harness.run();
    harness.get_by_label("Open venue").click();
    common::settle(&mut harness);
    for panel in Panel::ALL {
        harness.state_mut().open_panel(panel);
    }
    common::settle(&mut harness);
    harness.get_by_label("Beamz").click();
    common::settle(&mut harness);
    (temp, harness)
}

fn panel_rects(harness: &mut Harness<'static, StudioUi>) -> Vec<egui::Rect> {
    harness
        .state_mut()
        .dock_mut()
        .main_surface()
        .iter()
        .filter_map(|node| node.get_leaf().map(|leaf| leaf.rect))
        .collect()
}

fn panel_of(panels: &[egui::Rect], rect: egui::Rect) -> egui::Rect {
    *panels
        .iter()
        .find(|panel| panel.contains(rect.center()))
        .expect("a panel")
}

/// Every control keeps the height of one row; fields, lists to pick from and check boxes stay
/// inside their panel (rows of the patch list and the problems list scroll sideways).
#[test]
fn every_control_keeps_the_height_of_one_row() {
    for (size, scale) in every_size() {
        let (_temp, mut harness) = workspace(size, scale);
        let panels = panel_rects(&mut harness);
        for role in CONTROLS {
            for node in harness.query_all(By::new().role(role)) {
                let rect = node.rect();
                if !panels.iter().any(|panel| panel.contains(rect.center())) {
                    continue;
                }
                if matches!(role, Role::TextInput | Role::ComboBox | Role::CheckBox) {
                    assert!(
                        rect.right() <= panel_of(&panels, rect).right() - FIELD_GAP_MIN,
                        "{role:?} {:?} runs past its panel at {size:?} × {scale}: {rect:?} in {:?}",
                        node.accesskit_node().label(),
                        panel_of(&panels, rect)
                    );
                }
                assert!(
                    rect.height() <= ROW_HEIGHT_MAX,
                    "{role:?} {:?} is {} high at {size:?} × {scale}",
                    node.accesskit_node().label(),
                    rect.height()
                );
            }
        }
    }
}

#[test]
fn fixture_fields_use_the_width_of_the_panel() {
    for (size, scale) in every_size() {
        let (_temp, mut harness) = workspace(size, scale);
        let panels = panel_rects(&mut harness);
        let name = harness.get_by_label("Name").rect();
        let panel = *panels
            .iter()
            .find(|panel| panel.contains(name.center()))
            .expect("the fixture properties");
        let mut fields = harness
            .query_all(By::new().role(Role::TextInput))
            .chain(harness.query_all(By::new().role(Role::ComboBox)))
            .map(|node| (node.accesskit_node().label(), node.rect()))
            .filter(|(_, rect)| panel.contains(rect.center()))
            .peekable();
        assert!(fields.peek().is_some());
        for (label, rect) in fields {
            let gap = panel.right() - rect.right();
            assert!(
                (FIELD_GAP_MIN..=FIELD_GAP_MAX).contains(&gap),
                "{label:?} ends at {} in a panel to {} at {size:?} × {scale}",
                rect.right(),
                panel.right()
            );
        }
    }
}
