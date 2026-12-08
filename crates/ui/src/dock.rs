//! The panels of the workspace and the dock that holds them (FR-002, data-model.md "Panel").

use egui_dock::{DockState, NodeIndex, TabViewer};
use serde::{Deserialize, Serialize};

/// A named part of the workspace, stored by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Panel {
    /// Every fixture with its address and groups.
    PatchList,
    /// The fields of the selected fixture.
    FixtureProperties,
    /// The selected fixtures; values follow with the engine (DMX-15).
    LiveControls,
    /// Every problem of the open venue.
    Problems,
}

impl Panel {
    /// Every panel, in menu order.
    pub const ALL: [Self; 4] = [
        Self::PatchList,
        Self::FixtureProperties,
        Self::LiveControls,
        Self::Problems,
    ];

    /// The name the operator reads.
    pub fn title(self) -> &'static str {
        match self {
            Self::PatchList => "Patch list",
            Self::FixtureProperties => "Fixture properties",
            Self::LiveControls => "Live controls",
            Self::Problems => "Problems",
        }
    }
}

/// The smallest size of any panel, docked or in an own window, in points.
pub const PANEL_MIN_SIZE: egui::Vec2 = egui::vec2(240.0, 160.0);

/// The layout of a first start: live controls in the centre, the patch list left and the
/// fixture properties right (data-model.md "Panel"); the problems list below the centre when
/// `with_problems`.
pub fn first_start(with_problems: bool) -> DockState<Panel> {
    let mut dock = DockState::new(vec![Panel::LiveControls]);
    let surface = dock.main_surface_mut();
    let [centre, _left] = surface.split_left(NodeIndex::root(), 0.3, vec![Panel::PatchList]);
    let [centre, _right] = surface.split_right(centre, 0.7, vec![Panel::FixtureProperties]);
    if with_problems {
        surface.split_below(centre, 0.75, vec![Panel::Problems]);
    }
    dock
}

/// What the tab menus asked for during one frame; applied after the dock is drawn.
#[derive(Debug, Default)]
pub struct DockRequests {
    /// Panels to move into an own window (FR-003).
    pub to_own_window: Vec<Panel>,
}

/// Draws the panels in the dock.
pub struct PanelViewer<'a> {
    /// Requests from the tab menus.
    pub requests: &'a mut DockRequests,
}

impl TabViewer for PanelViewer<'_> {
    type Tab = Panel;

    fn title(&mut self, tab: &mut Panel) -> egui::WidgetText {
        tab.title().into()
    }

    fn id(&mut self, tab: &mut Panel) -> egui::Id {
        egui::Id::unique(("panel", *tab))
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Panel) {
        panel_ui(ui, *tab);
    }

    fn context_menu(&mut self, ui: &mut egui::Ui, tab: &mut Panel, _path: egui_dock::NodePath) {
        if ui.button("Move to own window").clicked() {
            self.requests.to_own_window.push(*tab);
            ui.close();
        }
    }
}

/// The content of a panel, the same docked and in an own window.
pub fn panel_ui(ui: &mut egui::Ui, panel: Panel) {
    ui.set_min_size(PANEL_MIN_SIZE);
    ui.label(panel.title());
}

#[cfg(test)]
mod tests {
    use super::{Panel, first_start};

    #[test]
    fn first_start_holds_patch_list_properties_and_live_controls() {
        let dock = first_start(false);
        let mut tabs: Vec<Panel> = dock.iter_all_tabs().map(|(_, tab)| *tab).collect();
        tabs.sort();
        assert_eq!(
            tabs,
            vec![
                Panel::PatchList,
                Panel::FixtureProperties,
                Panel::LiveControls
            ]
        );
        assert!(first_start(true).find_tab(&Panel::Problems).is_some());
    }

    #[test]
    fn panels_are_stored_by_name() {
        let names: Vec<String> = Panel::ALL
            .iter()
            .filter_map(|panel| serde_json::to_string(panel).ok())
            .collect();
        assert_eq!(
            names,
            [
                "\"patch_list\"",
                "\"fixture_properties\"",
                "\"live_controls\"",
                "\"problems\""
            ]
        );
    }
}
