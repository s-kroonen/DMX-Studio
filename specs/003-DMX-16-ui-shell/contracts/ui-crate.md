# Contract: `ui` crate, `studio` app and the settings folder (DMX-16)

## Public API of `crates/ui`

```rust
pub struct StudioUi { /* session, dock state, own windows, notices */ }

impl StudioUi {
    /// Builds the workspace from the stored files; a missing or broken file gives its
    /// defaults (first-start layout, Escape) with a notice. Opens the last venue of the layout;
    /// a missing or refused folder gives no venue and a notice naming it (FR-008).
    pub fn new(stored: Stored<'_>, dialogs: Box<dyn Dialogs>) -> StudioUi;
    /// Draws one frame of every viewport into the root `Ui` eframe gives; takes the blackout
    /// key first (R-7), in the main window and in every own window.
    pub fn show(&mut self, ui: &mut egui::Ui);
    /// The layout file to write (`layout.json`, data-model.md).
    pub fn layout_bytes(&self) -> Vec<u8>;
    /// `settings.json` to write after the operator changed a setting, once (FR-020).
    pub fn take_settings_bytes(&mut self) -> Option<Vec<u8>>;
    /// True when the app may close at once. With a changed venue it opens the save question and
    /// gives false, until the operator saved or discarded (FR-012).
    pub fn may_close(&mut self) -> bool;
    /// Read access for the engine (DMX-15).
    pub fn controls(&self) -> &Controls;
    /// `layout.json` to write after a panel moved into or out of an own window, once.
    pub fn take_layout_bytes(&mut self) -> Option<Vec<u8>>;
    /// Opens a closed panel in its first-start place; brings an open one to the front (FR-007).
    pub fn open_panel(&mut self, panel: Panel);
    /// The panels in own windows.
    pub fn own_windows(&self) -> &[OwnWindow];
    /// Takes a docked panel into an own window (FR-003); the tab menu and the tests use it.
    pub fn move_to_own_window(&mut self, panel: Panel);
    /// For tests only (`#[doc(hidden)]`): the dock, to dock, stack and float panels the way a
    /// drag does.
    pub fn dock_mut(&mut self) -> &mut egui_dock::DockState<Panel>;
}

pub enum Panel { PatchList, FixtureProperties, LiveControls, Problems }

impl Panel {
    pub const ALL: [Panel; 4];
    /// The title on its tab and in the View menu.
    pub fn title(self) -> &'static str;
    /// The name in `layout.json` (`patch_list`, ...).
    pub fn name(self) -> &'static str;
    pub fn from_name(name: &str) -> Option<Panel>;
}

/// The smallest a tab group or own window gets where the window allows (240 × 160).
pub const PANEL_MIN_SIZE: egui::Vec2;

/// A panel in its own system window.
pub struct OwnWindow {
    pub panel: Panel,
    /// Inner size in points.
    pub size: egui::Vec2,
    /// Outer position in points; `None` where the system places windows (Wayland).
    pub position: Option<egui::Pos2>,
}

/// The largest `layout.json` the app reads (1 MiB); `apps/studio` reads one byte more at most.
pub const LAYOUT_LIMIT: usize;

/// The largest `settings.json` the app reads (64 KiB); `apps/studio` reads one byte more at most.
pub const SETTINGS_LIMIT: usize;

/// A dialog never holds up a frame: `ask_folder` returns at once, `folder` is called every frame.
pub trait Dialogs {
    /// Opens the system folder dialog and returns at once.
    fn ask_folder(&mut self, purpose: FolderPurpose);
    /// The answer of the folder dialog `ask_folder` opened.
    fn folder(&mut self) -> FolderAnswer;
}

pub enum FolderAnswer { Waiting, Cancelled, Picked(PathBuf) }

pub enum FolderPurpose { Open, SaveAs }

pub struct Stored<'a> { pub layout: Option<&'a [u8]>, pub settings: Option<&'a [u8]> }

pub struct Controls { pub blackout: bool, pub zone_protection: bool }
```

- No function panics on any input; a broken layout, a refused venue and a failed save are shown
  in the app, never returned as a panic.
- `crates/ui` depends on `egui`, `egui_dock`, `venue`, `serde`, `serde_json` and `thiserror`
  (`thiserror` not used yet: the settings give a notice text, not an error type); not on `eframe`, `rfd`, an output crate, a
  safety crate, `serialport` or `serial2` (FR-018).

## `apps/studio`

- `cargo run -p studio` starts the desktop host.
- Start order: settings folder (created if missing) → single-instance claim (R-5) → read
  `layout.json` and `settings.json` → eframe with glow, `with_decorations(false)`, minimum inner size 640 × 400,
  `persist_window`, `persistence_path` = `app.ron` in the settings folder (eframe 0.38 opens
  the value as the file); `StudioUi::new` reopens the last venue.
- `Dialogs` in `apps/studio/src/dialogs.rs` runs rfd's folder dialog on a thread of its own and
  hands the answer over a channel; the desktop portal on Linux waits for the answer, which on
  the drawing thread stopped the app.
- A second start while the first runs: writes `studio.wake`, prints one line ("DMX Studio is
  already running"), exits with code 0. The first app reads `studio.wake` every 250 ms on a
  thread of its own and sends `ViewportCommand::Focus`.
- "Show frame time" in the View menu adds the mean time of the last 30 frames to the title
  ("16.7 ms, 60 fps") and redraws every frame while it is on (SC-005).
- The app opens no network connection and listens on no port (FR-017).

## Settings folder

| System | Folder |
|---|---|
| Windows | `%APPDATA%\DMX Studio` |
| Linux | `$XDG_CONFIG_HOME/dmx-studio`, else `~/.config/dmx-studio` |

| File | Written by | Content |
|---|---|---|
| `layout.json` | the app | data-model.md "Layout" |
| `settings.json` | the app | data-model.md "Settings": the blackout key |
| `app.ron` | eframe (`persistence`) | main window position, size, maximised |
| `studio.lock` | the app | empty; held locked while the app runs |
| `studio.wake` | a second start | a time stamp and the process id as text; a new text is the request |

No file holds personal data or a secret; `last_venue` is a folder path the operator chose.

## `layout.json`, format version 1 (shortened)

```json
{
  "format_version": 1,
  "dock": {
    "main": {
      "split": {
        "direction": "left_right",
        "fraction": 0.3,
        "first": { "tabs": { "panels": ["patch_list", "problems"], "active": 0 } },
        "second": { "tabs": { "panels": ["live_controls"], "active": 0 } }
      }
    },
    "floating": [
      { "position": [300.0, 200.0], "size": [480.0, 360.0],
        "node": { "tabs": { "panels": ["fixture_properties"], "active": 0 } } }
    ]
  },
  "own_windows": [
    { "panel": "fixture_properties", "size": [480.0, 320.0], "position": [2100.0, 140.0] }
  ],
  "last_venue": "C:\\Users\\operator\\AppData\\Roaming\\DMX Studio\\venues\\papa-kamer"
}
```

The `dock` value is the app's own tree, not egui_dock's serde form: `main` (or `null` with every
docked panel closed) and egui_dock's floating windows, each a node. A node is a tab group
(`tabs`: panel names and the index of the open tab) or a `split` (`left_right` or `top_bottom`;
`fraction` is the share of `first`, kept within 0.05 to 0.95 on load). The app rebuilds the dock
from this tree through egui_dock's own split calls, so a hand-edited file describes only trees
egui_dock builds itself, and an egui_dock upgrade leaves the file format alone.
