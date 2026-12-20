//! Shared helpers for the aim tests: heads, angle comparison and `proptest` strategies.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use aim::{Head, PanTilt, Vec3};
use proptest::prelude::*;
use venue::{
    AngleRange, Axis, Beam, BeamShape, Calibration, Channel, DarkValue, Fixture, Function, Id,
    Kind, Orientation, Point3, Profile, RawAddress,
};

pub fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

fn channel(number: u16, function: Function) -> Channel {
    Channel {
        number,
        function,
        label: String::new(),
        default: 0,
        ranges: Vec::new(),
        limit: None,
    }
}

/// A moving head with pan 540 and tilt 270, fine channels when `fine`, a 15 degree beam with a
/// 5 degree margin and the default calibration.
pub fn moving_head(fine: bool) -> Profile {
    let fine_of = |n| fine.then_some(n);
    Profile {
        id: id("test-head"),
        name: "Test head".into(),
        manufacturer: "Test".into(),
        mode: "5ch".into(),
        source: None,
        kind: Kind::MovingHead,
        channel_count: 5,
        channels: vec![
            channel(1, Function::Pan),
            channel(2, Function::PanFine),
            channel(3, Function::Tilt),
            channel(4, Function::TiltFine),
            channel(5, Function::Dimmer),
        ],
        pan: Some(Axis {
            coarse: 1,
            fine: fine_of(2),
            range_deg: 540.0,
        }),
        tilt: Some(Axis {
            coarse: 3,
            fine: fine_of(4),
            range_deg: 270.0,
        }),
        beam: Beam {
            shape: BeamShape::Cone,
            angle_deg: AngleRange {
                min: 15.0,
                max: 15.0,
            },
            margin_deg: 5.0,
        },
        dark: vec![DarkValue {
            channel: 5,
            value: 0,
        }],
        program_ranges: Vec::new(),
        parts: Vec::new(),
        calibration: Calibration::default(),
        motion: None,
        dimmer_response_ms: None,
    }
}

/// A PAR without pan and tilt.
pub fn par() -> Profile {
    let mut profile = moving_head(false);
    profile.id = id("test-par");
    profile.kind = Kind::Par;
    profile.channel_count = 1;
    profile.channels = vec![channel(1, Function::Dimmer)];
    profile.pan = None;
    profile.tilt = None;
    profile.dark = vec![DarkValue {
        channel: 1,
        value: 0,
    }];
    profile
}

/// A fixture of `profile` at a position with yaw, pitch and roll.
pub fn fixture(profile: &Profile, at: (f64, f64, f64), ypr: (f64, f64, f64)) -> Fixture {
    Fixture {
        id: id("fx"),
        name: "Fixture".into(),
        profile: profile.id.clone(),
        address: RawAddress {
            universe: 1,
            channel: 1,
        },
        position: Point3 {
            x: at.0,
            y: at.1,
            z: at.2,
        },
        orientation: Orientation {
            yaw_deg: ypr.0,
            pitch_deg: ypr.1,
            roll_deg: ypr.2,
        },
        invert_pan: false,
        invert_tilt: false,
        pan_offset_deg: 0.0,
        tilt_offset_deg: 0.0,
        limits: Vec::new(),
        default_wait_ms: venue::DEFAULT_WAIT_MS,
        zone_protection: true,
    }
}

/// A head of `profile` standing at the origin.
pub fn standing(profile: &Profile) -> Head {
    Head::new(&fixture(profile, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)), profile).unwrap()
}

pub fn pt(pan_deg: f64, tilt_deg: f64) -> PanTilt {
    PanTilt { pan_deg, tilt_deg }
}

pub fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The unit vector at an azimuth from `x` around `z` and an elevation from the `x`–`y` plane.
pub fn dir(azimuth_deg: f64, elevation_deg: f64) -> Vec3 {
    let (sa, ca) = azimuth_deg.to_radians().sin_cos();
    let (se, ce) = elevation_deg.to_radians().sin_cos();
    v(ce * ca, ce * sa, se)
}

/// Asserts that two directions are within `tolerance_deg` of each other.
#[track_caller]
pub fn assert_direction(found: Vec3, expected: Vec3, tolerance_deg: f64) {
    let angle = found.angle_deg(expected);
    assert!(
        angle <= tolerance_deg,
        "{found:?} is {angle} degrees from {expected:?}"
    );
}

/// The v1 venue file in the repository.
pub fn v1_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/research/previous-version/venue-config-2026-11-26.json")
}

/// A position in a 20 m room.
pub fn position() -> impl Strategy<Value = (f64, f64, f64)> {
    (-10.0..10.0, -10.0..10.0, 0.0..10.0)
}

/// Yaw, pitch and roll in −360 ..= 360.
pub fn orientation() -> impl Strategy<Value = (f64, f64, f64)> {
    (-360.0..=360.0, -360.0..=360.0, -360.0..=360.0)
}

/// A calibration with any front and up angle, any directions and references.
pub fn calibration() -> impl Strategy<Value = Calibration> {
    use venue::AxisDirection::{Mirrored, Normal};
    (
        -360.0..=360.0,
        -360.0..=360.0,
        prop::bool::ANY,
        prop::bool::ANY,
        prop::option::of(0u16..=u16::MAX),
        prop::option::of(0u16..=u16::MAX),
    )
        .prop_map(
            |(front_deg, up_deg, pan_mirrored, tilt_mirrored, pan_ref, tilt_ref)| Calibration {
                pan_reference: pan_ref,
                tilt_reference: tilt_ref,
                front_deg,
                up_deg,
                pan_direction: if pan_mirrored { Mirrored } else { Normal },
                tilt_direction: if tilt_mirrored { Mirrored } else { Normal },
            },
        )
}

/// An offset of at least 0.1 m in a random direction, up to 15 m.
pub fn offset() -> impl Strategy<Value = Vec3> {
    (-180.0..180.0, -90.0..=90.0, 0.1..15.0).prop_map(|(a, e, d): (f64, f64, f64)| dir(a, e) * d)
}
