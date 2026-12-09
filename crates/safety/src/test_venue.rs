//! Builders for the unit tests of this crate.

use venue::{
    AngleRange, Axis, Beam, BeamShape, Calibration, Channel, DarkValue, Fixture, Function, Id,
    Kind, Orientation, Point3, Profile, RawAddress,
};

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

/// A moving head: pan 540 and tilt 270 with fine channels, dimmer on channel 5, a 15 degree
/// beam with a 5 degree margin.
pub(crate) fn moving_head() -> Profile {
    Profile {
        id: Id::new("head").unwrap(),
        name: "Head".into(),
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
            fine: Some(2),
            range_deg: 540.0,
        }),
        tilt: Some(Axis {
            coarse: 3,
            fine: Some(4),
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

/// A fixture of `profile` hanging at 3 m, base up, so pan 0 and tilt 0 point straight down.
pub(crate) fn hanging(profile: &Profile) -> Fixture {
    Fixture {
        id: Id::new("fx").unwrap(),
        name: "Fixture".into(),
        profile: profile.id.clone(),
        address: RawAddress {
            universe: 1,
            channel: 1,
        },
        position: Point3 {
            x: 0.0,
            y: 0.0,
            z: 3.0,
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
        default_wait_ms: venue::DEFAULT_WAIT_MS,
        zone_protection: true,
    }
}
