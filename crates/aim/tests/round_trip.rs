//! Aim and beam are each other's inverse within 0.1 degree; the DMX values are within half a
//! step (FR-005, FR-006, SC-001, SC-002).
#![cfg(test)]

mod common;

use aim::{Head, PanTilt};
use common::{calibration, fixture, moving_head, orientation, position};
use proptest::prelude::*;

/// A head, a reachable point (the beam of a random pan and tilt within range, at a random
/// distance) and a random current pan and tilt within range.
fn case(fine: bool) -> impl Strategy<Value = (Head, aim::Vec3, PanTilt)> {
    (
        position(),
        orientation(),
        calibration(),
        (0.0..=1.0, 0.0..=1.0, 0.0..=1.0, 0.0..=1.0),
        0.1..15.0,
        (-360.0..=360.0, -360.0..=360.0),
        (any::<bool>(), any::<bool>()),
    )
        .prop_map(
            move |(at, ypr, mut calibration, f, distance, offsets, inverts)| {
                let mut profile = moving_head(fine);
                if !fine {
                    calibration.pan_reference = calibration.pan_reference.map(|r| r % 256);
                    calibration.tilt_reference = calibration.tilt_reference.map(|r| r % 256);
                }
                profile.calibration = calibration;
                let mut fx = fixture(&profile, at, ypr);
                fx.pan_offset_deg = offsets.0;
                fx.tilt_offset_deg = offsets.1;
                fx.invert_pan = inverts.0;
                fx.invert_tilt = inverts.1;
                let head = Head::new(&fx, &profile).unwrap();
                let within = |limits: Option<(f64, f64)>, t: f64| {
                    let (lo, hi) = limits.unwrap();
                    lo + (hi - lo) * t
                };
                let pan_tilt = PanTilt {
                    pan_deg: within(head.pan_limits_deg(), f.0),
                    tilt_deg: within(head.tilt_limits_deg(), f.1),
                };
                let current = PanTilt {
                    pan_deg: within(head.pan_limits_deg(), f.2),
                    tilt_deg: within(head.tilt_limits_deg(), f.3),
                };
                let beam = head.beam(pan_tilt).unwrap();
                (head, beam.start + beam.direction * distance, current)
            },
        )
}

fn check(
    head: &Head,
    target: aim::Vec3,
    current: PanTilt,
    half_step_deg: f64,
) -> Result<(), TestCaseError> {
    let aim = head
        .aim_at(target, current)
        .map_err(|e| TestCaseError::fail(e.to_string()))?;
    let beam = head.beam(aim.pan_tilt).unwrap();
    let off = beam.direction.angle_deg(target - beam.start);
    prop_assert!(off <= 0.1, "{off} degrees off");
    prop_assert!(
        aim.dmx_error_deg <= half_step_deg + 1e-9,
        "{}",
        aim.dmx_error_deg
    );
    let back = head
        .to_degrees(aim.dmx.pan.unwrap(), aim.dmx.tilt.unwrap())
        .unwrap();
    let error = (back.pan_deg - aim.pan_tilt.pan_deg)
        .abs()
        .max((back.tilt_deg - aim.pan_tilt.tilt_deg).abs());
    prop_assert!(error <= half_step_deg + 1e-9, "{error}");
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn aim_then_beam_passes_through_the_point_with_fine_channels((head, target, current) in case(true)) {
        // Half a 16-bit step of the 540 degree pan: about 0.004 degrees.
        check(&head, target, current, 540.0 / 65535.0 / 2.0)?;
    }

    #[test]
    fn aim_then_beam_passes_through_the_point_coarse_only((head, target, current) in case(false)) {
        // Half an 8-bit step of the 540 degree pan: about 1.06 degrees.
        check(&head, target, current, 540.0 / 255.0 / 2.0)?;
    }
}
