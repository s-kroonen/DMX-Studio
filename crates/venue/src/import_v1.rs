//! Import of the venue file of DMX Controller v1, format version 1 (research R-7).
//!
//! The v1 file is read leniently as JSON values: every part that does not come across and
//! every value the import has to guess goes into the [`ImportReport`].

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

use crate::folder::Refused;
use crate::profile::{
    Axis, Beam, Channel, DarkValue, Function, Kind, NamedRange, Part, PartKind, Profile,
    ProgramKind, ProgramRange,
};
use crate::{
    Fixture, Group, Id, Orientation, Point2, Point3, RawAddress, Room, Size, Venue, VenueParts,
};

/// One line of the import report: where in the v1 file, and what happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Path in the v1 file, such as `fixture_profiles[3].channels`.
    pub path: String,
    /// What happened.
    pub text: String,
}

/// What the import left out and what it guessed (FR-018).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Parts of the v1 file that did not come across.
    pub skipped: Vec<Note>,
    /// Values the import inferred; the operator checks them.
    pub guessed: Vec<Note>,
}

impl ImportReport {
    fn skip(&mut self, path: impl Into<String>, text: impl Into<String>) {
        self.skipped.push(Note {
            path: path.into(),
            text: text.into(),
        });
    }

    fn guess(&mut self, path: impl Into<String>, text: impl Into<String>) {
        self.guessed.push(Note {
            path: path.into(),
            text: text.into(),
        });
    }
}

/// Imports a v1 venue file into a venue and a report.
pub fn import_v1(file: &Path) -> Result<(Venue, ImportReport), Refused> {
    let name = file.display().to_string();
    let bytes = crate::folder::read_for_import(file)?;
    let value: Value = serde_json::from_slice(&bytes).map_err(|e| Refused::NotAVenueFile {
        file: name.clone(),
        reason: e.to_string(),
    })?;
    let not_v1 = |reason: &str| Refused::NotAVenueFile {
        file: name.clone(),
        reason: reason.into(),
    };
    let top = value
        .as_object()
        .ok_or_else(|| not_v1("not a JSON object"))?;
    if top.get("version").and_then(Value::as_u64) != Some(1) {
        return Err(not_v1("version is not 1"));
    }
    let room_value = top
        .get("room")
        .and_then(Value::as_object)
        .ok_or_else(|| not_v1("no room"))?;
    Ok(Import::default().run(top, room_value))
}

#[derive(Default)]
struct Import {
    report: ImportReport,
    ids: BTreeMap<String, Id>,
}

impl Import {
    fn run(mut self, top: &Map<String, Value>, room: &Map<String, Value>) -> (Venue, ImportReport) {
        for (key, _) in top {
            match key.as_str() {
                "version" | "room" | "groups" | "fixture_profiles" => {}
                "animations" | "patterns" | "audio" => {
                    self.report.skip(
                        key.clone(),
                        "not part of the venue model (show files: DMX-22)",
                    );
                }
                _ => self.report.skip(key.clone(), "unknown field"),
            }
        }
        let profiles = each(top.get("fixture_profiles"))
            .enumerate()
            .filter_map(|(i, v)| self.profile(&format!("fixture_profiles[{i}]"), v))
            .collect();
        let fixtures = each(room.get("fixtures"))
            .enumerate()
            .filter_map(|(i, v)| self.fixture(&format!("room.fixtures[{i}]"), v))
            .collect();
        let groups = each(top.get("groups"))
            .enumerate()
            .filter_map(|(i, v)| self.group(&format!("groups[{i}]"), v))
            .collect();
        let room_name = text(room.get("name"));
        let room_model = self.room(room);
        for (i, _) in each(room.get("safety_zones")).enumerate() {
            self.report.skip(
                format!("room.safety_zones[{i}]"),
                "v1 zone format is not known; add the zone again",
            );
        }
        for key in room.keys() {
            match key.as_str() {
                "name" | "dimensions" | "floor_points" | "fixtures" | "safety_zones" => {}
                "objects" | "animation_points" => {
                    self.report
                        .skip(format!("room.{key}"), "not part of the venue model");
                }
                _ => self.report.skip(format!("room.{key}"), "unknown field"),
            }
        }
        let id = self
            .id("room.name", &room_name)
            .unwrap_or_else(Id::fallback);
        let parts = VenueParts {
            id,
            name: room_name,
            profiles,
            fixtures,
            groups,
            room: room_model,
            zones: Some(Vec::new()),
        };
        (Venue::build(parts), self.report)
    }

    /// A v1 identifier as a valid one; a changed identifier is noted.
    fn id(&mut self, path: &str, raw: &str) -> Option<Id> {
        if let Some(id) = self.ids.get(raw) {
            return Some(id.clone());
        }
        let id = Id::clean(raw);
        match &id {
            Some(id) if id.as_str() != raw => {
                self.report
                    .guess(path, format!("identifier '{raw}' became '{id}'"));
            }
            Some(_) => {}
            None => self
                .report
                .skip(path, format!("identifier '{raw}' cannot be made valid")),
        }
        if let Some(id) = &id {
            self.ids.insert(raw.to_owned(), id.clone());
        }
        id
    }

    fn room(&mut self, room: &Map<String, Value>) -> Option<Room> {
        let size = room.get("dimensions")?;
        let floor = each(room.get("floor_points"))
            .map(|p| Point2 {
                x: num(p.get("x")),
                y: num(p.get("y")),
            })
            .collect();
        Some(Room {
            name: text(room.get("name")),
            size: Size {
                width: num(size.get("width")),
                depth: num(size.get("depth")),
                height: num(size.get("height")),
            },
            floor,
        })
    }

    fn fixture(&mut self, path: &str, v: &Value) -> Option<Fixture> {
        let id = self.id(&format!("{path}.id"), &text(v.get("id")))?;
        let profile = self.id(&format!("{path}.profile_id"), &text(v.get("profile_id")))?;
        let position = v.get("position");
        let orientation = v.get("orientation");
        let get = |o: Option<&Value>, k: &str| num(o.and_then(|o| o.get(k)));
        Some(Fixture {
            id,
            name: text(v.get("name")),
            profile,
            address: RawAddress {
                universe: small(v.get("universe")),
                channel: small(v.get("start_address")),
            },
            position: Point3 {
                x: get(position, "x"),
                y: get(position, "y"),
                z: get(position, "z"),
            },
            orientation: Orientation {
                yaw_deg: get(orientation, "yaw_deg"),
                pitch_deg: get(orientation, "pitch_deg"),
                roll_deg: get(orientation, "roll_deg"),
            },
            invert_pan: v
                .get("inverted_pan")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            invert_tilt: v
                .get("inverted_tilt")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            pan_offset_deg: num(v.get("pan_offset_deg")),
            tilt_offset_deg: num(v.get("tilt_offset_deg")),
        })
    }

    fn group(&mut self, path: &str, v: &Value) -> Option<Group> {
        let id = self.id(&format!("{path}.id"), &text(v.get("id")))?;
        let fixtures = each(v.get("fixture_ids"))
            .filter_map(|f| f.as_str())
            .map(str::to_owned)
            .collect::<Vec<_>>()
            .into_iter()
            .filter_map(|raw| self.id(&format!("{path}.fixture_ids"), &raw))
            .collect();
        Some(Group {
            id,
            name: text(v.get("name")),
            color: text(v.get("color")),
            fixtures,
        })
    }

    fn profile(&mut self, path: &str, v: &Value) -> Option<Profile> {
        let id = self.id(&format!("{path}.id"), &text(v.get("id")))?;
        let channel_count = small(v.get("channel_count"));
        let kind = match v.get("fixture_type").and_then(Value::as_str) {
            Some("moving_head") => Kind::MovingHead,
            Some("par") => Kind::Par,
            Some("light_bar") => Kind::LightBar,
            Some("laser") => Kind::Laser,
            Some("smoke") => Kind::Smoke,
            other => {
                self.report.guess(
                    format!("{path}.fixture_type"),
                    format!("{other:?} imported as 'other'"),
                );
                Kind::Other
            }
        };
        let channels = self.channels(path, v);
        let axis = |coarse: Function, fine: Function, range: &str| {
            let coarse_no = channels
                .iter()
                .find(|c| c.function == coarse)
                .map(|c| c.number)?;
            let fine_no = channels
                .iter()
                .find(|c| c.function == fine)
                .map(|c| c.number);
            Some(Axis {
                coarse: coarse_no,
                fine: fine_no,
                range_deg: v.get(range)?.as_f64()?,
            })
        };
        let pan = axis(Function::Pan, Function::PanFine, "pan_range_deg");
        let tilt = axis(Function::Tilt, Function::TiltFine, "tilt_range_deg");
        let dark = self.dark(path, v, &channels);
        let program_ranges = self.program_ranges(path, &channels);
        let parts = each(v.get("zones"))
            .enumerate()
            .filter_map(|(i, z)| self.part(&format!("{path}.zones[{i}]"), z))
            .collect();
        for key in v
            .as_object()
            .map(|o| o.keys().cloned().collect::<Vec<_>>())
            .unwrap_or_default()
        {
            let known = [
                "id",
                "name",
                "manufacturer",
                "mode",
                "channel_count",
                "channels",
                "custom_channels",
                "pan_range_deg",
                "tilt_range_deg",
                "defaults",
                "fixture_type",
                "role_ranges",
                "customized",
                "zones",
            ];
            if !known.contains(&key.as_str()) {
                self.report.skip(format!("{path}.{key}"), "unknown field");
            }
        }
        Some(Profile {
            id,
            name: text(v.get("name")),
            manufacturer: text(v.get("manufacturer")),
            mode: text(v.get("mode")),
            source: None,
            kind,
            channel_count,
            channels,
            pan,
            tilt,
            beam: Beam::default(),
            dark,
            program_ranges,
            parts,
        })
    }

    /// Channels from the v1 function map, the role ranges and the custom channels; functions
    /// that share a channel become ranges of one channel.
    fn channels(&mut self, path: &str, v: &Value) -> Vec<Channel> {
        let mut by_number: BTreeMap<u16, Channel> = BTreeMap::new();
        let defaults = v.get("defaults");
        let roles = v.get("role_ranges");
        for (name, number) in v
            .get("channels")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let number = small(Some(number));
            let function = function_of(name).unwrap_or_else(|| {
                self.report.guess(
                    format!("{path}.channels.{name}"),
                    "unknown function, imported as custom",
                );
                Function::Custom
            });
            let default = defaults
                .and_then(|d| d.get(name))
                .map_or(0, |d| small(Some(d)));
            let channel = by_number.entry(number).or_insert_with(|| Channel {
                number,
                function,
                label: String::new(),
                default,
                ranges: Vec::new(),
            });
            if channel.function != function {
                if roles.and_then(|r| r.get(name)).is_none() {
                    self.report.skip(
                        format!("{path}.channels.{name}"),
                        format!("shares channel {number} with {:?} without value ranges; only the first function is kept", channel.function).to_lowercase(),
                    );
                }
            } else if function == Function::Custom {
                channel.label = name.clone();
            }
        }
        for (name, range) in roles.and_then(Value::as_object).into_iter().flatten() {
            let Some(function) = function_of(name) else {
                continue;
            };
            let number = v
                .get("channels")
                .and_then(|c| c.get(name))
                .map(|n| small(Some(n)));
            if let Some(channel) = number.and_then(|n| by_number.get_mut(&n)) {
                channel.ranges.push(NamedRange {
                    label: name.clone(),
                    function: Some(function),
                    min: small(range.get("min")),
                    max: small(range.get("max")),
                });
            }
        }
        for custom in each(v.get("custom_channels")) {
            let number = small(custom.get("channel"));
            let channel = by_number.entry(number).or_insert_with(|| Channel {
                number,
                function: Function::Custom,
                label: String::new(),
                default: small(custom.get("default")),
                ranges: Vec::new(),
            });
            channel.label = text(custom.get("label"));
            channel
                .ranges
                .extend(each(custom.get("ranges")).map(|r| NamedRange {
                    label: text(r.get("label")),
                    function: None,
                    min: small(r.get("min")),
                    max: small(r.get("max")),
                }));
        }
        by_number.into_values().collect()
    }

    /// Dark values: the dimmer at its zero value, else the shutter closed, else every colour
    /// channel at 0. Each choice is a guess in the report.
    fn dark(&mut self, path: &str, v: &Value, channels: &[Channel]) -> Vec<DarkValue> {
        let find = |f: Function| channels.iter().find(|c| c.function == f).map(|c| c.number);
        if let Some(channel) = find(Function::Dimmer) {
            let value = v
                .get("role_ranges")
                .and_then(|r| r.get("dimmer"))
                .and_then(|d| d.get("zero"))
                .map_or(0, |z| small(Some(z)));
            self.report.guess(
                format!("{path}.dark"),
                format!("dimmer channel {channel} at {value}"),
            );
            return vec![DarkValue { channel, value }];
        }
        if let Some(channel) = find(Function::Shutter) {
            self.report.guess(
                format!("{path}.dark"),
                format!("shutter channel {channel} at 0"),
            );
            return vec![DarkValue { channel, value: 0 }];
        }
        let colours: Vec<DarkValue> = channels
            .iter()
            .filter(|c| {
                matches!(
                    c.function,
                    Function::Red | Function::Green | Function::Blue | Function::White
                )
            })
            .map(|c| DarkValue {
                channel: c.number,
                value: 0,
            })
            .collect();
        if colours.is_empty() {
            self.report.skip(
                format!("{path}.dark"),
                "no channel to make the light dark; the profile has an error",
            );
        } else {
            self.report
                .guess(format!("{path}.dark"), "every colour channel at 0");
        }
        colours
    }

    /// Program, movement and reset ranges from channel functions and labels.
    fn program_ranges(&mut self, path: &str, channels: &[Channel]) -> Vec<ProgramRange> {
        let mut ranges = Vec::new();
        for channel in channels {
            let label = channel.label.to_lowercase();
            let kind = if channel.function == Function::Reset || label.contains("reset") {
                ProgramKind::Reset
            } else if label.contains("motor") {
                ProgramKind::Movement
            } else if matches!(channel.function, Function::Macro | Function::Mode)
                || ["program", "macro", "auto", "sound", "pattern"]
                    .iter()
                    .any(|w| label.contains(w))
            {
                ProgramKind::Program
            } else {
                continue;
            };
            let min = channel
                .ranges
                .iter()
                .filter(|r| !r.label.eq_ignore_ascii_case("off"))
                .map(|r| r.min)
                .min()
                .filter(|m| *m > 0)
                .unwrap_or(1);
            self.report.guess(
                format!("{path}.channels[{}]", channel.number),
                format!("values {min} to 255 start {kind:?}").to_lowercase(),
            );
            ranges.push(ProgramRange {
                channel: channel.number,
                min,
                max: 255,
                kind,
            });
        }
        ranges
    }

    fn part(&mut self, path: &str, z: &Value) -> Option<Part> {
        let id = self.id(&format!("{path}.id"), &text(z.get("id")))?;
        let kind = match z.get("kind").and_then(Value::as_str) {
            Some("spot") => PartKind::Spot,
            Some("derby") => PartKind::Derby,
            Some("wash") => PartKind::Wash,
            _ => PartKind::Other,
        };
        let channels = z
            .get("channels")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(name, n)| Some((function_of(name)?, small(Some(n)))))
            .collect();
        Some(Part {
            id,
            label: text(z.get("label")),
            kind,
            channels,
            position: z
                .get("position")
                .and_then(Value::as_i64)
                .map_or(0, |p| p.clamp(-1000, 1000) as i32),
        })
    }
}

fn each(value: Option<&Value>) -> impl Iterator<Item = &Value> {
    value.and_then(Value::as_array).into_iter().flatten()
}

fn text(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// A number, or NaN when missing; the venue check reports NaN as an error.
fn num(value: Option<&Value>) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A small whole number; missing or out-of-range values become 0, which every check refuses.
fn small(value: Option<&Value>) -> u16 {
    value
        .and_then(Value::as_u64)
        .and_then(|n| u16::try_from(n).ok())
        .unwrap_or(0)
}

fn function_of(name: &str) -> Option<Function> {
    serde_json::from_value(Value::String(name.to_owned())).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn import(json: &str) -> Result<(Venue, ImportReport), Refused> {
        let dir = std::env::temp_dir().join(format!("venue-import-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| Refused::Io {
            file: String::new(),
            message: e.to_string(),
        })?;
        let file = dir.join(format!("{}.json", json.len()));
        std::fs::write(&file, json).map_err(|e| Refused::Io {
            file: String::new(),
            message: e.to_string(),
        })?;
        let result = import_v1(&file);
        let _ = std::fs::remove_file(&file);
        result
    }

    #[test]
    fn not_v1_files_are_refused() {
        for json in [
            "[]",
            "not json",
            r#"{"version":2,"room":{}}"#,
            r#"{"version":1}"#,
        ] {
            assert!(
                matches!(import(json), Err(Refused::NotAVenueFile { .. })),
                "{json}"
            );
        }
    }

    #[test]
    fn identifiers_are_cleaned_with_a_note_and_unknown_fields_listed() {
        let json = r##"{"version":1,"extra":1,"room":{"name":"Big Room","dimensions":{"width":2,"depth":2,"height":2},
            "floor_points":[{"x":-1,"y":-1},{"x":1,"y":-1},{"x":1,"y":1}],"fixtures":[],"other":1},
            "groups":[{"id":"Front Row","name":"F","fixture_ids":[],"color":"#000000"}]}"##;
        let (venue, report) = import(json).unwrap();
        assert_eq!(venue.parts().id.as_str(), "big-room");
        assert_eq!(venue.parts().groups[0].id.as_str(), "front-row");
        assert!(
            report
                .guessed
                .iter()
                .any(|n| n.text.contains("'Front Row' became 'front-row'"))
        );
        let skipped: Vec<&str> = report.skipped.iter().map(|n| n.path.as_str()).collect();
        assert!(
            skipped.contains(&"extra") && skipped.contains(&"room.other"),
            "{skipped:?}"
        );
    }
}
