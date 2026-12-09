//! Zones: a shape in the room and a rule for light and beams.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::room::{check_outline, inside};
use crate::{Id, Item, Point2, Point3, Problem};

/// The smallest size of a zone along any axis, in metres (1 mm).
const MIN_SIZE: f64 = 1e-3;

/// A zone in the room.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    /// Identifier.
    pub id: Id,
    /// Name for the operator.
    pub name: String,
    /// Where the zone is.
    pub shape: Shape,
    /// What the zone asks; read it through [`Zone::rule`].
    #[serde(default)]
    pub rule: StoredRule,
}

/// The shape of a zone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Shape {
    /// An axis-aligned box.
    Box {
        /// Lowest corner.
        min: Point3,
        /// Highest corner.
        max: Point3,
    },
    /// A floor outline raised between two heights.
    Prism {
        /// Outline, 3 or more points.
        floor: Vec<Point2>,
        /// Bottom height.
        z_min: f64,
        /// Top height.
        z_max: f64,
    },
}

/// What a zone asks of light and beams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    /// No light may shine in the zone.
    Dark,
    /// No beam may pass through the zone.
    KeepOut,
    /// Both.
    Both,
}

/// The rule as a file holds it: a known rule, an unknown text, or nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum StoredRule {
    /// A known rule.
    Known(Rule),
    /// Text no version of the format knows.
    Unknown(String),
    /// No rule in the file.
    #[default]
    Missing,
}

impl Serialize for StoredRule {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let rule = match self {
            Self::Known(rule) => *rule,
            Self::Unknown(_) | Self::Missing => Rule::Both,
        };
        rule.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for StoredRule {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = Option::<String>::deserialize(deserializer)?;
        Ok(match text.as_deref() {
            None => Self::Missing,
            Some("dark") => Self::Known(Rule::Dark),
            Some("keep_out") => Self::Known(Rule::KeepOut),
            Some("both") => Self::Known(Rule::Both),
            Some(other) => Self::Unknown(other.to_owned()),
        })
    }
}

impl Zone {
    /// The rule in force: a missing or unknown rule counts as both (FR-005).
    pub fn rule(&self) -> Rule {
        match self.rule {
            StoredRule::Known(rule) => rule,
            StoredRule::Unknown(_) | StoredRule::Missing => Rule::Both,
        }
    }

    /// Every problem with the zone: a faulty shape is an error, a missing or unknown rule a
    /// warning.
    pub fn check(&self) -> Vec<Problem> {
        let item = || Item::Zone(self.id.clone());
        let mut problems = Vec::new();
        if let Some(reason) = self.shape_fault() {
            problems.push(Problem::error(item(), reason));
        }
        match &self.rule {
            StoredRule::Known(_) => {}
            StoredRule::Unknown(text) => problems.push(Problem::warning(
                item(),
                format!("unknown rule '{text}': treated as dark and keep out"),
            )),
            StoredRule::Missing => problems.push(Problem::warning(
                item(),
                "no rule: treated as dark and keep out",
            )),
        }
        problems
    }

    /// True when the point lies inside the zone or within `margin` metres of it.
    pub(crate) fn near(&self, point: Point3, margin: f64) -> bool {
        let within = |v: f64, low: f64, high: f64| v >= low - margin && v <= high + margin;
        match &self.shape {
            Shape::Box { min, max } => {
                within(point.x, min.x, max.x)
                    && within(point.y, min.y, max.y)
                    && within(point.z, min.z, max.z)
            }
            Shape::Prism {
                floor,
                z_min,
                z_max,
            } => {
                let flat = Point2 {
                    x: point.x,
                    y: point.y,
                };
                within(point.z, *z_min, *z_max)
                    && (inside(floor, flat)
                        || (0..floor.len()).any(|i| {
                            let (a, b) = (floor[i], floor[(i + 1) % floor.len()]);
                            distance_to_edge(flat, a, b) <= margin
                        }))
            }
        }
    }

    fn shape_fault(&self) -> Option<String> {
        match &self.shape {
            Shape::Box { min, max } => {
                let finite = [min.x, min.y, min.z, max.x, max.y, max.z]
                    .iter()
                    .all(|v| v.is_finite());
                let volume = max.x - min.x >= MIN_SIZE
                    && max.y - min.y >= MIN_SIZE
                    && max.z - min.z >= MIN_SIZE;
                (!(finite && volume))
                    .then(|| format!("box needs max at least {MIN_SIZE} m above min on every axis"))
            }
            Shape::Prism {
                floor,
                z_min,
                z_max,
            } => {
                if let Some(reason) = check_outline(floor) {
                    return Some(format!("prism floor: {reason}"));
                }
                (!(z_min.is_finite() && z_max.is_finite() && z_max - z_min >= MIN_SIZE))
                    .then(|| format!("prism needs z_max at least {MIN_SIZE} m above z_min"))
            }
        }
    }
}

/// The distance from a point to the segment from `a` to `b`, in metres.
fn distance_to_edge(p: Point2, a: Point2, b: Point2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A box zone with the given rule.
    pub(crate) fn box_zone(id: &str, rule: StoredRule) -> Zone {
        Zone {
            id: Id::new(id).unwrap(),
            name: id.to_owned(),
            shape: Shape::Box {
                min: Point3 {
                    x: 1.0,
                    y: 1.0,
                    z: 0.0,
                },
                max: Point3 {
                    x: 1.3,
                    y: 1.75,
                    z: 2.0,
                },
            },
            rule,
        }
    }

    fn load(json: &str) -> Zone {
        serde_json::from_str(json).unwrap()
    }

    const SHAPE: &str = r#""shape":{"box":{"min":{"x":0,"y":0,"z":0},"max":{"x":1,"y":1,"z":1}}}"#;

    #[test]
    fn safety_each_rule_round_trips() {
        for rule in [Rule::Dark, Rule::KeepOut, Rule::Both] {
            let zone = box_zone("z", StoredRule::Known(rule));
            let back: Zone = serde_json::from_str(&serde_json::to_string(&zone).unwrap()).unwrap();
            assert_eq!(back.rule(), rule);
            assert!(back.check().is_empty());
        }
    }

    #[test]
    fn safety_unknown_zone_rule_loads_as_both() {
        let zone = load(&format!(
            r#"{{"id":"z","name":"z",{SHAPE},"rule":"bright"}}"#
        ));
        assert_eq!(zone.rule(), Rule::Both);
        let problems = zone.check();
        assert_eq!(problems.len(), 1);
        assert!(!problems[0].is_error() && problems[0].reason.contains("bright"));
    }

    #[test]
    fn safety_missing_zone_rule_loads_as_both() {
        for json in [
            format!(r#"{{"id":"z","name":"z",{SHAPE}}}"#),
            format!(r#"{{"id":"z","name":"z",{SHAPE},"rule":null}}"#),
        ] {
            let zone = load(&json);
            assert_eq!(zone.rule(), Rule::Both);
            assert!(
                zone.check()
                    .iter()
                    .any(|p| !p.is_error() && p.reason.contains("no rule"))
            );
        }
    }

    #[test]
    fn safety_zero_volume_zone_is_an_error() {
        let mut zone = box_zone("z", StoredRule::Known(Rule::Dark));
        zone.shape = Shape::Box {
            min: Point3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
            max: Point3 {
                x: 1.0,
                y: 2.0,
                z: 2.0,
            },
        };
        assert!(zone.check().iter().any(Problem::is_error));
        zone.shape = Shape::Prism {
            floor: vec![Point2 { x: 0.0, y: 0.0 }, Point2 { x: 1.0, y: 0.0 }],
            z_min: 0.0,
            z_max: 1.0,
        };
        assert!(zone.check().iter().any(Problem::is_error));
        zone.shape = Shape::Prism {
            floor: vec![
                Point2 { x: 0.0, y: 0.0 },
                Point2 { x: 1.0, y: 0.0 },
                Point2 { x: 0.0, y: 1.0 },
            ],
            z_min: 1.0,
            z_max: 1.0,
        };
        assert!(zone.check().iter().any(Problem::is_error));
    }

    #[test]
    fn safety_a_zone_thinner_than_a_millimetre_is_an_error() {
        let p3 = |x: f64, y: f64, z: f64| Point3 { x, y, z };
        let mut zone = box_zone("z", StoredRule::Known(Rule::Dark));
        zone.shape = Shape::Box {
            min: p3(0.0, 0.0, 0.0),
            max: p3(1.0, 1e-300, 1.0),
        };
        assert!(zone.check().iter().any(Problem::is_error));
        zone.shape = Shape::Box {
            min: p3(0.0, 0.0, 0.0),
            max: p3(1.0, 0.001, 1.0),
        };
        assert!(zone.check().is_empty(), "{:?}", zone.check());
        zone.shape = Shape::Prism {
            floor: vec![
                Point2 { x: 0.0, y: 0.0 },
                Point2 { x: 1.0, y: 0.0 },
                Point2 { x: 0.0, y: 1.0 },
            ],
            z_min: 1.0,
            z_max: 1.0 + 1e-9,
        };
        assert!(zone.check().iter().any(Problem::is_error));
    }
}
