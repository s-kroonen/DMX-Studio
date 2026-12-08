//! DMX values and degrees, linear from the reference value of the calibration (research R-3).

use crate::error::{AimError, Reason, finite};
use crate::head::{AxisSetup, Head, PanTilt};

/// The DMX values of an aim: 8 bit (0 to 255) without a fine channel, 16 bit (0 to 65535, coarse
/// in the high byte) with one. `None` for an axis the head lacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dmx {
    /// Pan value.
    pub pan: Option<u16>,
    /// Tilt value.
    pub tilt: Option<u16>,
}

/// A pan and tilt with its DMX values and the angle the rounding to whole values costs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    /// The exact angles.
    pub pan_tilt: PanTilt,
    /// The DMX values nearest to them.
    pub dmx: Dmx,
    /// The largest difference between the DMX values and the exact angles, in degrees: at most
    /// half a step (FR-006).
    pub dmx_error_deg: f64,
}

impl Head {
    /// Degrees of DMX values, per axis (FR-002); an axis the head lacks gives 0. A value above
    /// the axis is refused.
    pub fn to_degrees(&self, pan_dmx: u16, tilt_dmx: u16) -> Result<PanTilt, AimError> {
        Ok(PanTilt {
            pan_deg: axis_degrees("pan DMX value", self.pan, pan_dmx)?,
            tilt_deg: axis_degrees("tilt DMX value", self.tilt, tilt_dmx)?,
        })
    }

    /// The DMX values nearest to a pan and tilt, with the rounding error (FR-002, FR-006). An
    /// angle beyond the axis by more than half a step is out of reach; it is never clamped.
    pub fn to_dmx(&self, at: PanTilt) -> Result<Aim, AimError> {
        let (pan, pan_error) = axis_value(
            self.pan,
            finite("pan", at.pan_deg)?,
            Reason::OutsidePanRange,
        )?;
        let (tilt, tilt_error) = axis_value(
            self.tilt,
            finite("tilt", at.tilt_deg)?,
            Reason::OutsideTiltRange,
        )?;
        Ok(Aim {
            pan_tilt: at,
            dmx: Dmx { pan, tilt },
            dmx_error_deg: pan_error.max(tilt_error),
        })
    }
}

fn axis_degrees(what: &'static str, axis: Option<AxisSetup>, value: u16) -> Result<f64, AimError> {
    let Some(axis) = axis else { return Ok(0.0) };
    if value > axis.v_max {
        return Err(AimError::Invalid {
            what,
            value: f64::from(value),
        });
    }
    Ok(axis.degrees(f64::from(value)))
}

fn axis_value(
    axis: Option<AxisSetup>,
    degrees: f64,
    reason: Reason,
) -> Result<(Option<u16>, f64), AimError> {
    let Some(axis) = axis else {
        return Ok((None, 0.0));
    };
    let exact = axis.value(degrees);
    let rounded = exact.round();
    if !(0.0..=f64::from(axis.v_max)).contains(&rounded) {
        return Err(AimError::Unreachable { reason });
    }
    let error = (axis.degrees(rounded) - degrees).abs();
    // In range 0..=v_max after the check above, so the conversion is exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let value = rounded as u16;
    Ok((Some(value), error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use venue::{AxisDirection, Calibration};

    fn axis(range_deg: f64, fine: bool) -> AxisSetup {
        AxisSetup {
            range_deg,
            v_max: if fine { u16::MAX } else { 255 },
            reference: if fine { 32767 } else { 127 },
            sign: 1.0,
            offset_deg: 0.0,
        }
    }

    fn head(pan: AxisSetup, tilt: AxisSetup) -> Head {
        let c = Calibration::default();
        assert_eq!(c.pan_direction, AxisDirection::Normal);
        Head {
            position: crate::Vec3::new(0.0, 0.0, 0.0),
            rotation: crate::Rotation::from_yaw_pitch_roll_deg(0.0, 0.0, 0.0),
            to_housing: crate::Rotation::from_yaw_pitch_roll_deg(0.0, 0.0, 0.0),
            pan: Some(pan),
            tilt: Some(tilt),
            front_deg: c.front_deg,
            up_deg: c.up_deg,
            half_angle_deg: 17.5,
        }
    }

    #[test]
    fn the_reference_value_gives_0_degrees() {
        for fine in [false, true] {
            let h = head(axis(540.0, fine), axis(270.0, fine));
            let r = if fine { 32767 } else { 127 };
            assert_eq!(
                h.to_degrees(r, r).unwrap(),
                PanTilt {
                    pan_deg: 0.0,
                    tilt_deg: 0.0
                }
            );
        }
    }

    #[test]
    fn zero_and_v_max_give_the_ends_of_the_range() {
        let h = head(axis(540.0, false), axis(270.0, true));
        let low = h.to_degrees(0, 0).unwrap();
        let high = h.to_degrees(255, u16::MAX).unwrap();
        assert!((low.pan_deg - -127.0 / 255.0 * 540.0).abs() < 1e-12);
        assert!((high.pan_deg - 128.0 / 255.0 * 540.0).abs() < 1e-12);
        assert!((high.pan_deg - low.pan_deg - 540.0).abs() < 1e-9);
        assert!((high.tilt_deg - low.tilt_deg - 270.0).abs() < 1e-9);
    }

    #[test]
    fn to_dmx_rounds_to_the_nearest_value_and_reports_the_error() {
        let h = head(axis(540.0, false), axis(270.0, true));
        let step = 540.0 / 255.0;
        let aim = h
            .to_dmx(PanTilt {
                pan_deg: 0.4 * step,
                tilt_deg: 0.0,
            })
            .unwrap();
        assert_eq!(aim.dmx.pan, Some(127));
        assert_eq!(aim.dmx.tilt, Some(32767));
        assert!((aim.dmx_error_deg - 0.4 * step).abs() < 1e-9);
        let aim = h
            .to_dmx(PanTilt {
                pan_deg: 0.6 * step,
                tilt_deg: 0.0,
            })
            .unwrap();
        assert_eq!(aim.dmx.pan, Some(128));
        assert!((aim.dmx_error_deg - 0.4 * step).abs() < 1e-9);
    }

    #[test]
    fn a_value_beyond_the_axis_is_refused() {
        let h = head(axis(540.0, false), axis(270.0, false));
        assert!(matches!(
            h.to_degrees(256, 0),
            Err(AimError::Invalid {
                what: "pan DMX value",
                ..
            })
        ));
        assert!(matches!(
            h.to_degrees(0, 300),
            Err(AimError::Invalid {
                what: "tilt DMX value",
                ..
            })
        ));
    }

    #[test]
    fn an_angle_beyond_the_axis_is_out_of_reach_not_clamped() {
        let h = head(axis(540.0, false), axis(270.0, false));
        let far = PanTilt {
            pan_deg: 0.0,
            tilt_deg: 200.0,
        };
        assert_eq!(
            h.to_dmx(far),
            Err(AimError::Unreachable {
                reason: Reason::OutsideTiltRange
            })
        );
    }

    #[test]
    fn non_finite_angles_are_refused() {
        let h = head(axis(540.0, false), axis(270.0, false));
        assert!(matches!(
            h.to_dmx(PanTilt {
                pan_deg: f64::NAN,
                tilt_deg: 0.0
            }),
            Err(AimError::Invalid { what: "pan", .. })
        ));
    }
}
