//! The menus in the top bar: View (panels).

use crate::dock::Panel;

/// Draws the menu bar. Returns the panel the operator picked in the View menu; `open` lists the
/// panels that are open, docked or in an own window.
pub fn show(ui: &mut egui::Ui, open: &[Panel]) -> Option<Panel> {
    let mut picked = None;
    egui::Panel::top("top_bar").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("View", |ui| {
                for panel in Panel::ALL {
                    let button = egui::Button::selectable(open.contains(&panel), panel.title());
                    if ui.add(button).clicked() {
                        picked = Some(panel);
                        ui.close();
                    }
                }
            });
        });
    });
    picked
}
