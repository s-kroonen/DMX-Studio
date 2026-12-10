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

/// The content of a panel, the same docked and in an own window.
pub(crate) fn show(ui: &mut egui::Ui, panel: Panel, context: &mut Context<'_>) {
    // Lists scroll both ways: their rows keep one line. Forms scroll up and down only, so
    // their fields end at the panel's edge.
    let scroll = match panel {
        Panel::PatchList | Panel::Problems => egui::ScrollArea::both(),
        Panel::FixtureProperties | Panel::LiveControls => egui::ScrollArea::vertical(),
    };
    scroll
        .id_salt(("panel", panel))
        .auto_shrink(false)
        .show(ui, |ui| match panel {
            Panel::PatchList => patch_list::show(ui, context.session),
            Panel::FixtureProperties => {
                fixture_properties::show(ui, context.session, context.form);
            }
            Panel::Problems => problems::show(ui, context.session),
            Panel::LiveControls => live_controls::show(ui, context.session),
        });
}

/// The line a panel shows while no venue is open.
fn no_venue(ui: &mut egui::Ui) {
    ui.label("No venue is open: File, then New venue or Open venue.");
}
