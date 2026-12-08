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
    /// key first (R-7).
    pub fn show(&mut self, ui: &mut egui::Ui);
    /// The layout file to write (`layout.json`, data-model.md).
    pub fn layout_bytes(&self) -> Vec<u8>;
    /// `settings.json` to write after the operator changed a setting, once (FR-020).
    pub fn take_settings_bytes(&mut self) -> Option<Vec<u8>>;
    /// True when the app may close now; false while the save question is open (FR-012).
    pub fn may_close(&mut self) -> bool;
    /// Read access for the engine (DMX-15).
    pub fn controls(&self) -> &Controls;
    /// For tests only (`#[doc(hidden)]`): the dock, to dock, stack and float panels the way a
    /// drag does.
    pub fn dock_mut(&mut self) -> &mut egui_dock::DockState<Panel>;
}

pub trait Dialogs {
    /// The system folder dialog; `None` when the operator cancels.
    fn pick_folder(&mut self, purpose: FolderPurpose) -> Option<PathBuf>;
}

pub enum FolderPurpose { Open, SaveAs }

pub struct Stored<'a> { pub layout: Option<&'a [u8]>, pub settings: Option<&'a [u8]> }

pub struct Controls { pub blackout: bool, pub zone_protection: bool }
```

- No function panics on any input; a broken layout, a refused venue and a failed save are shown
  in the app, never returned as a panic.
- `crates/ui` depends on `egui`, `egui_dock`, `venue`, `serde`, `serde_json` and `thiserror`;
  not on `eframe`, `rfd`, an output crate, a safety crate, `serialport` or `serial2` (FR-018).

## `apps/studio`

- `cargo run -p studio` starts the desktop host.
- Start order: settings folder (created if missing) → single-instance claim (R-5) → read
  `layout.json` and `settings.json` → eframe with glow, `with_decorations(false)`, minimum inner size 640 × 400,
  `persist_window`, `persistence_path` = the settings folder; `StudioUi::new` reopens the last
  venue.
- A second start while the first runs: writes `studio.wake`, prints one line ("DMX Studio is
  already running"), exits with code 0.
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
| `studio.wake` | a second start | empty; its time stamp is the request |

No file holds personal data or a secret; `last_venue` is a folder path the operator chose.

## `layout.json`, format version 1 (shortened)

```json
{
  "format_version": 1,
  "dock": { "…": "egui_dock DockState<Panel>, in its own serde form" },
  "own_windows": [
    { "panel": "problems", "size": [480.0, 320.0], "position": [2100.0, 140.0] }
  ],
  "last_venue": "C:\\Users\\operator\\AppData\\Roaming\\DMX Studio\\venues\\papa-kamer"
}
```

The `dock` value is egui_dock's own serde form, with panels written as their names; an egui_dock
upgrade that changes the form is a new `format_version`.
