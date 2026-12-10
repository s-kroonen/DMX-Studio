//! Blackout and zone protection, always in sight (FR-014, FR-015). Drawn above the dock in the
//! main window, so no arrangement of panels covers it; it wraps onto a second line in a narrow
//! window instead of leaving the window.

use crate::controls::Controls;

/// What the operator did in the top bar this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The blackout button: on when it was off, off when it was on.
    Blackout(bool),
    /// Zone protection on again; no question.
    ProtectionOn,
    /// Zone protection off: asks first.
    AskProtectionOff,
}

/// Draws the top bar; `key` names the blackout key.
pub fn show(ui: &mut egui::Ui, controls: &Controls, key: &str) -> Option<Action> {
    let mut action = None;
    egui::Panel::top("safety_bar").show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let text = egui::RichText::new("Blackout").strong();
            let button = egui::Button::selectable(controls.blackout, text);
            if ui.add(button).clicked() {
                action = Some(Action::Blackout(!controls.blackout));
            }
            if controls.blackout {
                ui.colored_label(ui.visuals().warn_fg_color, "Output dark");
            }
            ui.weak(format!("Key: {key}"));
            ui.separator();
            let mut on = controls.zone_protection;
            if ui.checkbox(&mut on, "Zone protection").changed() {
                action = Some(if on {
                    Action::ProtectionOn
                } else {
                    Action::AskProtectionOff
                });
            }
            if !controls.zone_protection {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    "Zone protection is off: beams may enter every zone.",
                );
            }
        });
    });
    action
}
