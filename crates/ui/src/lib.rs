//! The desktop workspace of DMX Studio: title bar, safety controls, docked panels and own
//! windows, the stored layout and the open venue (DMX-16, `specs/003-DMX-16-ui-shell`).

mod controls;
mod dock;
mod frame_time;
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
pub use settings::SETTINGS_LIMIT;

/// The system dialogs the workspace asks for; `apps/studio` gives the real ones, tests a fake.
/// A dialog never holds up a frame: [`Dialogs::ask_folder`] opens it and returns at once, and
/// the workspace calls [`Dialogs::folder`] every frame until the answer is there.
pub trait Dialogs {
    /// Opens the system folder dialog and returns at once.
    fn ask_folder(&mut self, purpose: FolderPurpose);
    /// The answer of the folder dialog [`Dialogs::ask_folder`] opened.
    fn folder(&mut self) -> FolderAnswer;
}

/// The answer of a folder dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderAnswer {
    /// The dialog is still open.
    Waiting,
    /// The operator cancelled, or no dialog is open.
    Cancelled,
    /// The folder the operator picked.
    Picked(PathBuf),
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

/// What waits for the answer of the folder dialog.
#[derive(Debug, Clone, Copy)]
enum AfterPick {
    /// Open the folder.
    Open,
    /// Save into the folder, then go on with the step that waited for the save.
    SaveAs(Option<shell::ask::Then>),
}

/// The workspace of one running app.
pub struct StudioUi {
    dock: DockState<Panel>,
    own_windows: Vec<OwnWindow>,
    last_venue: Option<PathBuf>,
    session: session::Session,
    form: panels::Form,
    controls: Controls,
    settings: settings::Settings,
    settings_changed: bool,
    /// While the operator chooses the blackout key: the last refused key, if any.
    choosing_key: Option<Option<String>>,
    protection_question: bool,
    /// The frame time in the title bar, while switched on (SC-005).
    frame_times: Option<frame_time::FrameTimes>,
    notices: Vec<String>,
    dialogs: Box<dyn Dialogs>,
    question: Option<shell::ask::Then>,
    new_name: Option<String>,
    waiting: Option<AfterPick>,
    close_now: bool,
    close_approved: bool,
    layout_changed: bool,
    focus_own_window: Option<Panel>,
}

impl StudioUi {
    /// Builds the workspace from the stored files; a missing or broken file gives its defaults
    /// with a notice. Opens the last venue of the layout; a missing or refused folder gives no
    /// venue and a notice naming it (FR-008).
    pub fn new(stored: Stored<'_>, dialogs: Box<dyn Dialogs>) -> Self {
        let (layout, notice) = layout::read(stored.layout);
        let (settings, settings_notice) = settings::read(stored.settings);
        let mut studio = Self {
            dock: layout.dock,
            own_windows: layout.own_windows,
            last_venue: None,
            session: session::Session::default(),
            form: panels::Form::default(),
            controls: Controls::default(),
            settings,
            settings_changed: false,
            choosing_key: None,
            protection_question: false,
            frame_times: None,
            notices: notice.into_iter().chain(settings_notice).collect(),
            dialogs,
            question: None,
            new_name: None,
            waiting: None,
            close_now: false,
            close_approved: false,
            layout_changed: false,
            focus_own_window: None,
        };
        if let Some(folder) = layout.last_venue {
            // A missing folder stays the last venue: a drive that is not plugged in comes back.
            if !studio.open_venue(&folder) {
                studio.last_venue = Some(folder);
            }
            studio.layout_changed = false;
        }
        studio.notices.extend(studio.session.take_notices());
        studio
    }

    /// Draws one frame of the main window and every own window.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        // The blackout key first, before any panel or field sees it (R-7).
        if take_blackout_key(ui, self.settings.blackout_key) {
            self.controls.blackout = true;
        }
        self.title_bar(ui);
        self.menu_and_top_bar(ui);
        self.poll_dialog(ui.ctx());
        self.ask(ui.ctx());
        self.show_notice(ui);

        let mut requests = dock::DockRequests::default();
        egui::CentralPanel::default().show(ui, |ui| {
            // Floating panels stay inside the dock area, so none covers the top bar (FR-014).
            let bounds = ui.max_rect();
            DockArea::new(&mut self.dock)
                .show_leaf_collapse_buttons(false)
                .window_bounds(bounds)
                .show_inside(
                    ui,
                    &mut dock::PanelViewer {
                        requests: &mut requests,
                        panels: panels::Context {
                            session: &mut self.session,
                            form: &mut self.form,
                        },
                    },
                );
        });
        if dock::keep_min_sizes(&mut self.dock) {
            ui.ctx().request_repaint();
        }
        for panel in requests.to_own_window {
            self.move_to_own_window(panel);
        }
        let blackout_key = self.settings.blackout_key;
        let closed = own_windows::show(ui.ctx(), &mut self.own_windows, &mut |ui, panel| {
            // An own window has its own keyboard input.
            if take_blackout_key(ui, blackout_key) {
                self.controls.blackout = true;
            }
            panels::show(
                ui,
                panel,
                &mut panels::Context {
                    session: &mut self.session,
                    form: &mut self.form,
                },
            );
        });
        for panel in closed {
            self.dock_again(panel);
        }
        if let Some(panel) = self.focus_own_window.take()
            && let Some(window) = self.own_windows.iter().find(|window| window.panel == panel)
        {
            own_windows::focus(ui.ctx(), window);
        }
        self.notices.extend(self.session.take_notices());
    }

    /// The title bar, with the frame time while it is on, and the close of the main window.
    fn title_bar(&mut self, ui: &mut egui::Ui) {
        let mut title = self.title();
        if let Some(times) = &mut self.frame_times {
            times.record(ui.input(|input| input.unstable_dt));
            title = format!("{title} · {}", times.label());
            // Measure every frame, not only frames after input.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(1));
        }
        if shell::title_bar::show(ui, &title) == shell::title_bar::TitleAction::Close {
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
    }

    /// The menu bar and the top bar with blackout and zone protection.
    fn menu_and_top_bar(&mut self, ui: &mut egui::Ui) {
        let open: Vec<Panel> = Panel::ALL
            .into_iter()
            .filter(|panel| self.is_open(*panel))
            .collect();
        let picked = shell::menu::show(
            ui,
            &open,
            self.session.venue().is_some(),
            self.frame_times.is_some(),
        );
        if picked.frame_time {
            self.frame_times = match self.frame_times {
                Some(_) => None,
                None => Some(frame_time::FrameTimes::default()),
            };
        }
        if let Some(panel) = picked.panel {
            self.open_panel(panel);
        }
        if let Some(action) = picked.file {
            self.file_action(action);
        }
        if picked.blackout_key {
            self.choosing_key = Some(None);
        }
        let key = self.settings.blackout_key.label();
        match shell::top_bar::show(ui, &self.controls, &key) {
            Some(shell::top_bar::Action::Blackout(on)) => self.controls.blackout = on,
            Some(shell::top_bar::Action::ProtectionOn) => self.controls.zone_protection = true,
            Some(shell::top_bar::Action::AskProtectionOff) => self.protection_question = true,
            None => {}
        }
    }

    /// The text of the title bar: the app, the venue and the changed mark (FR-012).
    fn title(&self) -> String {
        match self.session.venue() {
            Some(venue) if self.session.changed() => {
                format!("DMX Studio - {} (changed)", venue.parts().name)
            }
            Some(venue) => format!("DMX Studio - {}", venue.parts().name),
            None => "DMX Studio".to_owned(),
        }
    }

    fn file_action(&mut self, action: shell::menu::FileAction) {
        use shell::ask::Then;
        use shell::menu::FileAction;
        match action {
            FileAction::New => self.after_asking(Then::New),
            FileAction::Open => self.after_asking(Then::Open),
            FileAction::Save => self.save(None),
            FileAction::SaveAs => self.ask_save_folder(None),
        }
    }

    /// Goes on with `then`, after the save question when the venue changed (FR-012).
    fn after_asking(&mut self, then: shell::ask::Then) {
        if self.session.changed() {
            self.question = Some(then);
        } else {
            self.go_on(then);
        }
    }

    fn go_on(&mut self, then: shell::ask::Then) {
        use shell::ask::Then;
        match then {
            Then::Close => {
                self.close_approved = true;
                self.close_now = true;
            }
            Then::Open => {
                self.dialogs.ask_folder(FolderPurpose::Open);
                self.waiting = Some(AfterPick::Open);
            }
            Then::New => self.new_name = Some(String::new()),
        }
    }

    /// Draws the open question, if any, and acts on the answer.
    fn ask(&mut self, ctx: &egui::Context) {
        use shell::ask::{Answer, NewVenue};
        if self.protection_question {
            if let Some(off) = shell::ask::protection_off(ctx) {
                self.protection_question = false;
                if off {
                    self.controls.zone_protection = false;
                }
            }
        } else if self.choosing_key.is_some() {
            self.choose_key(ctx);
        } else if let Some(then) = self.question {
            let name = self
                .session
                .venue()
                .map_or_else(String::new, |v| v.parts().name.clone());
            match shell::ask::save_question(ctx, &name) {
                Some(Answer::Save) => {
                    self.question = None;
                    self.save(Some(then));
                }
                Some(Answer::Discard) => {
                    self.question = None;
                    self.go_on(then);
                }
                Some(Answer::Cancel) => self.question = None,
                None => {}
            }
        } else if let Some(name) = &mut self.new_name {
            match shell::ask::new_venue(ctx, name) {
                NewVenue::Create(name) => {
                    self.new_name = None;
                    if let Some(id) = venue::Id::clean(&name) {
                        self.session.new_venue(id, name);
                    }
                }
                NewVenue::Cancel => self.new_name = None,
                NewVenue::Typing => {}
            }
        }
    }

    /// Takes the next key press as the blackout key; a key typing needs is refused (FR-020).
    fn choose_key(&mut self, ctx: &egui::Context) {
        let press = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } => Some(settings::BlackoutKey::from_press(*key, *modifiers)),
                _ => None,
            })
        });
        if let Some(key) = press {
            if key.is_typing() {
                self.choosing_key = Some(Some(key.label()));
            } else {
                self.settings.blackout_key = key;
                self.settings_changed = true;
                self.choosing_key = None;
                return;
            }
        }
        let current = self.settings.blackout_key.label();
        let refused = self.choosing_key.clone().flatten();
        if shell::ask::blackout_key(ctx, &current, refused.as_deref()) {
            self.choosing_key = None;
        }
    }

    /// Opens a venue folder; a venue with problems opens the problems list (FR-004). The
    /// result says whether it opened.
    fn open_venue(&mut self, folder: &std::path::Path) -> bool {
        if !self.session.open(folder) {
            return false;
        }
        self.last_venue = Some(folder.to_owned());
        self.layout_changed = true;
        if self.session.problems().next().is_some() && !self.is_open(Panel::Problems) {
            self.open_panel(Panel::Problems);
        }
        true
    }

    /// Saves into the venue's folder, or asks for one when it has none; goes on with `then` after
    /// a save.
    fn save(&mut self, then: Option<shell::ask::Then>) {
        match self.session.folder().map(std::path::Path::to_path_buf) {
            Some(folder) => {
                if self.session.save_to(&folder)
                    && let Some(then) = then
                {
                    self.go_on(then);
                }
            }
            None => self.ask_save_folder(then),
        }
    }

    /// Opens the folder dialog for Save as.
    fn ask_save_folder(&mut self, then: Option<shell::ask::Then>) {
        if self.session.venue().is_some() {
            self.dialogs.ask_folder(FolderPurpose::SaveAs);
            self.waiting = Some(AfterPick::SaveAs(then));
        }
    }

    /// Saves into `<place>/<venue identifier>`. The result says whether it saved.
    fn save_into(&mut self, place: &std::path::Path) -> bool {
        let Some(id) = self.session.venue().map(|v| v.parts().id.clone()) else {
            return false;
        };
        let folder = place.join(id.as_str());
        if !self.session.save_to(&folder) {
            return false;
        }
        self.last_venue = Some(folder);
        self.layout_changed = true;
        true
    }

    /// While a folder dialog is open: a line that says so, a look for the answer every 100 ms,
    /// and the step that waits for it once it is there. The frames go on meanwhile.
    fn poll_dialog(&mut self, ctx: &egui::Context) {
        let Some(after) = self.waiting else {
            return;
        };
        match self.dialogs.folder() {
            FolderAnswer::Waiting => {
                shell::ask::waiting_for_dialog(ctx);
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            FolderAnswer::Cancelled => self.waiting = None,
            FolderAnswer::Picked(folder) => {
                self.waiting = None;
                match after {
                    AfterPick::Open => {
                        self.open_venue(&folder);
                    }
                    AfterPick::SaveAs(then) => {
                        if self.save_into(&folder)
                            && let Some(then) = then
                        {
                            self.go_on(then);
                        }
                    }
                }
            }
        }
    }

    /// The notices, a line each under the top bar, until the operator dismisses them.
    fn show_notice(&mut self, ui: &mut egui::Ui) {
        if self.notices.is_empty() {
            return;
        }
        let mut dismiss = None;
        egui::Panel::top("notice").show(ui, |ui| {
            for (at, notice) in self.notices.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(notice.as_str());
                    if ui.button("Dismiss notice").clicked() {
                        dismiss = Some(at);
                    }
                });
            }
        });
        if let Some(at) = dismiss {
            self.notices.remove(at);
        }
    }

    /// True when the app may close at once. A changed venue opens the save question and gives
    /// false until the operator saved or discarded (FR-012).
    pub fn may_close(&mut self) -> bool {
        if self.close_approved || !self.session.changed() {
            return true;
        }
        self.question = Some(shell::ask::Then::Close);
        false
    }

    /// `settings.json` to write after the operator changed a setting, once (FR-020).
    pub fn take_settings_bytes(&mut self) -> Option<Vec<u8>> {
        std::mem::take(&mut self.settings_changed).then(|| settings::to_bytes(&self.settings))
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

    /// For tests only: selects every fixture of the open venue, as a Ctrl-click on each does.
    #[doc(hidden)]
    pub fn select_every_fixture(&mut self) {
        let every = self
            .session
            .venue()
            .map(|venue| {
                venue
                    .parts()
                    .fixtures
                    .iter()
                    .map(|f| f.id.clone())
                    .collect()
            })
            .unwrap_or_default();
        self.session.select(every);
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

/// Takes the blackout key's presses out of this frame's input, so no panel, field or dialog sees
/// them; true when there was one. Ctrl (or Cmd) and Alt must match the key; Shift must be held
/// when the key has it.
fn take_blackout_key(ui: &egui::Ui, key: settings::BlackoutKey) -> bool {
    ui.input_mut(|input| {
        let before = input.events.len();
        input.events.retain(|event| {
            !matches!(event, egui::Event::Key { key: pressed, pressed: true, modifiers, .. }
                if *pressed == key.key
                    && (modifiers.ctrl || modifiers.command) == key.ctrl
                    && modifiers.alt == key.alt
                    && (modifiers.shift || !key.shift))
        });
        input.events.len() != before
    })
}
