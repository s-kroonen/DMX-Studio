//! The fixture properties (FR-010).

use std::collections::BTreeMap;

use venue::{Fixture, Id, Item, Level};

use crate::session::Session;

/// The text typed into the fields of one fixture, kept while it does not parse or while the
/// field has the focus.
#[derive(Debug, Default)]
pub(crate) struct Form {
    fixture: Option<Id>,
    texts: BTreeMap<&'static str, String>,
}

/// A number field: key, label, how the value is read and how a parsed value is set.
type NumberField = (
    &'static str,
    &'static str,
    fn(&Fixture) -> f64,
    fn(&mut Fixture, f64),
);

/// The number fields.
const NUMBERS: [NumberField; 8] = [
    (
        "x",
        "Position x (m)",
        |f| f.position.x,
        |f, v| f.position.x = v,
    ),
    (
        "y",
        "Position y (m)",
        |f| f.position.y,
        |f, v| f.position.y = v,
    ),
    (
        "z",
        "Position z (m)",
        |f| f.position.z,
        |f, v| f.position.z = v,
    ),
    (
        "yaw",
        "Yaw (°)",
        |f| f.orientation.yaw_deg,
        |f, v| {
            f.orientation.yaw_deg = v;
        },
    ),
    (
        "pitch",
        "Pitch (°)",
        |f| f.orientation.pitch_deg,
        |f, v| {
            f.orientation.pitch_deg = v;
        },
    ),
    (
        "roll",
        "Roll (°)",
        |f| f.orientation.roll_deg,
        |f, v| {
            f.orientation.roll_deg = v;
        },
    ),
    (
        "pan_offset",
        "Pan offset (°)",
        |f| f.pan_offset_deg,
        |f, v| {
            f.pan_offset_deg = v;
        },
    ),
    (
        "tilt_offset",
        "Tilt offset (°)",
        |f| f.tilt_offset_deg,
        |f, v| {
            f.tilt_offset_deg = v;
        },
    ),
];

/// Draws the first selected fixture with every field of data-model.md "Fixture edits", its
/// group check boxes and its problems, and the buttons to add and remove a fixture.
pub(super) fn show(ui: &mut egui::Ui, session: &mut Session, form: &mut Form) {
    let Some(venue) = session.venue() else {
        super::no_venue(ui);
        return;
    };
    let parts = venue.parts();
    let has_profiles = !parts.profiles.is_empty();
    let selected = session.selection().first().cloned();
    let fixture = selected
        .as_ref()
        .and_then(|id| parts.fixtures.iter().find(|f| f.id == *id))
        .cloned();
    let profiles: Vec<(Id, String)> = parts
        .profiles
        .iter()
        .map(|p| (p.id.clone(), p.name.clone()))
        .collect();
    let groups: Vec<(Id, String, bool)> = parts
        .groups
        .iter()
        .map(|g| {
            let member = selected.as_ref().is_some_and(|s| g.fixtures.contains(s));
            (g.id.clone(), g.name.clone(), member)
        })
        .collect();
    let problems: Vec<(Level, String)> = session
        .problems()
        .filter(|p| {
            selected
                .as_ref()
                .is_some_and(|s| p.item == Item::Fixture(s.clone()))
        })
        .map(|p| (p.level, p.reason.clone()))
        .collect();
    if form.fixture != selected {
        form.texts.clear();
        form.fixture.clone_from(&selected);
    }

    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(has_profiles, egui::Button::new("Add fixture"))
            .clicked()
        {
            session.add_fixture();
        }
        if ui
            .add_enabled(fixture.is_some(), egui::Button::new("Remove fixture"))
            .clicked()
        {
            session.remove_selected();
        }
    });
    let Some(fixture) = fixture else {
        ui.label("Select a fixture in the patch list.");
        return;
    };
    let id = fixture.id.clone();

    let current = profiles
        .iter()
        .find(|(p, _)| *p == fixture.profile)
        .map_or(fixture.profile.as_str(), |(_, name)| name.as_str());
    let mut chosen = None;
    // One row per field: the labels at the width of the longest, the field over the rest.
    let label_width = ["Fixture profile", "Name", "Universe", "Channel"]
        .into_iter()
        .chain(NUMBERS.iter().map(|n| n.1))
        .map(|text| text_width(ui, text))
        .fold(0.0, f32::max);
    row(ui, label_width, |ui| {
        let label = label_cell(ui, "Fixture profile", label_width);
        let combo = egui::ComboBox::from_id_salt("fixture_profile")
            .selected_text(current)
            // A long profile name is cut, not a reason for a wider list.
            .truncate()
            .width(field_width(ui))
            .show_ui(ui, |ui| {
                for (profile, name) in &profiles {
                    if ui
                        .selectable_label(*profile == fixture.profile, name)
                        .clicked()
                    {
                        chosen = Some(profile.clone());
                    }
                }
            });
        let _ = combo.response.labelled_by(label);
    });
    let mut field = Field {
        session: &mut *session,
        form: &mut *form,
        fixture: &id,
        label_width,
    };
    field.text(
        ui,
        "name",
        "Name",
        fixture.name.clone(),
        |text| Ok(text.to_owned()),
        |f, v| f.name = v,
    );
    field.text(
        ui,
        "universe",
        "Universe",
        fixture.address.universe.to_string(),
        whole_number,
        |f, v| f.address.universe = v,
    );
    field.text(
        ui,
        "channel",
        "Channel",
        fixture.address.channel.to_string(),
        whole_number,
        |f, v| f.address.channel = v,
    );
    for (key, label, value, set) in NUMBERS {
        field.text(ui, key, label, value(&fixture).to_string(), number, set);
    }
    if let Some(profile) = chosen {
        session.edit(|parts| {
            if let Some(f) = find(&mut parts.fixtures, &id) {
                f.profile = profile;
            }
        });
    }

    let mut invert_pan = fixture.invert_pan;
    let mut invert_tilt = fixture.invert_tilt;
    let pan = ui.checkbox(&mut invert_pan, "Invert pan").changed();
    let tilt = ui.checkbox(&mut invert_tilt, "Invert tilt").changed();
    if pan || tilt {
        session.edit(|parts| {
            if let Some(f) = find(&mut parts.fixtures, &id) {
                f.invert_pan = invert_pan;
                f.invert_tilt = invert_tilt;
            }
        });
    }

    if !groups.is_empty() {
        ui.separator();
    }
    for (group, name, member) in groups {
        let mut now = member;
        if ui.checkbox(&mut now, format!("Member of {name}")).changed() {
            session.edit(|parts| {
                if let Some(g) = parts.groups.iter_mut().find(|g| g.id == group) {
                    if now {
                        g.fixtures.push(id.clone());
                    } else {
                        g.fixtures.retain(|m| *m != id);
                    }
                }
            });
        }
    }

    if !problems.is_empty() {
        ui.separator();
    }
    for (level, reason) in problems {
        let (text, color) = match level {
            Level::Error => ("Error", ui.visuals().error_fg_color),
            Level::Warning => ("Warning", ui.visuals().warn_fg_color),
        };
        ui.colored_label(color, format!("{text}: {reason}"));
    }
}

/// One text field of a fixture in the grid: label, field and the error of a value that does
/// not parse.
struct Field<'a> {
    session: &'a mut Session,
    form: &'a mut Form,
    fixture: &'a Id,
    label_width: f32,
}

impl Field<'_> {
    fn text<T>(
        &mut self,
        ui: &mut egui::Ui,
        key: &'static str,
        label: &str,
        current: String,
        parse: impl Fn(&str) -> Result<T, String>,
        set: impl FnOnce(&mut Fixture, T),
    ) {
        let mut text = self.form.texts.get(key).cloned().unwrap_or(current);
        let error = self.session.field_error(key).map(str::to_owned);
        let response = row(ui, self.label_width, |ui| {
            let label_id = label_cell(ui, label, self.label_width);
            let width = field_width(ui);
            ui.vertical(|ui| {
                let response = ui
                    .add(egui::TextEdit::singleline(&mut text).desired_width(width))
                    .labelled_by(label_id);
                if let Some(error) = &error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                response
            })
            .inner
        });
        if response.changed() {
            match parse(text.trim()) {
                Ok(value) => {
                    self.session.set_field_error(key, None);
                    let fixture = self.fixture;
                    self.session.edit(|parts| {
                        if let Some(f) = find(&mut parts.fixtures, fixture) {
                            set(f, value);
                        }
                    });
                }
                Err(error) => self
                    .session
                    .set_field_error(key, Some(format!("{label}: {error}"))),
            }
            self.form.texts.insert(key, text);
        } else if !response.has_focus() && self.session.field_error(key).is_none() {
            self.form.texts.remove(key);
        }
    }
}

/// The width of a field: the rest of its row, less the field's own margin, which egui draws
/// outside the width it is given.
fn field_width(ui: &egui::Ui) -> f32 {
    (ui.available_width() - 2.0 * FIELD_MARGIN).max(0.0)
}

/// The margin egui draws on each side of a text field.
const FIELD_MARGIN: f32 = 4.0;

/// A row of a label and its field: side by side when the field gets at least
/// [`FIELD_WIDTH_MIN`], else the label above the field.
fn row<R>(ui: &mut egui::Ui, label_width: f32, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let side_by_side =
        ui.available_width() >= label_width + ui.spacing().item_spacing.x + FIELD_WIDTH_MIN;
    if side_by_side {
        ui.horizontal(content).inner
    } else {
        ui.vertical(content).inner
    }
}

/// A label of `width`, so the fields of every row start at one line; gives the label's id.
fn label_cell(ui: &mut egui::Ui, text: &str, width: f32) -> egui::Id {
    let height = ui.spacing().interact_size.y;
    ui.add_sized(
        [width, height],
        egui::Label::new(text).wrap_mode(egui::TextWrapMode::Extend),
    )
    .id
}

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

/// The narrowest a field gets beside its label; a narrower panel puts the label above it.
const FIELD_WIDTH_MIN: f32 = 80.0;

fn find<'a>(fixtures: &'a mut [Fixture], id: &Id) -> Option<&'a mut Fixture> {
    fixtures.iter_mut().find(|f| f.id == *id)
}

fn whole_number(text: &str) -> Result<u16, String> {
    text.parse()
        .map_err(|_| "a whole number from 0 to 65535".to_owned())
}

fn number(text: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| "a number, such as 1.5".to_owned())
}
