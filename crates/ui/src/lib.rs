//! The desktop workspace of DMX Studio: title bar, safety controls, docked panels and own
//! windows, the stored layout and the open venue (DMX-16, `specs/003-DMX-16-ui-shell`).

mod controls;
mod dock;
mod layout;
mod own_windows;
mod panels;
mod session;
mod settings;
mod shell;

use std::path::PathBuf;

use egui_dock::{DockArea, DockState};

pub use controls::Controls;
pub use dock::{PANEL_MIN_SIZE, Panel};
pub use layout::LAYOUT_LIMIT;
pub use own_windows::OwnWindow;

/// The system dialogs the workspace asks for; `apps/studio` gives the real ones, tests a fake.
pub trait Dialogs {
    /// The system folder dialog; `None` when the operator cancels.
    fn pick_folder(&mut self, purpose: FolderPurpose) -> Option<PathBuf>;
}

/// Why a folder is picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderPurpose {
    /// Open a venue folder.
    Open,
    /// Save the venue into another folder.
    SaveAs,
}

/// The files read at start, as bytes; `None` when a file is missing.
#[derive(Debug, Clone, Copy, Default)]
pub struct Stored<'a> {
    /// `layout.json`.
    pub layout: Option<&'a [u8]>,
    /// `settings.json`.
    pub settings: Option<&'a [u8]>,
}

/// The workspace of one running app.
pub struct StudioUi {
    dock: DockState<Panel>,
    own_windows: Vec<OwnWindow>,
    #[allow(dead_code)] // TODO(DMX-16): the session opens it (T025).
    last_venue: Option<PathBuf>,
    controls: Controls,
    notices: Vec<String>,
    #[allow(dead_code)] // TODO(DMX-16): the File menu uses it (T024).
    dialogs: Box<dyn Dialogs>,
    close_now: bool,
    layout_changed: bool,
    focus_own_window: Option<Panel>,
}

impl StudioUi {
    /// Builds the workspace from the stored files; a missing or broken file gives its defaults
    /// with a notice.
    pub fn new(stored: Stored<'_>, dialogs: Box<dyn Dialogs>) -> Self {
        let (layout, notice) = layout::read(stored.layout);
        Self {
            dock: layout.dock,
            own_windows: layout.own_windows,
            last_venue: layout.last_venue,
            controls: Controls::default(),
            notices: notice.into_iter().collect(),
            dialogs,
            close_now: false,
            layout_changed: false,
            focus_own_window: None,
        }
    }

    /// Draws one frame of the main window and every own window.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if shell::title_bar::show(ui, "DMX Studio") == shell::title_bar::TitleAction::Close {
            self.close_now = true;
        }
        if self.close_now || ui.input(|input| input.viewport().close_requested()) {
            if self.may_close() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
            self.close_now = false;
        }

        let open: Vec<Panel> = Panel::ALL
            .into_iter()
            .filter(|panel| self.is_open(*panel))
            .collect();
        if let Some(panel) = shell::menu::show(ui, &open) {
            self.open_panel(panel);
        }
        self.show_notice(ui);

        let mut requests = dock::DockRequests::default();
        egui::CentralPanel::default().show(ui, |ui| {
            DockArea::new(&mut self.dock)
                .show_leaf_collapse_buttons(false)
                .show_inside(
                    ui,
                    &mut dock::PanelViewer {
                        requests: &mut requests,
                    },
                );
        });
        if dock::keep_min_sizes(&mut self.dock) {
            ui.ctx().request_repaint();
        }
        for panel in requests.to_own_window {
            self.move_to_own_window(panel);
        }
        for panel in own_windows::show(ui.ctx(), &mut self.own_windows) {
            self.dock_again(panel);
        }
        if let Some(panel) = self.focus_own_window.take()
            && let Some(window) = self.own_windows.iter().find(|window| window.panel == panel)
        {
            own_windows::focus(ui.ctx(), window);
        }
    }

    /// The first notice, in a line under the top bar, until the operator dismisses it.
    fn show_notice(&mut self, ui: &mut egui::Ui) {
        let Some(notice) = self.notices.first() else {
            return;
        };
        let mut dismiss = false;
        egui::Panel::top("notice").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(notice.as_str());
                dismiss = ui.button("Dismiss notice").clicked();
            });
        });
        if dismiss {
            self.notices.remove(0);
        }
    }

    /// True when the app may close; false while the save question is open (FR-012).
    pub fn may_close(&mut self) -> bool {
        true
    }

    /// Read access for the engine (DMX-15).
    pub fn controls(&self) -> &Controls {
        &self.controls
    }

    /// The panels in own windows.
    pub fn own_windows(&self) -> &[OwnWindow] {
        &self.own_windows
    }

    /// The layout file to write (`layout.json`, data-model.md "Layout").
    pub fn layout_bytes(&self) -> Vec<u8> {
        layout::to_bytes(&self.dock, &self.own_windows, self.last_venue.as_deref())
    }

    /// `layout.json` to write after a panel moved into or out of an own window, once.
    pub fn take_layout_bytes(&mut self) -> Option<Vec<u8>> {
        std::mem::take(&mut self.layout_changed).then(|| self.layout_bytes())
    }

    /// For tests only: the dock, to dock, stack and float panels the way a drag does.
    #[doc(hidden)]
    pub fn dock_mut(&mut self) -> &mut DockState<Panel> {
        &mut self.dock
    }

    /// Opens `panel` (FR-007): a closed panel docks in its first-start place; an open one comes
    /// to the front, in the dock or in its own window.
    pub fn open_panel(&mut self, panel: Panel) {
        if self.own_windows.iter().any(|window| window.panel == panel) {
            self.focus_own_window = Some(panel);
        } else if self.dock.find_tab(&panel).is_some() {
            dock::show_tab(&mut self.dock, panel);
        } else {
            dock::open_in_place(&mut self.dock, panel);
        }
    }

    fn is_open(&self, panel: Panel) -> bool {
        self.dock.find_tab(&panel).is_some()
            || self.own_windows.iter().any(|window| window.panel == panel)
    }

    /// Takes `panel` out of the dock into an own window (FR-003).
    pub fn move_to_own_window(&mut self, panel: Panel) {
        if let Some(path) = self.dock.find_tab(&panel) {
            self.dock.remove_tab(path);
            self.own_windows.push(OwnWindow::new(panel));
            self.layout_changed = true;
        }
    }

    /// Puts `panel` back from its own window into its first-start place in the dock.
    fn dock_again(&mut self, panel: Panel) {
        self.own_windows.retain(|window| window.panel != panel);
        dock::open_in_place(&mut self.dock, panel);
        self.layout_changed = true;
    }
}
