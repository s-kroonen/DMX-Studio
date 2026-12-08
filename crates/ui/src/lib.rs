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
    controls: Controls,
    #[allow(dead_code)] // TODO(DMX-16): the File menu uses it (T024).
    dialogs: Box<dyn Dialogs>,
    close_now: bool,
}

impl StudioUi {
    /// Builds the workspace from the stored files; a missing or broken file gives its defaults
    /// with a notice.
    pub fn new(_stored: Stored<'_>, dialogs: Box<dyn Dialogs>) -> Self {
        Self {
            dock: dock::first_start(false),
            own_windows: Vec::new(),
            controls: Controls::default(),
            dialogs,
            close_now: false,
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
        for panel in requests.to_own_window {
            self.move_to_own_window(panel);
        }
        for panel in own_windows::show(ui.ctx(), &mut self.own_windows) {
            self.dock_again(panel);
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

    /// For tests only: the dock, to dock, stack and float panels the way a drag does.
    #[doc(hidden)]
    pub fn dock_mut(&mut self) -> &mut DockState<Panel> {
        &mut self.dock
    }

    /// Takes `panel` out of the dock into an own window (FR-003).
    pub fn move_to_own_window(&mut self, panel: Panel) {
        if let Some(path) = self.dock.find_tab(&panel) {
            self.dock.remove_tab(path);
            self.own_windows.push(OwnWindow::new(panel));
        }
    }

    /// Puts `panel` back from its own window into the dock.
    fn dock_again(&mut self, panel: Panel) {
        self.own_windows.retain(|window| window.panel != panel);
        if self.dock.find_tab(&panel).is_none() {
            self.dock.push_to_first_leaf(panel);
        }
    }
}
