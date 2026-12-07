//! Aiming at a point: nearest pair, flip, ties, out of reach (FR-003, FR-004, FR-006; spec US2
//! scenarios 1 to 4 and the edge cases).
#![cfg(test)]

mod common;

use aim::{AimError, Head, Reason};
use common::{assert_direction, dir, fixture, moving_head, par, pt, standing, v};

#[test]
fn a_point_below_a_hanging_head_gives_tilt_0() {
    let profile = moving_head(true);
    let head = Head::new(
        &fixture(&profile, (1.0, 2.0, 3.0), (0.0, 180.0, 0.0)),
        &profile,
    )
    .unwrap();
    let target = v(1.0, 2.0, 0.0);
    let aim = head.aim_at(target, pt(0.0, 0.0)).unwrap();
    assert!(aim.pan_tilt.tilt_deg.abs() < 1e-9, "{aim:?}");
    let beam = head.beam(aim.pan_tilt).unwrap();
    assert_direction(beam.direction, target - beam.start, 0.1);
}

#[test]
fn of_minus_100_and_260_the_pan_nearest_200_wins() {
    // Azimuth −100, elevation 30: pans −100 and +260 at tilt −60; the flip is pan 80, tilt 60.
    let head = standing(&moving_head(true));
    let target = dir(-100.0, 30.0) * 5.0;
    let aim = head.aim_at(target, pt(200.0, -60.0)).unwrap();
    assert!((aim.pan_tilt.pan_deg - 260.0).abs() < 1e-9, "{aim:?}");
    assert!((aim.pan_tilt.tilt_deg - -60.0).abs() < 1e-9, "{aim:?}");
    let aim = head.aim_at(target, pt(-150.0, -60.0)).unwrap();
    assert!((aim.pan_tilt.pan_deg - -100.0).abs() < 1e-9, "{aim:?}");
}

#[test]
fn the_flip_wins_when_it_is_nearer() {
    let head = standing(&moving_head(true));
    let target = dir(-100.0, 30.0) * 5.0;
    let aim = head.aim_at(target, pt(70.0, 50.0)).unwrap();
    assert!((aim.pan_tilt.pan_deg - 80.0).abs() < 1e-9, "{aim:?}");
    assert!((aim.pan_tilt.tilt_deg - 60.0).abs() < 1e-9, "{aim:?}");
}

#[test]
fn a_tie_goes_to_the_pan_nearest_the_middle() {
    // Azimuth 100 on the base plane: pans 100 and −260 at tilt −90, both 180 from the current
    // pan −80; the flip (pan −80, tilt 90) moves tilt 190.
    let head = standing(&moving_head(true));
    let aim = head
        .aim_at(dir(100.0, 0.0) * 4.0, pt(-80.0, -100.0))
        .unwrap();
    assert!((aim.pan_tilt.pan_deg - 100.0).abs() < 1e-9, "{aim:?}");
}

#[test]
fn a_point_outside_the_tilt_range_is_an_error_without_an_aim() {
    // Tilt ±135 reaches elevations −45 to 225; −60 and its flip 240 are outside.
    let head = standing(&moving_head(true));
    assert_eq!(
        head.aim_at(dir(0.0, -60.0) * 3.0, pt(0.0, 0.0)),
        Err(AimError::Unreachable {
            reason: Reason::OutsideTiltRange
        })
    );
}

#[test]
fn a_point_outside_the_pan_range_names_the_pan_range() {
    // Pan ±90; tilt 0 to 90 from DMX 0. Azimuth 180 at elevation 100 needs pan 180 at tilt 10,
    // or the flip: pan 0 at tilt −10. Neither is in range.
    let mut profile = moving_head(true);
    profile.pan.as_mut().unwrap().range_deg = 180.0;
    profile.tilt.as_mut().unwrap().range_deg = 90.0;
    profile.calibration.tilt_reference = Some(0);
    let head = standing(&profile);
    assert_eq!(
        head.aim_at(dir(180.0, 100.0) * 3.0, pt(0.0, 0.0)),
        Err(AimError::Unreachable {
            reason: Reason::OutsidePanRange
        })
    );
}

#[test]
fn a_coarse_only_head_reports_the_dmx_error_up_to_half_a_step() {
    let head = standing(&moving_head(false));
    let half_pan_step = 540.0 / 255.0 / 2.0;
    let mut largest: f64 = 0.0;
    for i in 0..200 {
        let a = f64::from(i) * 7.3 - 180.0;
        let aim = head.aim_at(dir(a, 20.0) * 5.0, pt(0.0, 0.0)).unwrap();
        assert!(aim.dmx_error_deg <= half_pan_step + 1e-9, "{aim:?}");
        let back = head
            .to_degrees(aim.dmx.pan.unwrap(), aim.dmx.tilt.unwrap())
            .unwrap();
        assert!((back.pan_deg - aim.pan_tilt.pan_deg).abs() <= aim.dmx_error_deg + 1e-9);
        assert!((back.tilt_deg - aim.pan_tilt.tilt_deg).abs() <= aim.dmx_error_deg + 1e-9);
        largest = largest.max(aim.dmx_error_deg);
    }
    assert!(
        largest > half_pan_step / 2.0,
        "the error is reported: {largest}"
    );
}

#[test]
fn a_point_at_the_head_has_no_direction() {
    let head = standing(&moving_head(true));
    assert_eq!(
        head.aim_at(v(0.0005, 0.0, 0.0), pt(0.0, 0.0)),
        Err(AimError::Unreachable {
            reason: Reason::AtHead
        })
    );
}

#[test]
fn a_point_on_the_pan_axis_keeps_the_current_pan() {
    let head = standing(&moving_head(true));
    let aim = head.aim_at(v(0.0, 0.0, 5.0), pt(123.0, 10.0)).unwrap();
    assert!((aim.pan_tilt.pan_deg - 123.0).abs() < 1e-9, "{aim:?}");
    assert!(aim.pan_tilt.tilt_deg.abs() < 1e-9, "{aim:?}");
}

#[test]
fn a_head_without_pan_and_tilt_cannot_be_aimed() {
    assert_eq!(
        standing(&par()).aim_at(v(1.0, 0.0, 0.0), pt(0.0, 0.0)),
        Err(AimError::NoPanTilt)
    );
}
