//! The live controls panel (FR-013): the selected fixtures. It changes no value until the
//! engine exists (DMX-15).

use crate::session::Session;

/// Draws the selected fixtures with name and address.
pub(super) fn show(ui: &mut egui::Ui, session: &Session) {
    let Some(venue) = session.venue() else {
        super::no_venue(ui);
        return;
    };
    ui.weak("Live control follows with the engine (DMX-15).");
    let selected: Vec<_> = venue
        .parts()
        .fixtures
        .iter()
        .filter(|f| session.selection().contains(&f.id))
        .collect();
    if selected.is_empty() {
        super::message(ui, "Select fixtures in the patch list.");
        return;
    }
    for fixture in selected {
        ui.label(format!(
            "{} at {}/{}",
            fixture.name, fixture.address.universe, fixture.address.channel
        ));
    }
}
