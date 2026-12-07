//! The forward function: the beam of a head at a pan and tilt (research R-2, FR-001, FR-009).

use crate::error::{AimError, finite};
use crate::head::{Head, PanTilt};
use crate::vec3::Vec3;

/// A beam: a cone from the head along its centre line, with the widest beam angle plus the
/// margin, and no end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    /// The apex: the position of the head.
    pub start: Vec3,
    /// The centre line, a unit vector in the room frame.
    pub direction: Vec3,
    /// Half the widest beam angle plus the margin, in degrees.
    pub half_angle_deg: f64,
}

impl Head {
    /// The beam at a pan and tilt. Order: placement, then profile calibration, then the fixture's
    /// offsets and invert flags (FR-001). An axis the head lacks is ignored, with its offset.
    pub fn beam(&self, at: PanTilt) -> Result<Beam, AimError> {
        let azimuth = match self.pan {
            Some(axis) => self.front_deg + axis.turn(finite("pan", at.pan_deg)?),
            None => self.front_deg,
        };
        let elevation = match self.tilt {
            Some(axis) => self.up_deg + axis.turn(finite("tilt", at.tilt_deg)?),
            None => self.up_deg,
        };
        Ok(Beam {
            start: self.position,
            direction: self.rotation.apply(housing_direction(azimuth, elevation)),
            half_angle_deg: self.half_angle_deg,
        })
    }
}

/// The unit vector at an azimuth around `z` from `x` and an elevation up from the `x`–`y`
/// plane, both in degrees.
pub(crate) fn housing_direction(azimuth_deg: f64, elevation_deg: f64) -> Vec3 {
    let (sa, ca) = azimuth_deg.to_radians().sin_cos();
    let (se, ce) = elevation_deg.to_radians().sin_cos();
    Vec3::new(ce * ca, ce * sa, se)
}
