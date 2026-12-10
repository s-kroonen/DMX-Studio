//! The panels of the workspace and the dock that holds them (FR-002, data-model.md "Panel").

use egui_dock::{DockState, Node, NodeIndex, SurfaceIndex, TabViewer, Tree};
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

    /// The name in `layout.json`, the same as the serde name.
    pub fn name(self) -> &'static str {
        match self {
            Self::PatchList => "patch_list",
            Self::FixtureProperties => "fixture_properties",
            Self::LiveControls => "live_controls",
            Self::Problems => "problems",
        }
    }

    /// The panel stored as `name`; `None` for a name this version does not know.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|panel| panel.name() == name)
    }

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

/// Opens a closed `panel` in its first-start place in the main dock (FR-007): the patch list
/// on the left, the fixture properties on the right, the problems list below the live
/// controls, the live controls above the problems list or beside the side panels. A panel that
/// is already docked is left where it is.
pub fn open_in_place(dock: &mut DockState<Panel>, panel: Panel) {
    if dock.find_tab(&panel).is_some() {
        return;
    }
    let main = dock.main_surface_mut();
    if main.iter().all(|node| node.tabs_count() == 0) {
        *main = Tree::new(vec![panel]);
        return;
    }
    let leaf_of = |main: &Tree<Panel>, other: Panel| main.find_tab(&other).map(|(node, _)| node);
    match panel {
        Panel::PatchList => {
            main.split_left(NodeIndex::root(), 0.3, vec![panel]);
        }
        Panel::FixtureProperties => {
            main.split_right(NodeIndex::root(), 0.7, vec![panel]);
        }
        Panel::Problems => {
            let above = leaf_of(main, Panel::LiveControls).unwrap_or(NodeIndex::root());
            main.split_below(above, 0.75, vec![panel]);
        }
        Panel::LiveControls => {
            if let Some(below) = leaf_of(main, Panel::Problems) {
                main.split_above(below, 0.75, vec![panel]);
            } else if let Some(left) = leaf_of(main, Panel::PatchList) {
                main.split_right(left, 0.3, vec![panel]);
            } else {
                main.split_left(NodeIndex::root(), 0.7, vec![panel]);
            }
        }
    }
}

/// Brings a docked `panel` to the front of its tab group.
pub fn show_tab(dock: &mut DockState<Panel>, panel: Panel) {
    if let Some(path) = dock.find_tab(&panel) {
        let _ = dock.set_active_tab(path);
        dock.set_focused_node_and_surface(path.node_path());
    }
}

/// Keeps every tab group at least [`PANEL_MIN_SIZE`] where the space allows; where it does
/// not, each part gets its share of the minimum. Runs after the dock is drawn, on the sizes of
/// that frame. Returns true when a split changed, so the next frame draws it.
pub fn keep_min_sizes(dock: &mut DockState<Panel>) -> bool {
    let surfaces: Vec<SurfaceIndex> = dock
        .iter_surfaces_indexed()
        .filter(|(_, surface)| surface.node_tree().is_some())
        .map(|(index, _)| index)
        .collect();
    let mut changed = false;
    for surface in surfaces {
        changed |= keep_min_sizes_in(&mut dock[surface], NodeIndex::root());
    }
    changed
}

fn keep_min_sizes_in(tree: &mut Tree<Panel>, index: NodeIndex) -> bool {
    if index.0 >= tree.len() {
        return false;
    }
    let (left_right, size) = match &tree[index] {
        Node::Horizontal(split) => (true, split.rect.width()),
        Node::Vertical(split) => (false, split.rect.height()),
        _ => return false,
    };
    let first = min_size(tree, index.left());
    let second = min_size(tree, index.right());
    let (first, second) = if left_right {
        (first.x, second.x)
    } else {
        (first.y, second.y)
    };
    let mut changed = false;
    if let Node::Horizontal(split) | Node::Vertical(split) = &mut tree[index]
        && size.is_finite()
        && size > 0.0
    {
        let fraction = if first + second <= size {
            split.fraction.clamp(first / size, 1.0 - second / size)
        } else {
            first / (first + second)
        };
        if (fraction - split.fraction).abs() > 1e-4 {
            split.fraction = fraction;
            changed = true;
        }
    }
    changed |= keep_min_sizes_in(tree, index.left());
    changed |= keep_min_sizes_in(tree, index.right());
    changed
}

/// The smallest size the node at `index` needs for every tab group in it.
fn min_size(tree: &Tree<Panel>, index: NodeIndex) -> egui::Vec2 {
    if index.0 >= tree.len() {
        return egui::Vec2::ZERO;
    }
    match &tree[index] {
        Node::Empty => egui::Vec2::ZERO,
        Node::Leaf(_) => PANEL_MIN_SIZE,
        Node::Horizontal(_) => {
            let (first, second) = (min_size(tree, index.left()), min_size(tree, index.right()));
            egui::vec2(first.x + second.x, first.y.max(second.y))
        }
        Node::Vertical(_) => {
            let (first, second) = (min_size(tree, index.left()), min_size(tree, index.right()));
            egui::vec2(first.x.max(second.x), first.y + second.y)
        }
    }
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
    /// What the panels read and change.
    pub panels: crate::panels::Context<'a>,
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
        crate::panels::show(ui, *tab, &mut self.panels);
    }

    /// None: each panel scrolls itself, the way its content needs (`panels::show`). The dock's
    /// own scroll area let a form grow wider than its panel.
    fn scroll_bars(&self, _tab: &Panel) -> [bool; 2] {
        [false, false]
    }

    fn context_menu(&mut self, ui: &mut egui::Ui, tab: &mut Panel, _path: egui_dock::NodePath) {
        if ui.button("Move to own window").clicked() {
            self.requests.to_own_window.push(*tab);
            ui.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use egui_dock::{DockState, Node, SurfaceIndex};

    use super::{Panel, first_start, keep_min_sizes, open_in_place};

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
        for panel in Panel::ALL {
            assert_eq!(
                serde_json::to_string(&panel).ok(),
                Some(format!("\"{}\"", panel.name()))
            );
            assert_eq!(Panel::from_name(panel.name()), Some(panel));
        }
        assert_eq!(Panel::from_name("spotlights"), None);
    }

    fn close(dock: &mut DockState<Panel>, panel: Panel) {
        if let Some(path) = dock.find_tab(&panel) {
            dock.remove_tab(path);
        }
    }

    #[test]
    fn closed_panels_open_in_the_main_dock() {
        let mut order = Panel::ALL.to_vec();
        for _ in 0..Panel::ALL.len() {
            order.rotate_left(1);
            let mut dock = first_start(true);
            for panel in Panel::ALL {
                close(&mut dock, panel);
            }
            for panel in &order {
                open_in_place(&mut dock, *panel);
                open_in_place(&mut dock, *panel);
            }
            for panel in Panel::ALL {
                assert_eq!(
                    dock.find_tab(&panel).map(|path| path.surface),
                    Some(SurfaceIndex::main()),
                    "{panel:?} after {order:?}"
                );
            }
            assert_eq!(dock.iter_all_tabs().count(), Panel::ALL.len());
        }
    }

    #[test]
    fn closed_panel_opens_on_its_side() {
        let mut dock = first_start(false);
        close(&mut dock, Panel::PatchList);
        open_in_place(&mut dock, Panel::PatchList);
        let main = dock.main_surface();
        let Some(Node::Horizontal(split)) = main.root_node() else {
            panic!("no left-right split at the root");
        };
        assert!((split.fraction - 0.3).abs() < 1e-6);
        assert_eq!(
            main.find_tab(&Panel::PatchList).map(|(node, _)| node),
            Some(egui_dock::NodeIndex::root().left())
        );
    }

    #[test]
    fn tight_split_gives_each_part_its_minimum() {
        let mut dock = first_start(true);
        for node in dock.main_surface_mut().iter_mut() {
            if let Node::Horizontal(split) | Node::Vertical(split) = node {
                split.fraction = 0.01;
                split.rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0));
            }
        }
        assert!(keep_min_sizes(&mut dock));
        assert!(!keep_min_sizes(&mut dock));
        let root = dock.main_surface().root_node();
        let Some(Node::Horizontal(split)) = root else {
            panic!("no root split");
        };
        // The patch list keeps 240 of 1000; the rest needs 2 × 240.
        assert!((split.fraction - 0.24).abs() < 1e-4, "{}", split.fraction);

        for node in dock.main_surface_mut().iter_mut() {
            if let Node::Horizontal(split) | Node::Vertical(split) = node {
                split.rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 300.0));
            }
        }
        keep_min_sizes(&mut dock);
        let Some(Node::Horizontal(split)) = dock.main_surface().root_node() else {
            panic!("no root split");
        };
        // 600 is less than 3 × 240: the patch list gets one third.
        assert!(
            (split.fraction - 1.0 / 3.0).abs() < 1e-4,
            "{}",
            split.fraction
        );
    }
}
