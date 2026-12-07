//! Floor, ceiling and wall heads and a PAR against hand-computed directions (FR-001, FR-007,
//! FR-009, FR-012, SC-004; spec US1 scenarios 1, 2, 5, 6 and 7).
#![cfg(test)]

mod common;

use aim::Head;
use common::{assert_direction, dir, fixture, moving_head, par, pt, standing, v};

const TOLERANCE: f64 = 0.1;

#[test]
fn a_floor_head_at_the_reference_points_up() {
    let beam = standing(&moving_head(true)).beam(pt(0.0, 0.0)).unwrap();
    assert_direction(beam.direction, v(0.0, 0.0, 1.0), TOLERANCE);
    assert_eq!(beam.start, v(0.0, 0.0, 0.0));
    assert_eq!(beam.half_angle_deg, 7.5 + 5.0);
}

#[test]
fn a_hanging_head_at_the_reference_points_down() {
    let profile = moving_head(true);
    let head = Head::new(
        &fixture(&profile, (1.0, 2.0, 3.0), (0.0, 180.0, 0.0)),
        &profile,
    )
    .unwrap();
    let beam = head.beam(pt(0.0, 0.0)).unwrap();
    assert_direction(beam.direction, v(0.0, 0.0, -1.0), TOLERANCE);
    assert_eq!(beam.start, v(1.0, 2.0, 3.0));
}

#[test]
fn a_wall_head_points_along_its_base_normal_and_tilts_down() {
    // Pitch 90 turns the base normal `z` to the room `x`; tilt −90 lays the beam on the base
    // plane along the housing front `x`, which pitch 90 turns to `−z`.
    let profile = moving_head(true);
    let head = Head::new(
        &fixture(&profile, (0.0, 0.0, 2.0), (0.0, 90.0, 0.0)),
        &profile,
    )
    .unwrap();
    assert_direction(
        head.beam(pt(0.0, 0.0)).unwrap().direction,
        v(1.0, 0.0, 0.0),
        TOLERANCE,
    );
    assert_direction(
        head.beam(pt(0.0, -90.0)).unwrap().direction,
        v(0.0, 0.0, -1.0),
        TOLERANCE,
    );
}

#[test]
fn a_pan_offset_of_10_degrees_turns_the_beam_10_degrees_further() {
    // Default calibration: azimuth = pan + offset, elevation = 90 + tilt.
    let profile = moving_head(true);
    let mut f = fixture(&profile, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    let plain = Head::new(&f, &profile)
        .unwrap()
        .beam(pt(30.0, 45.0))
        .unwrap();
    assert_direction(plain.direction, dir(30.0, 135.0), TOLERANCE);
    f.pan_offset_deg = 10.0;
    let offset = Head::new(&f, &profile)
        .unwrap()
        .beam(pt(30.0, 45.0))
        .unwrap();
    assert_direction(offset.direction, dir(40.0, 135.0), TOLERANCE);
}

#[test]
fn invert_pan_turns_the_beam_the_other_way() {
    let profile = moving_head(true);
    let mut f = fixture(&profile, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    f.invert_pan = true;
    let beam = Head::new(&f, &profile)
        .unwrap()
        .beam(pt(30.0, 45.0))
        .unwrap();
    assert_direction(beam.direction, dir(-30.0, 135.0), TOLERANCE);
    f.invert_pan = false;
    f.invert_tilt = true;
    let beam = Head::new(&f, &profile)
        .unwrap()
        .beam(pt(30.0, 45.0))
        .unwrap();
    assert_direction(beam.direction, dir(30.0, 45.0), TOLERANCE);
}

#[test]
fn moving_head_1_of_the_v1_venue_by_hand() {
    let (venue, _) = venue::import_v1(&common::v1_file()).unwrap();
    let parts = venue.parts();
    let fixture = parts
        .fixtures
        .iter()
        .find(|f| f.name == "Moving Head 1")
        .unwrap();
    let profile = parts
        .profiles
        .iter()
        .find(|p| p.id == fixture.profile)
        .unwrap();
    let head = Head::new(fixture, profile).unwrap();
    // Hanging (pitch 180) at (0.981, 0.239, 0.334); 16-bit axes, reference 32767.
    let middle = head.to_degrees(32767, 32767).unwrap();
    let beam = head.beam(middle).unwrap();
    assert_eq!(beam.start, v(0.981, 0.239, 0.334));
    assert_direction(beam.direction, v(0.0, 0.0, -1.0), TOLERANCE);
    // Tilt 54612 is 21845 / 65535 · 270 = +90 degrees: elevation 180, housing −x, which the
    // hanging placement turns to room +x.
    let tilted = head.to_degrees(32767, 54612).unwrap();
    assert!((tilted.tilt_deg - 90.0).abs() < 1e-9);
    assert_direction(
        head.beam(tilted).unwrap().direction,
        v(1.0, 0.0, 0.0),
        TOLERANCE,
    );
    // Pan 90 as well: housing (0, −1, 0), unchanged by a turn about `y`.
    let beam = head.beam(common::pt(90.0, 90.0)).unwrap();
    assert_direction(beam.direction, v(0.0, -1.0, 0.0), TOLERANCE);
}

#[test]
fn a_par_points_along_its_calibration_turned_by_its_placement() {
    let mut profile = par();
    assert_direction(
        standing(&profile).beam(pt(0.0, 0.0)).unwrap().direction,
        v(0.0, 0.0, 1.0),
        TOLERANCE,
    );
    // Pan and tilt are ignored on a head without them.
    assert_direction(
        standing(&profile).beam(pt(77.0, -12.0)).unwrap().direction,
        v(0.0, 0.0, 1.0),
        TOLERANCE,
    );
    let wall = Head::new(
        &fixture(&profile, (0.0, 0.0, 0.0), (0.0, 90.0, 0.0)),
        &profile,
    )
    .unwrap();
    assert_direction(
        wall.beam(pt(0.0, 0.0)).unwrap().direction,
        v(1.0, 0.0, 0.0),
        TOLERANCE,
    );
    // Beam to the housing left (front 90, up 0); yaw 90 turns housing `y` to room `−x`.
    profile.calibration.front_deg = 90.0;
    profile.calibration.up_deg = 0.0;
    let turned = Head::new(
        &fixture(&profile, (0.0, 0.0, 0.0), (90.0, 0.0, 0.0)),
        &profile,
    )
    .unwrap();
    assert_direction(
        turned.beam(pt(0.0, 0.0)).unwrap().direction,
        v(-1.0, 0.0, 0.0),
        TOLERANCE,
    );
}
