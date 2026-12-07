//! A placed head, checked once: placement, axes with their calibration, beam angle
//! (data-model.md Head).

use venue::{AxisDirection, Fixture, Profile};

use crate::error::{AimError, finite};
use crate::vec3::{Rotation, Vec3};

/// Pan and tilt in degrees, measured from the reference DMX values of the calibration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanTilt {
    /// Pan in degrees.
    pub pan_deg: f64,
    /// Tilt in degrees.
    pub tilt_deg: f64,
}

/// One pan or tilt axis with its calibration and the fixture's own corrections.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AxisSetup {
    /// Full travel in degrees.
    pub range_deg: f64,
    /// Highest DMX value: 255 or 65535.
    pub v_max: u16,
    /// DMX value of 0 degrees.
    pub reference: u16,
    /// +1 or −1: the calibration direction, flipped by the fixture's invert flag.
    pub sign: f64,
    /// The fixture's offset in degrees.
    pub offset_deg: f64,
}

impl AxisSetup {
    fn new(
        axis: &venue::Axis,
        reference: Option<u16>,
        direction: AxisDirection,
        invert: bool,
        offset_deg: f64,
    ) -> Self {
        let mirrored = (direction == AxisDirection::Mirrored) != invert;
        Self {
            range_deg: axis.range_deg,
            v_max: axis.max_value(),
            reference: reference.unwrap_or_else(|| axis.middle()),
            sign: if mirrored { -1.0 } else { 1.0 },
            offset_deg,
        }
    }

    /// Degrees of a DMX value (research R-3); the value may be fractional.
    pub fn degrees(&self, value: f64) -> f64 {
        (value - f64::from(self.reference)) / f64::from(self.v_max) * self.range_deg
    }

    /// The exact, fractional DMX value of an angle.
    pub fn value(&self, degrees: f64) -> f64 {
        f64::from(self.reference) + degrees / self.range_deg * f64::from(self.v_max)
    }

    /// The lowest and highest angle of the axis.
    pub fn limits_deg(&self) -> (f64, f64) {
        (self.degrees(0.0), self.degrees(f64::from(self.v_max)))
    }

    /// The angle of the axis about its base: `s · (deg + offset)` (research R-2).
    pub fn turn(&self, degrees: f64) -> f64 {
        self.sign * (degrees + self.offset_deg)
    }

    /// The axis angle that gives a turn: the inverse of [`AxisSetup::turn`].
    pub fn untwist(&self, turn: f64) -> f64 {
        self.sign * turn - self.offset_deg
    }
}

/// A placed head: one fixture with its profile, checked once and then used for every call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Head {
    pub(crate) position: Vec3,
    pub(crate) rotation: Rotation,
    /// The inverse of `rotation`: room vectors into the housing frame.
    pub(crate) to_housing: Rotation,
    pub(crate) pan: Option<AxisSetup>,
    pub(crate) tilt: Option<AxisSetup>,
    pub(crate) front_deg: f64,
    pub(crate) up_deg: f64,
    pub(crate) half_angle_deg: f64,
}

impl Head {
    /// From a placed fixture and its profile. Fails when `Profile::check` or `Fixture::check`
    /// reports an error, on non-finite values, bad ranges, or a beam angle over 180 degrees
    /// (FR-010): a head exists only for a fixture that may have output. The venue checks
    /// allocate; every later call does not.
    pub fn new(fixture: &Fixture, profile: &Profile) -> Result<Self, AimError> {
        let errors =
            |problems: Vec<venue::Problem>| problems.iter().filter(|p| p.is_error()).count();
        let profile_errors = errors(profile.check());
        if profile_errors > 0 {
            return Err(AimError::Invalid {
                what: "profile with errors",
                value: profile_errors as f64,
            });
        }
        let fixture_errors = errors(fixture.check());
        if fixture_errors > 0 {
            return Err(AimError::Invalid {
                what: "fixture with errors",
                value: fixture_errors as f64,
            });
        }
        let p = fixture.position;
        let o = fixture.orientation;
        let position = Vec3::new(
            finite("position x", p.x)?,
            finite("position y", p.y)?,
            finite("position z", p.z)?,
        );
        let rotation = Rotation::from_yaw_pitch_roll_deg(
            finite("yaw", o.yaw_deg)?,
            finite("pitch", o.pitch_deg)?,
            finite("roll", o.roll_deg)?,
        );
        let c = &profile.calibration;
        let pan = match &profile.pan {
            Some(axis) => Some(checked_axis(
                "pan range",
                AxisSetup::new(
                    axis,
                    c.pan_reference,
                    c.pan_direction,
                    fixture.invert_pan,
                    finite("pan offset", fixture.pan_offset_deg)?,
                ),
            )?),
            None => None,
        };
        let tilt = match &profile.tilt {
            Some(axis) => Some(checked_axis(
                "tilt range",
                AxisSetup::new(
                    axis,
                    c.tilt_reference,
                    c.tilt_direction,
                    fixture.invert_tilt,
                    finite("tilt offset", fixture.tilt_offset_deg)?,
                ),
            )?),
            None => None,
        };
        let widest = finite("beam angle", profile.beam.angle_deg.max)?;
        if !(widest > 0.0 && widest <= 180.0) {
            return Err(AimError::Invalid {
                what: "beam angle",
                value: widest,
            });
        }
        let margin = finite("beam margin", profile.beam.margin_deg)?;
        Ok(Self {
            position,
            rotation,
            to_housing: rotation.inverse(),
            pan,
            tilt,
            front_deg: finite("calibration front", c.front_deg)?,
            up_deg: finite("calibration up", c.up_deg)?,
            half_angle_deg: widest / 2.0 + margin,
        })
    }

    /// Where the beam starts: the position of the head.
    pub fn position(&self) -> Vec3 {
        self.position
    }

    /// The lowest and highest pan in degrees; `None` without pan.
    pub fn pan_limits_deg(&self) -> Option<(f64, f64)> {
        self.pan.map(|a| a.limits_deg())
    }

    /// The lowest and highest tilt in degrees; `None` without tilt.
    pub fn tilt_limits_deg(&self) -> Option<(f64, f64)> {
        self.tilt.map(|a| a.limits_deg())
    }
}

fn checked_axis(what: &'static str, axis: AxisSetup) -> Result<AxisSetup, AimError> {
    if axis.range_deg.is_finite() && axis.range_deg > 0.0 {
        Ok(axis)
    } else {
        Err(AimError::Invalid {
            what,
            value: axis.range_deg,
        })
    }
}
