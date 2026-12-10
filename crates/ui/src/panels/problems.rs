//! The problems list (FR-011).

use venue::{Item, Level};

use crate::session::Session;

/// Draws every problem of the open venue with its level, item and reason. Selecting a problem
/// of a fixture selects that fixture.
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
        let text = egui::RichText::new(format!("{level} · {} · {}", problem.item, problem.reason))
            .color(match problem.level {
                Level::Error => ui.visuals().error_fg_color,
                Level::Warning => ui.visuals().warn_fg_color,
            });
        // One line per problem; a long reason scrolls sideways instead of making a tall row.
        let row = egui::Button::selectable(selected, text).wrap_mode(egui::TextWrapMode::Extend);
        if ui.add(row).clicked()
            && let Item::Fixture(id) = &problem.item
        {
            picked = Some(id.clone());
        }
    }
    if !any {
        ui.label("No problems.");
    }
    if let Some(fixture) = picked {
        session.select(vec![fixture]);
    }
}
