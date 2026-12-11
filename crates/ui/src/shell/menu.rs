//! The menus in the top bar: File (venue) and View (panels, blackout key).

use crate::dock::Panel;

/// A File menu item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileAction {
    /// Start a new venue.
    New,
    /// Open a venue folder.
    Open,
    /// Save the venue into its folder.
    Save,
    /// Save the venue into another folder.
    SaveAs,
}

/// What the operator picked in the menus this frame.
#[derive(Debug, Default)]
pub struct Picked {
    /// A File menu item.
    pub file: Option<FileAction>,
    /// A panel from the View menu.
    pub panel: Option<Panel>,
    /// "Blackout key…" in the View menu.
    pub blackout_key: bool,
    /// "Show frame time" in the View menu: switch it.
    pub frame_time: bool,
}

/// Draws the menu bar; `open` lists the panels that are open, docked or in an own window, and
/// `has_venue` enables the save items, `frame_time` marks "Show frame time".
pub fn show(ui: &mut egui::Ui, open: &[Panel], has_venue: bool, frame_time: bool) -> Picked {
    let mut picked = Picked::default();
    egui::Panel::top("top_bar").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                for (action, label, enabled) in [
                    (FileAction::New, "New venue", true),
                    (FileAction::Open, "Open venue", true),
                    (FileAction::Save, "Save", has_venue),
                    (FileAction::SaveAs, "Save as", has_venue),
                ] {
                    if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                        picked.file = Some(action);
                        ui.close();
                    }
                }
            });
            ui.menu_button("View", |ui| {
                for panel in Panel::ALL {
                    let button = egui::Button::selectable(open.contains(&panel), panel.title());
                    if ui.add(button).clicked() {
                        picked.panel = Some(panel);
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button("Blackout key…").clicked() {
                    picked.blackout_key = true;
                    ui.close();
                }
                let button = egui::Button::selectable(frame_time, "Show frame time");
                if ui.add(button).clicked() {
                    picked.frame_time = true;
                    ui.close();
                }
            });
        });
    });
    picked
}
