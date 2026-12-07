//! The profile calibration sets how a make points; a placed fixture takes it and adds its own
//! offsets and invert flags (FR-013, FR-014; spec US1 scenarios 3 and 4).
#![cfg(test)]

mod common;

use aim::Head;
use common::{assert_direction, dir, fixture, moving_head, pt, standing, v};
use venue::{AxisDirection, Calibration, Profile};

const TOLERANCE: f64 = 0.1;

/// The Beamz of data-model.md: at DMX 0 and 0 the beam runs to the housing front, horizontal.
fn beamz() -> Profile {
    let mut profile = moving_head(true);
    profile.calibration = Calibration {
        pan_reference: Some(0),
        tilt_reference: Some(0),
        front_deg: 0.0,
        up_deg: 0.0,
        pan_direction: AxisDirection::Normal,
        tilt_direction: AxisDirection::Normal,
    };
    profile
}

#[test]
fn the_beamz_points_to_the_housing_front_at_dmx_0() {
    let head = standing(&beamz());
    let at = head.to_degrees(0, 0).unwrap();
    assert_eq!(at, pt(0.0, 0.0));
    assert_direction(
        head.beam(at).unwrap().direction,
        v(1.0, 0.0, 0.0),
        TOLERANCE,
    );
    // Hanging: pitch 180 about `y` turns the housing front `x` to room `−x`.
    let profile = beamz();
    let hanging = Head::new(
        &fixture(&profile, (0.0, 0.0, 3.0), (0.0, 180.0, 0.0)),
        &profile,
    )
    .unwrap();
    assert_direction(
        hanging.beam(at).unwrap().direction,
        v(-1.0, 0.0, 0.0),
        TOLERANCE,
    );
}

#[test]
fn a_head_that_points_left_differs_from_the_beamz_by_90_degrees() {
    let mut left = beamz();
    left.calibration.front_deg = 90.0;
    let beamz_beam = standing(&beamz()).beam(pt(0.0, 0.0)).unwrap();
    let left_beam = standing(&left).beam(pt(0.0, 0.0)).unwrap();
    assert_direction(left_beam.direction, v(0.0, 1.0, 0.0), TOLERANCE);
    assert!((beamz_beam.direction.angle_deg(left_beam.direction) - 90.0).abs() < TOLERANCE);
    // The same 90 degrees holds at any pan.
    for pan in [-200.0, -45.0, 30.0, 250.0] {
        let a = standing(&beamz()).beam(pt(pan, 0.0)).unwrap().direction;
        let b = standing(&left).beam(pt(pan, 0.0)).unwrap().direction;
        assert_direction(b, v(-a.y, a.x, a.z), TOLERANCE);
    }
}

#[test]
fn a_180_degree_front_points_backwards() {
    let mut back = beamz();
    back.calibration.front_deg = 180.0;
    assert_direction(
        standing(&back).beam(pt(0.0, 0.0)).unwrap().direction,
        v(-1.0, 0.0, 0.0),
        TOLERANCE,
    );
}

#[test]
fn mirrored_axes_turn_the_other_way() {
    let normal = standing(&beamz());
    let mut profile = beamz();
    profile.calibration.pan_direction = AxisDirection::Mirrored;
    let mirrored_pan = standing(&profile);
    assert_direction(
        normal.beam(pt(30.0, 0.0)).unwrap().direction,
        dir(30.0, 0.0),
        TOLERANCE,
    );
    assert_direction(
        mirrored_pan.beam(pt(30.0, 0.0)).unwrap().direction,
        dir(-30.0, 0.0),
        TOLERANCE,
    );
    let mut profile = beamz();
    profile.calibration.tilt_direction = AxisDirection::Mirrored;
    let mirrored_tilt = standing(&profile);
    assert_direction(
        normal.beam(pt(0.0, 30.0)).unwrap().direction,
        dir(0.0, 30.0),
        TOLERANCE,
    );
    assert_direction(
        mirrored_tilt.beam(pt(0.0, 30.0)).unwrap().direction,
        dir(0.0, -30.0),
        TOLERANCE,
    );
}

#[test]
fn the_fixture_offsets_and_invert_flags_apply_on_top_of_the_calibration() {
    let profile = beamz();
    let mut f = fixture(&profile, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    f.pan_offset_deg = 10.0;
    f.invert_pan = true;
    // Azimuth = front + (−1) · (30 + 10).
    let head = Head::new(&f, &profile).unwrap();
    assert_direction(
        head.beam(pt(30.0, 0.0)).unwrap().direction,
        dir(-40.0, 0.0),
        TOLERANCE,
    );
    // A mirrored make and an inverted fixture cancel out.
    let mut mirrored = beamz();
    mirrored.calibration.pan_direction = AxisDirection::Mirrored;
    let head = Head::new(&f, &mirrored).unwrap();
    assert_direction(
        head.beam(pt(30.0, 0.0)).unwrap().direction,
        dir(40.0, 0.0),
        TOLERANCE,
    );
    // Tilt offset with the Beamz: elevation = 0 + (20 + 5).
    let mut f = fixture(&profile, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    f.tilt_offset_deg = 5.0;
    let head = Head::new(&f, &profile).unwrap();
    assert_direction(
        head.beam(pt(0.0, 20.0)).unwrap().direction,
        dir(0.0, 25.0),
        TOLERANCE,
    );
}

#[test]
fn the_placement_turns_the_calibrated_beam() {
    // Yaw 90 turns the Beamz front from room +x to room +y.
    let profile = beamz();
    let head = Head::new(
        &fixture(&profile, (0.0, 0.0, 0.0), (90.0, 0.0, 0.0)),
        &profile,
    )
    .unwrap();
    assert_direction(
        head.beam(pt(0.0, 0.0)).unwrap().direction,
        v(0.0, 1.0, 0.0),
        TOLERANCE,
    );
}
