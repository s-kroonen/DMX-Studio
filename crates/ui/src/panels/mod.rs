//! The panels drawn inside the dock and own windows.

mod fixture_properties;
mod live_controls;
mod patch_list;
mod problems;

pub(crate) use fixture_properties::Form;

use crate::dock::Panel;
use crate::session::Session;

/// What the panels read and change.
pub(crate) struct Context<'a> {
    /// The open venue.
    pub session: &'a mut Session,
    /// The typed text of the fixture properties.
    pub form: &'a mut Form,
}

/// The content of a panel, the same docked, floating and in an own window. Every panel is drawn
/// through here, so these rules hold for each one, also for panels to come
/// (`crates/ui/tests/panel_content.rs` checks them for every panel in `Panel::ALL`):
/// - the panel fills the rect it gets and scrolls up and down; nothing scrolls sideways, where
///   egui shows the scroll bar only on hover;
/// - text ends in "…" at the panel's edge unless it asks for more: a message the operator reads
///   whole wraps (`Label::wrap`).
pub(crate) fn show(ui: &mut egui::Ui, panel: Panel, context: &mut Context<'_>) {
    egui::ScrollArea::vertical()
        .id_salt(("panel", panel))
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            content(ui, panel, context);
        });
}

fn content(ui: &mut egui::Ui, panel: Panel, context: &mut Context<'_>) {
    match panel {
        Panel::PatchList => patch_list::show(ui, context.session),
        Panel::FixtureProperties => {
            fixture_properties::show(ui, context.session, context.form);
        }
        Panel::Problems => problems::show(ui, context.session),
        Panel::LiveControls => live_controls::show(ui, context.session),
    }
}

/// A message the operator reads whole: it wraps at the panel's edge.
fn message(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) {
    ui.add(egui::Label::new(text).wrap());
}

/// The width of `text` on one line in the body font, in points.
fn text_width(ui: &egui::Ui, text: &str) -> f32 {
    egui::WidgetText::from(text)
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        )
        .size()
        .x
}

/// The line a panel shows while no venue is open.
fn no_venue(ui: &mut egui::Ui) {
    message(ui, "No venue is open: File, then New venue or Open venue.");
}
