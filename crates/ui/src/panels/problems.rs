//! The problems list (FR-011).

use venue::{Item, Level};

use crate::session::Session;

/// Draws every problem of the open venue with its level, item and reason, inside the width of
/// the panel. Selecting a problem of a fixture selects that fixture.
pub(super) fn show(ui: &mut egui::Ui, session: &mut Session) {
    if session.venue().is_none() {
        super::no_venue(ui);
        return;
    }
    let mut picked = None;
    let mut any = false;
    for problem in session.problems() {
        any = true;
        let level = match problem.level {
            Level::Error => "Error",
            Level::Warning => "Warning",
        };
        let selected = match &problem.item {
            Item::Fixture(id) => session.selection().first() == Some(id),
            _ => false,
        };
        let head = format!("{level} · {}", problem.item);
        let text = egui::RichText::new(&head).color(match problem.level {
            Level::Error => ui.visuals().error_fg_color,
            Level::Warning => ui.visuals().warn_fg_color,
        });
        // The level and item on one line to select; the reason wraps under it, whole.
        let row = egui::Button::selectable(selected, text).truncate();
        if ui.add(row).on_hover_text(&head).clicked()
            && let Item::Fixture(id) = &problem.item
        {
            picked = Some(id.clone());
        }
        ui.indent(("reason", &head, &problem.reason), |ui| {
            super::message(ui, problem.reason.as_str());
        });
        ui.add_space(ui.spacing().item_spacing.y);
    }
    if !any {
        super::message(ui, "No problems.");
    }
    if let Some(fixture) = picked {
        session.select(vec![fixture]);
    }
}
