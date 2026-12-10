//! The stored layout, `layout.json` (FR-005, FR-006, data-model.md "Layout").

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use egui_dock::{DockState, Node, NodeIndex, Split, Surface, Tree};
use serde::{Deserialize, Serialize};

use crate::dock::{self, PANEL_MIN_SIZE, Panel};
use crate::own_windows::OwnWindow;

/// The largest `layout.json` the app reads.
pub const LAYOUT_LIMIT: usize = 1024 * 1024;

/// The format this version writes and reads.
const FORMAT_VERSION: u32 = 1;

/// The share of a split either side keeps at least, so a hand-edited file never hides a panel.
const FRACTION_RANGE: std::ops::RangeInclusive<f32> = 0.05..=0.95;

/// The largest size and the farthest position a stored window keeps, in points.
const SIZE_MAX: f32 = 16_384.0;
const POSITION_MAX: f32 = 100_000.0;

/// The layout the workspace starts from.
pub struct Layout {
    /// Docked, stacked and floating panels.
    pub dock: DockState<Panel>,
    /// Panels in own windows.
    pub own_windows: Vec<OwnWindow>,
    /// The venue folder opened or saved last.
    pub last_venue: Option<PathBuf>,
}

impl Layout {
    fn first_start() -> Self {
        Self {
            dock: dock::first_start(false),
            own_windows: Vec::new(),
            last_venue: None,
        }
    }
}

/// `layout.json`, format version 1. The dock is stored as its own tree of splits and tab
/// groups, not in egui_dock's serde form, so a hand-edited file can only describe a tree the
/// dock builds itself.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutFile {
    format_version: u32,
    dock: StoredDock,
    own_windows: Vec<StoredWindow>,
    last_venue: Option<PathBuf>,
}

/// Only the version, read first, so a later format is named as such.
#[derive(Deserialize)]
struct VersionOnly {
    format_version: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredDock {
    /// The tree inside the main window; `None` when every docked panel is closed.
    main: Option<StoredNode>,
    /// egui_dock's floating windows inside the main window.
    floating: Vec<StoredFloating>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredFloating {
    position: Option<[f32; 2]>,
    size: Option<[f32; 2]>,
    node: StoredNode,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum StoredNode {
    /// A tab group; panels by name.
    Tabs { panels: Vec<String>, active: usize },
    /// Two parts side by side or above each other; `fraction` is the share of `first`.
    Split {
        direction: Direction,
        fraction: f32,
        first: Box<StoredNode>,
        second: Box<StoredNode>,
    },
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Direction {
    /// `first` left, `second` right.
    LeftRight,
    /// `first` above, `second` below.
    TopBottom,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredWindow {
    panel: String,
    size: [f32; 2],
    position: Option<[f32; 2]>,
}

/// Reads `layout.json`; any failure gives the first-start layout and the notice to show.
pub fn read(bytes: Option<&[u8]>) -> (Layout, Option<String>) {
    match parse(bytes) {
        Ok(layout) => (layout, None),
        Err(reason) => (
            Layout::first_start(),
            Some(format!(
                "{reason}: the panels are in their first-start places."
            )),
        ),
    }
}

fn parse(bytes: Option<&[u8]>) -> Result<Layout, String> {
    let bytes = bytes.ok_or("No stored layout")?;
    if bytes.len() > LAYOUT_LIMIT {
        return Err("The stored layout is larger than 1 MiB".to_owned());
    }
    let version: VersionOnly = serde_json::from_slice(bytes)
        .map_err(|error| format!("The stored layout does not read ({error})"))?;
    if version.format_version != FORMAT_VERSION {
        return Err(format!(
            "The stored layout has format version {}, this app reads {FORMAT_VERSION}",
            version.format_version
        ));
    }
    let file: LayoutFile = serde_json::from_slice(bytes)
        .map_err(|error| format!("The stored layout does not read ({error})"))?;
    Ok(build(file))
}

/// Builds the workspace from a parsed file: unknown panels are left out, a panel stored twice
/// comes back once (main dock first, then floating windows, then own windows), numbers are
/// brought into range.
fn build(file: LayoutFile) -> Layout {
    let mut seen = BTreeSet::new();
    let mut dock = DockState::new(Vec::new());
    *dock.main_surface_mut() = file
        .dock
        .main
        .and_then(|node| prune(node, &mut seen))
        .map_or_else(|| Tree::new(Vec::new()), |node| tree_of(&node));
    for floating in file.dock.floating {
        if let Some(node) = prune(floating.node, &mut seen) {
            let surface = dock.add_window(Vec::new());
            dock[surface] = tree_of(&node);
            if let Some(state) = dock.get_window_state_mut(surface) {
                if let Some(position) = floating.position.and_then(position_of) {
                    state.set_position(position);
                }
                if let Some(size) = floating.size {
                    state.set_size(size_of(size));
                }
            }
        }
    }
    let own_windows = file
        .own_windows
        .into_iter()
        .filter_map(|stored| {
            let panel = Panel::from_name(&stored.panel)?;
            seen.insert(panel).then(|| OwnWindow {
                position: stored.position.and_then(position_of),
                size: size_of(stored.size),
                ..OwnWindow::new(panel)
            })
        })
        .collect();
    Layout {
        dock,
        own_windows,
        last_venue: file.last_venue,
    }
}

/// A node with only known panels not seen before; `None` when nothing is left. A split with
/// one empty side becomes the other side, so every split left has two parts.
fn prune(node: StoredNode, seen: &mut BTreeSet<Panel>) -> Option<StoredNode> {
    match node {
        StoredNode::Tabs { panels, active } => {
            let mut kept = Vec::new();
            let mut kept_active = 0;
            for (index, name) in panels.iter().enumerate() {
                if let Some(panel) = Panel::from_name(name)
                    && seen.insert(panel)
                {
                    if index <= active {
                        kept_active = kept.len();
                    }
                    kept.push(panel.name().to_owned());
                }
            }
            (!kept.is_empty()).then_some(StoredNode::Tabs {
                panels: kept,
                active: kept_active,
            })
        }
        StoredNode::Split {
            direction,
            fraction,
            first,
            second,
        } => match (prune(*first, seen), prune(*second, seen)) {
            (Some(first), Some(second)) => Some(StoredNode::Split {
                direction,
                fraction: if fraction.is_finite() {
                    fraction.clamp(*FRACTION_RANGE.start(), *FRACTION_RANGE.end())
                } else {
                    0.5
                },
                first: Box::new(first),
                second: Box::new(second),
            }),
            (Some(only), None) | (None, Some(only)) => Some(only),
            (None, None) => None,
        },
    }
}

/// The dock tree of a pruned node: every tab group has a known panel, every split two parts.
fn tree_of(node: &StoredNode) -> Tree<Panel> {
    let mut tree = Tree::new(first_tabs(node));
    fill(&mut tree, NodeIndex::root(), node);
    tree
}

/// Fills `index`, which holds the tabs of `first_tabs(node)`, with the rest of `node`.
fn fill(tree: &mut Tree<Panel>, index: NodeIndex, node: &StoredNode) {
    match node {
        StoredNode::Tabs { active, .. } => {
            if let Some(leaf) = tree[index].get_leaf_mut() {
                let _ = leaf.set_active_tab(*active);
            }
        }
        StoredNode::Split {
            direction,
            fraction,
            first,
            second,
        } => {
            let split = match direction {
                Direction::LeftRight => Split::Right,
                Direction::TopBottom => Split::Below,
            };
            let [old, new] =
                tree.split(index, split, *fraction, Node::leaf_with(first_tabs(second)));
            fill(tree, old, first);
            fill(tree, new, second);
        }
    }
}

/// The panels of the first tab group of `node`.
fn first_tabs(node: &StoredNode) -> Vec<Panel> {
    match node {
        StoredNode::Tabs { panels, .. } => panels
            .iter()
            .filter_map(|name| Panel::from_name(name))
            .collect(),
        StoredNode::Split { first, .. } => first_tabs(first),
    }
}

fn size_of([width, height]: [f32; 2]) -> egui::Vec2 {
    let clamp = |value: f32, min: f32| {
        if value.is_finite() {
            value.clamp(min, SIZE_MAX)
        } else {
            min
        }
    };
    egui::vec2(
        clamp(width, PANEL_MIN_SIZE.x),
        clamp(height, PANEL_MIN_SIZE.y),
    )
}

fn position_of([x, y]: [f32; 2]) -> Option<egui::Pos2> {
    (x.is_finite() && y.is_finite()).then(|| {
        egui::pos2(
            x.clamp(-POSITION_MAX, POSITION_MAX),
            y.clamp(-POSITION_MAX, POSITION_MAX),
        )
    })
}

/// `layout.json` for the given workspace.
pub fn to_bytes(
    dock: &DockState<Panel>,
    own_windows: &[OwnWindow],
    last_venue: Option<&Path>,
) -> Vec<u8> {
    let mut main = None;
    let mut floating = Vec::new();
    for surface in dock.iter_surfaces() {
        match surface {
            Surface::Empty => {}
            Surface::Main(tree) => main = stored_node(tree, NodeIndex::root()),
            Surface::Window(tree, state) => {
                if let Some(node) = stored_node(tree, NodeIndex::root()) {
                    let rect = state.rect();
                    let finite = rect.min.x.is_finite() && rect.max.y.is_finite();
                    floating.push(StoredFloating {
                        position: finite.then_some([rect.min.x, rect.min.y]),
                        size: finite.then_some([rect.width(), rect.height()]),
                        node,
                    });
                }
            }
        }
    }
    let file = LayoutFile {
        format_version: FORMAT_VERSION,
        dock: StoredDock { main, floating },
        own_windows: own_windows
            .iter()
            .map(|window| StoredWindow {
                panel: window.panel.name().to_owned(),
                size: [window.size.x, window.size.y],
                position: window.position.map(|position| [position.x, position.y]),
            })
            .collect(),
        last_venue: last_venue.map(Path::to_path_buf),
    };
    serde_json::to_vec_pretty(&file).unwrap_or_default()
}

/// The stored form of the node at `index`; `None` for an empty node.
fn stored_node(tree: &Tree<Panel>, index: NodeIndex) -> Option<StoredNode> {
    if index.0 >= tree.len() {
        return None;
    }
    match &tree[index] {
        Node::Empty => None,
        Node::Leaf(leaf) => (!leaf.tabs.is_empty()).then(|| StoredNode::Tabs {
            panels: leaf
                .tabs
                .iter()
                .map(|panel| panel.name().to_owned())
                .collect(),
            active: leaf.active.0.min(leaf.tabs.len() - 1),
        }),
        Node::Horizontal(split) | Node::Vertical(split) => {
            let direction = if matches!(tree[index], Node::Horizontal(_)) {
                Direction::LeftRight
            } else {
                Direction::TopBottom
            };
            match (
                stored_node(tree, index.left()),
                stored_node(tree, index.right()),
            ) {
                (Some(first), Some(second)) => Some(StoredNode::Split {
                    direction,
                    fraction: split.fraction,
                    first: Box::new(first),
                    second: Box::new(second),
                }),
                (Some(only), None) | (None, Some(only)) => Some(only),
                (None, None) => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use egui_dock::{DockState, SurfaceIndex};

    use super::{LAYOUT_LIMIT, Layout, read, to_bytes};
    use crate::dock::{Panel, first_start};
    use crate::own_windows::OwnWindow;

    fn sorted_tabs(dock: &DockState<Panel>) -> Vec<Panel> {
        let mut tabs: Vec<Panel> = dock.iter_all_tabs().map(|(_, tab)| *tab).collect();
        tabs.sort();
        tabs
    }

    fn assert_first_start(bytes: &[u8]) {
        let (layout, notice) = read(Some(bytes));
        assert_eq!(
            sorted_tabs(&layout.dock),
            sorted_tabs(&first_start(false)),
            "not the first-start layout"
        );
        assert!(layout.own_windows.is_empty());
        assert!(layout.last_venue.is_none());
        assert!(notice.is_some(), "no notice");
    }

    fn bytes_of(layout: &Layout) -> Vec<u8> {
        to_bytes(
            &layout.dock,
            &layout.own_windows,
            layout.last_venue.as_deref(),
        )
    }

    /// A stored layout with a split, a tab group, an own window and a venue.
    fn full_layout() -> Layout {
        let mut dock = first_start(false);
        if let Some(path) = dock.find_tab(&Panel::FixtureProperties) {
            dock.remove_tab(path);
        }
        if let Some((node, _)) = dock.main_surface().find_tab(&Panel::PatchList) {
            dock.main_surface_mut()[node].append_tab(Panel::Problems);
        }
        let mut window = OwnWindow::new(Panel::FixtureProperties);
        window.position = Some(egui::pos2(2100.0, 140.0));
        Layout {
            dock,
            own_windows: vec![window],
            last_venue: Some(Path::new("venues").join("papa-kamer")),
        }
    }

    #[test]
    fn missing_file_gives_first_start_and_a_notice() {
        let (layout, notice) = read(None);
        assert_eq!(sorted_tabs(&layout.dock), sorted_tabs(&first_start(false)));
        assert!(notice.is_some());
    }

    #[test]
    fn broken_file_gives_first_start_and_a_notice() {
        assert_first_start(b"{ not json");
        assert_first_start(b"");
        assert_first_start(&[0xff, 0xfe, 0x00]);
    }

    #[test]
    fn file_over_the_limit_gives_first_start_and_a_notice() {
        let mut bytes = bytes_of(&full_layout());
        bytes.resize(LAYOUT_LIMIT + 1, b' ');
        assert_first_start(&bytes);
    }

    /// The stored form of `layout`, as a JSON value to edit.
    fn value_of(layout: &Layout) -> serde_json::Value {
        serde_json::from_slice(&bytes_of(layout)).unwrap()
    }

    #[test]
    fn later_format_version_gives_first_start_and_a_notice() {
        let mut value = value_of(&full_layout());
        value["format_version"] = 2.into();
        assert_first_start(&serde_json::to_vec(&value).unwrap());
    }

    #[test]
    fn unknown_field_gives_first_start_and_a_notice() {
        let mut value = value_of(&full_layout());
        value["colour"] = "red".into();
        assert_first_start(&serde_json::to_vec(&value).unwrap());
        let mut value = value_of(&full_layout());
        value["own_windows"][0]["colour"] = "red".into();
        assert_first_start(&serde_json::to_vec(&value).unwrap());
    }

    #[test]
    fn stored_layout_comes_back() {
        let stored = bytes_of(&full_layout());
        let (layout, notice) = read(Some(&stored));
        assert!(notice.is_none(), "{notice:?}");
        assert_eq!(bytes_of(&layout), stored);
        assert_eq!(
            layout.dock.main_surface().find_tab(&Panel::Problems),
            layout
                .dock
                .main_surface()
                .find_tab(&Panel::PatchList)
                .map(|(node, _)| (node, 1.into())),
            "the tab group is gone"
        );
        assert_eq!(
            layout.dock.find_tab(&Panel::LiveControls).unwrap().surface,
            SurfaceIndex::main()
        );
        assert_eq!(layout.own_windows.len(), 1);
        assert_eq!(layout.own_windows[0].panel, Panel::FixtureProperties);
        assert_eq!(
            layout.own_windows[0].position,
            Some(egui::pos2(2100.0, 140.0))
        );
        assert_eq!(
            layout.last_venue.as_deref(),
            Some(Path::new("venues").join("papa-kamer").as_path())
        );
    }

    #[test]
    fn floating_window_comes_back() {
        let mut dock = first_start(false);
        if let Some(path) = dock.find_tab(&Panel::LiveControls) {
            dock.remove_tab(path);
        }
        let surface = dock.add_window(vec![Panel::LiveControls]);
        if let Some(state) = dock.get_window_state_mut(surface) {
            state.set_position(egui::pos2(300.0, 200.0));
        }
        let stored = to_bytes(&dock, &[], None);
        let (layout, notice) = read(Some(&stored));
        assert!(notice.is_none(), "{notice:?}");
        assert_ne!(
            layout.dock.find_tab(&Panel::LiveControls).unwrap().surface,
            SurfaceIndex::main()
        );
        assert_eq!(to_bytes(&layout.dock, &[], None), stored);
    }

    #[test]
    fn unknown_panel_is_left_out_and_the_rest_comes_back() {
        let text = String::from_utf8(bytes_of(&full_layout())).unwrap();
        let unknown = text.replacen("\"problems\"", "\"spotlights\"", 1);
        assert_ne!(text, unknown);
        let (layout, notice) = read(Some(unknown.as_bytes()));
        assert!(notice.is_none(), "{notice:?}");
        assert_eq!(
            sorted_tabs(&layout.dock),
            vec![Panel::PatchList, Panel::LiveControls]
        );
        assert_eq!(layout.own_windows.len(), 1);
        let own = text.replace("\"fixture_properties\"", "\"spotlights\"");
        let (layout, _) = read(Some(own.as_bytes()));
        assert!(layout.own_windows.is_empty());
    }

    #[test]
    fn a_panel_stored_twice_comes_back_once() {
        let mut layout = full_layout();
        layout.own_windows.push(OwnWindow::new(Panel::PatchList));
        layout.dock.add_window(vec![Panel::Problems]);
        let (back, _) = read(Some(&bytes_of(&layout)));
        assert_eq!(
            sorted_tabs(&back.dock),
            vec![Panel::PatchList, Panel::LiveControls, Panel::Problems]
        );
        assert_eq!(back.own_windows.len(), 1);
    }

    /// Sets every value named `key` inside `value` to `to`.
    fn set_all(value: &mut serde_json::Value, key: &str, to: &serde_json::Value) -> usize {
        let mut count = 0;
        match value {
            serde_json::Value::Object(map) => {
                for (name, inner) in map.iter_mut() {
                    if name == key {
                        *inner = to.clone();
                        count += 1;
                    } else {
                        count += set_all(inner, key, to);
                    }
                }
            }
            serde_json::Value::Array(items) => {
                for inner in items {
                    count += set_all(inner, key, to);
                }
            }
            _ => {}
        }
        count
    }

    #[test]
    fn hand_edited_numbers_stay_in_range() {
        for fraction in [7.5, -2.0, 0.0, 1.0] {
            let mut value = value_of(&full_layout());
            assert!(set_all(&mut value, "fraction", &fraction.into()) > 0);
            assert!(set_all(&mut value, "active", &99.into()) > 0);
            value["own_windows"][0]["size"] = serde_json::json!([1.0, -5.0]);
            value["own_windows"][0]["position"] = serde_json::json!([1.0e30, -1.0e30]);
            let (layout, notice) = read(Some(&serde_json::to_vec(&value).unwrap()));
            assert!(notice.is_none(), "{notice:?}");
            for (_, node) in layout.dock.iter_all_nodes() {
                if let egui_dock::Node::Horizontal(split) | egui_dock::Node::Vertical(split) = node
                {
                    assert!(
                        (0.05..=0.95).contains(&split.fraction),
                        "{}",
                        split.fraction
                    );
                }
                if let Some(leaf) = node.get_leaf() {
                    assert!(leaf.active.0 < leaf.tabs.len());
                }
            }
            let window = &layout.own_windows[0];
            assert!(window.size.x >= crate::PANEL_MIN_SIZE.x);
            assert!(window.size.y >= crate::PANEL_MIN_SIZE.y);
            let position = window.position.unwrap();
            assert!(position.x.abs() <= 100_000.0 && position.y.abs() <= 100_000.0);
        }
    }

    #[test]
    fn empty_dock_is_stored_and_restored() {
        let mut dock = first_start(false);
        for panel in Panel::ALL {
            if let Some(path) = dock.find_tab(&panel) {
                dock.remove_tab(path);
            }
        }
        let bytes = to_bytes(&dock, &[], None);
        let (layout, notice) = read(Some(&bytes));
        assert!(notice.is_none(), "{notice:?}");
        assert!(sorted_tabs(&layout.dock).is_empty());
        assert!(
            layout
                .dock
                .main_surface()
                .find_tab(&Panel::PatchList)
                .is_none()
        );
    }
}
