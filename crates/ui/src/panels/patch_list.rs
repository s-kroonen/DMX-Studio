//! The patch list (FR-009).

use venue::Id;

use crate::session::Session;

/// Draws every fixture with its name, profile, address, groups and the no-output mark. A click
/// selects a fixture; Ctrl-click (Cmd on a Mac) adds or removes it.
pub(super) fn show(ui: &mut egui::Ui, session: &mut Session) {
    let Some(venue) = session.venue() else {
        super::no_venue(ui);
        return;
    };
    let parts = venue.parts();
    let mut clicked: Option<(Id, bool)> = None;
    egui::Grid::new("patch_list")
        .striped(true)
        .num_columns(5)
        .show(ui, |ui| {
            for header in ["Fixture", "Profile", "Address", "Groups", "Output"] {
                ui.strong(header);
            }
            ui.end_row();
            for fixture in &parts.fixtures {
                let selected = session.selection().contains(&fixture.id);
                if ui.selectable_label(selected, &fixture.name).clicked() {
                    let add = ui.input(|input| input.modifiers.command);
                    clicked = Some((fixture.id.clone(), add));
                }
                let profile = parts
                    .profiles
                    .iter()
                    .find(|p| p.id == fixture.profile)
                    .map_or(fixture.profile.as_str(), |p| p.name.as_str());
                ui.label(profile);
                ui.label(format!(
                    "{}/{}",
                    fixture.address.universe, fixture.address.channel
                ));
                let groups: Vec<&str> = parts
                    .groups
                    .iter()
                    .filter(|g| g.fixtures.contains(&fixture.id))
                    .map(|g| g.name.as_str())
                    .collect();
                ui.label(groups.join(", "));
                if venue.has_output(&fixture.id) {
                    ui.label("");
                } else {
                    ui.colored_label(ui.visuals().warn_fg_color, "No output");
                }
                ui.end_row();
            }
        });
    if let Some((fixture, add)) = clicked {
        let mut selection = session.selection().to_vec();
        if !add {
            selection.clear();
            selection.push(fixture);
        } else if let Some(at) = selection.iter().position(|s| *s == fixture) {
            selection.remove(at);
        } else {
            selection.push(fixture);
        }
        session.select(selection);
    }
}
