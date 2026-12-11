//! The patch list (FR-009).

use venue::Id;

use crate::session::Session;

/// The narrowest a name, profile or groups column gets; a narrower panel shows each fixture on
/// two lines.
const COLUMN_MIN: f32 = 64.0;

/// One fixture's texts.
struct Row {
    id: Id,
    name: String,
    profile: String,
    address: String,
    groups: String,
    output: bool,
    selected: bool,
}

/// Draws every fixture with its name, profile, address, groups and the no-output mark, inside
/// the width of the panel: a long text ends in "…" and shows whole on hover; the address and
/// the no-output mark always show whole. A click selects a fixture; Ctrl-click (Cmd on a Mac)
/// adds or removes it.
pub(super) fn show(ui: &mut egui::Ui, session: &mut Session) {
    let Some(rows) = rows(session) else {
        super::no_venue(ui);
        return;
    };
    let widths = Widths::measure(ui, &rows);
    let clicked = match widths.columns(ui.available_width()) {
        Some(columns) => table(ui, &rows, &widths, columns),
        None => stacked(ui, &rows, &widths),
    };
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

fn rows(session: &Session) -> Option<Vec<Row>> {
    let venue = session.venue()?;
    let parts = venue.parts();
    Some(
        parts
            .fixtures
            .iter()
            .map(|fixture| Row {
                id: fixture.id.clone(),
                name: fixture.name.clone(),
                profile: parts
                    .profiles
                    .iter()
                    .find(|p| p.id == fixture.profile)
                    .map_or(fixture.profile.as_str(), |p| p.name.as_str())
                    .to_owned(),
                address: format!("{}/{}", fixture.address.universe, fixture.address.channel),
                groups: parts
                    .groups
                    .iter()
                    .filter(|g| g.fixtures.contains(&fixture.id))
                    .map(|g| g.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                output: venue.has_output(&fixture.id),
                selected: session.selection().contains(&fixture.id),
            })
            .collect(),
    )
}

const HEADERS: [&str; 5] = ["Fixture", "Profile", "Address", "Groups", "Output"];
const NO_OUTPUT: &str = "No output";

/// The widths the texts need, in points.
struct Widths {
    /// Name, profile and groups: these shorten when the panel is narrow.
    natural: [f32; 3],
    address: f32,
    output: f32,
    spacing: f32,
}

impl Widths {
    fn measure(ui: &egui::Ui, rows: &[Row]) -> Self {
        let width = |text: &str| super::text_width(ui, text);
        let widest = |header: &str, cell: &dyn Fn(&Row) -> &str| {
            rows.iter()
                .map(|row| width(cell(row)))
                .fold(width(header), f32::max)
        };
        let button = 2.0 * ui.spacing().button_padding.x;
        Self {
            natural: [
                widest(HEADERS[0], &|row| &row.name) + button,
                widest(HEADERS[1], &|row| &row.profile),
                widest(HEADERS[3], &|row| &row.groups),
            ],
            address: widest(HEADERS[2], &|row| &row.address),
            output: width(HEADERS[4]).max(width(NO_OUTPUT)),
            spacing: ui.spacing().item_spacing.x,
        }
    }

    /// The widths of name, profile and groups in a panel `available` wide; `None` when the
    /// panel is too narrow for one line per fixture.
    fn columns(&self, available: f32) -> Option<[f32; 3]> {
        let rest = available - self.address - self.output - 4.0 * self.spacing;
        (rest >= 3.0 * COLUMN_MIN).then(|| fit(self.natural, rest))
    }
}

/// Shortens the widest of `natural` first until they fit in `available` together.
fn fit(natural: [f32; 3], available: f32) -> [f32; 3] {
    if natural.iter().sum::<f32>() <= available {
        return natural;
    }
    let mut sorted = natural;
    sorted.sort_by(f32::total_cmp);
    let mut left = available;
    let mut cap = 0.0;
    for (at, width) in sorted.iter().enumerate() {
        let sharing = (sorted.len() - at) as f32;
        if width * sharing <= left {
            left -= width;
        } else {
            cap = left / sharing;
            break;
        }
    }
    natural.map(|width| width.min(cap))
}

/// One line per fixture, in columns.
fn table(
    ui: &mut egui::Ui,
    rows: &[Row],
    widths: &Widths,
    columns: [f32; 3],
) -> Option<(Id, bool)> {
    let [name, profile, groups] = columns;
    let cells = [name, profile, widths.address, groups, widths.output];
    ui.horizontal(|ui| {
        for (header, width) in HEADERS.into_iter().zip(cells) {
            cell(ui, width, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(header).strong()).truncate());
            });
        }
    });
    let mut clicked = None;
    for row in rows {
        ui.horizontal(|ui| {
            cell(ui, name, |ui| {
                clicked = clicked.take().or(name_button(ui, row))
            });
            cell(ui, profile, |ui| {
                ui.add(egui::Label::new(&row.profile).truncate());
            });
            cell(ui, widths.address, |ui| {
                ui.label(&row.address);
            });
            cell(ui, groups, |ui| {
                ui.add(egui::Label::new(&row.groups).truncate());
            });
            cell(ui, widths.output, |ui| no_output(ui, row));
        });
    }
    clicked
}

/// Two lines per fixture: name, address and no-output mark; then profile and groups.
fn stacked(ui: &mut egui::Ui, rows: &[Row], widths: &Widths) -> Option<(Id, bool)> {
    let mut clicked = None;
    for row in rows {
        let name =
            (ui.available_width() - widths.address - widths.output - 2.0 * widths.spacing).max(0.0);
        ui.horizontal(|ui| {
            cell(ui, name, |ui| {
                clicked = clicked.take().or(name_button(ui, row))
            });
            cell(ui, widths.address, |ui| {
                ui.label(&row.address);
            });
            cell(ui, widths.output, |ui| no_output(ui, row));
        });
        let detail = if row.groups.is_empty() {
            row.profile.clone()
        } else {
            format!("{} · {}", row.profile, row.groups)
        };
        ui.add(egui::Label::new(egui::RichText::new(detail).weak()).truncate());
        ui.add_space(ui.spacing().item_spacing.y);
    }
    clicked
}

/// A cell `width` wide; what it holds is shortened to fit.
fn cell(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(
        size,
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_width(width);
            add(ui);
        },
    );
}

/// The fixture's name to click; Some when it was clicked, with whether Ctrl (Cmd) was held.
fn name_button(ui: &mut egui::Ui, row: &Row) -> Option<(Id, bool)> {
    let button = egui::Button::selectable(row.selected, &row.name).truncate();
    let response = ui.add(button).on_hover_text(&row.name);
    response.clicked().then(|| {
        let add = ui.input(|input| input.modifiers.command);
        (row.id.clone(), add)
    })
}

fn no_output(ui: &mut egui::Ui, row: &Row) {
    if !row.output {
        ui.colored_label(ui.visuals().warn_fg_color, NO_OUTPUT);
    }
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn columns_that_fit_keep_their_width() {
        assert_eq!(fit([50.0, 100.0, 30.0], 200.0), [50.0, 100.0, 30.0]);
    }

    #[test]
    fn the_widest_column_shortens_first() {
        assert_eq!(fit([50.0, 200.0, 30.0], 180.0), [50.0, 100.0, 30.0]);
    }

    #[test]
    fn every_column_shortens_when_needed() {
        assert_eq!(fit([90.0, 200.0, 120.0], 150.0), [50.0, 50.0, 50.0]);
    }
}
