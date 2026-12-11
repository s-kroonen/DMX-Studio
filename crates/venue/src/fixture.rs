//! Fixtures: one physical light with its profile, address and place in the room.

use serde::{Deserialize, Serialize};

use crate::{Address, AddressError, Id, Item, Problem, Profile};

/// One physical light.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    /// Identifier.
    pub id: Id,
    /// Name for the operator.
    pub name: String,
    /// The profile it uses.
    pub profile: Id,
    /// DMX address as stored; checked by [`Fixture::address`].
    pub address: RawAddress,
    /// Position in metres.
    pub position: Point3,
    /// How it is turned.
    pub orientation: Orientation,
    /// Pan runs the other way.
    pub invert_pan: bool,
    /// Tilt runs the other way.
    pub invert_tilt: bool,
    /// Pan offset in degrees.
    pub pan_offset_deg: f64,
    /// Tilt offset in degrees.
    pub tilt_offset_deg: f64,
    /// Limits narrower than the profile's, per channel (DMX-14 FR-002).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub limits: Vec<FixtureLimit>,
    /// Time for a full travel when the profile has no head speed, 0 to 60,000 ms
    /// (DMX-14 FR-012).
    #[serde(default = "default_wait_ms", skip_serializing_if = "is_default_wait")]
    pub default_wait_ms: u32,
    /// Zone rules act on this fixture; off only by a person on the host (DMX-14 FR-017).
    #[serde(default = "protection_on", skip_serializing_if = "is_on")]
    pub zone_protection: bool,
}

/// A fixture's own limit on one channel; inside the profile limit, never wider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureLimit {
    /// Channel number within the profile.
    pub channel: u16,
    /// Lowest value.
    pub min: u16,
    /// Highest value.
    pub max: u16,
}

/// The default wait of a fixture for a full travel, in milliseconds.
pub const DEFAULT_WAIT_MS: u32 = 3_000;

/// The longest default wait a fixture may state, in milliseconds.
pub const MAX_DEFAULT_WAIT_MS: u32 = 60_000;

fn default_wait_ms() -> u32 {
    DEFAULT_WAIT_MS
}

fn is_default_wait(value: &u32) -> bool {
    *value == DEFAULT_WAIT_MS
}

fn protection_on() -> bool {
    true
}

fn is_on(value: &bool) -> bool {
    *value
}

/// An address as stored in a file, before the check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawAddress {
    /// Universe, from 1.
    pub universe: u16,
    /// Start channel, 1 to 512.
    pub channel: u16,
}

/// A point in the room, in metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point3 {
    /// Across the width.
    pub x: f64,
    /// Along the depth.
    pub y: f64,
    /// Up.
    pub z: f64,
}

/// Yaw, pitch and roll in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Orientation {
    /// Turn around the vertical axis.
    pub yaw_deg: f64,
    /// Tilt forward or back; 180 hangs upside down.
    pub pitch_deg: f64,
    /// Roll sideways.
    pub roll_deg: f64,
}

impl Fixture {
    /// The checked address.
    pub fn address(&self) -> Result<Address, AddressError> {
        Address::new(self.address.universe, self.address.channel)
    }

    /// Every problem with the fixture's own values; each one is an error.
    pub fn check(&self) -> Vec<Problem> {
        let mut reasons = Vec::new();
        if let Err(error) = self.address() {
            reasons.push(format!("address: {error}"));
        }
        let Point3 { x, y, z } = self.position;
        if ![x, y, z].iter().all(|v| v.is_finite()) {
            reasons.push("position is not a finite number".to_owned());
        }
        let Orientation {
            yaw_deg,
            pitch_deg,
            roll_deg,
        } = self.orientation;
        for (name, value) in [
            ("yaw", yaw_deg),
            ("pitch", pitch_deg),
            ("roll", roll_deg),
            ("pan offset", self.pan_offset_deg),
            ("tilt offset", self.tilt_offset_deg),
        ] {
            if !(value.is_finite() && (-360.0..=360.0).contains(&value)) {
                reasons.push(format!("{name} {value} degrees is outside -360 to 360"));
            }
        }
        if self.default_wait_ms > MAX_DEFAULT_WAIT_MS {
            reasons.push(format!(
                "default wait {} ms is outside 0 to {MAX_DEFAULT_WAIT_MS}",
                self.default_wait_ms
            ));
        }
        let item = || Item::Fixture(self.id.clone());
        let mut problems: Vec<Problem> = reasons
            .into_iter()
            .map(|reason| Problem::error(item(), reason))
            .collect();
        if !self.zone_protection {
            problems.push(Problem::warning(
                item(),
                "zone protection is off: no zone rule acts on this fixture",
            ));
        }
        problems
    }

    /// Problems of the fixture's limits against its profile: a channel outside the profile or
    /// listed twice, `min` above `max`, or a limit wider than the profile's. Each one is an
    /// error (DMX-14 FR-002).
    pub fn check_limits(&self, profile: &Profile) -> Vec<Problem> {
        let mut reasons = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for limit in &self.limits {
            let n = limit.channel;
            if !(1..=profile.channel_count).contains(&n) {
                reasons.push(format!("limit on channel {n}, outside the profile"));
                continue;
            }
            if !seen.insert(n) {
                reasons.push(format!("limit on channel {n} is listed twice"));
            }
            let (low, high) = profile
                .channels
                .iter()
                .find(|c| c.number == n)
                .and_then(|c| c.limit)
                .map_or((0, 255), |l| (l.min, l.max));
            if limit.min > limit.max || limit.min < low || limit.max > high {
                reasons.push(format!(
                    "limit {} to {} on channel {n} is not inside {low} to {high}",
                    limit.min, limit.max
                ));
            }
            if let Some(off) = profile.program_off_value(n)
                && !(limit.min..=limit.max).contains(&u16::from(off))
            {
                reasons.push(crate::profile::off_value_excluded(
                    n, limit.min, limit.max, off,
                ));
            }
        }
        reasons
            .into_iter()
            .map(|reason| Problem::error(Item::Fixture(self.id.clone()), reason))
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// What a case expects in the reason, and the change that causes it.
    type Case = (&'static str, Box<dyn Fn(&mut Fixture)>);

    /// A fixture on universe 1 at the given channel, using the given profile.
    pub(crate) fn fixture(id: &str, profile: &str, channel: u16) -> Fixture {
        Fixture {
            id: Id::new(id).unwrap(),
            name: id.to_owned(),
            profile: Id::new(profile).unwrap(),
            address: RawAddress {
                universe: 1,
                channel,
            },
            position: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            orientation: Orientation {
                yaw_deg: 0.0,
                pitch_deg: 180.0,
                roll_deg: 0.0,
            },
            invert_pan: false,
            invert_tilt: false,
            pan_offset_deg: 0.0,
            tilt_offset_deg: 0.0,
            limits: Vec::new(),
            default_wait_ms: DEFAULT_WAIT_MS,
            zone_protection: true,
        }
    }

    #[test]
    fn valid_fixture_has_no_problems() {
        assert!(fixture("fx-1", "p", 1).check().is_empty());
    }

    #[test]
    fn safety_faulty_fixture_values_are_errors() {
        let cases: Vec<Case> = vec![
            ("address", Box::new(|f| f.address.universe = 0)),
            ("address", Box::new(|f| f.address.channel = 513)),
            ("position", Box::new(|f| f.position.x = f64::NAN)),
            ("yaw", Box::new(|f| f.orientation.yaw_deg = 361.0)),
            (
                "pitch",
                Box::new(|f| f.orientation.pitch_deg = f64::INFINITY),
            ),
            ("roll", Box::new(|f| f.orientation.roll_deg = -361.0)),
            ("pan offset", Box::new(|f| f.pan_offset_deg = 400.0)),
            ("tilt offset", Box::new(|f| f.tilt_offset_deg = -400.0)),
        ];
        for (expected, change) in cases {
            let mut fx = fixture("fx-1", "p", 1);
            change(&mut fx);
            let problems = fx.check();
            assert!(problems.iter().all(Problem::is_error));
            assert!(
                problems.iter().any(|p| p.reason.contains(expected)),
                "{expected}"
            );
        }
    }
}
