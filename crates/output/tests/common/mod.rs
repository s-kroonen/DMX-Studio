//! A venue for the output tests: one PAR at channel 1 (dimmer 1, red 2, green 3, blue 4) whose
//! dimmer is dark at 0.
#![allow(dead_code)]

use safety::{Request, SafetyCheck};
use venue::{
    AngleRange, Beam, BeamShape, BlackoutStage, Calibration, Channel, DarkValue, Fixture, Function,
    Id, Kind, Orientation, Point2, Point3, Profile, RawAddress, Room, SafetySettings, Size, Venue,
    VenueParts,
};

/// One update at 44 Hz, rounded up.
pub const FRAME_MS: u64 = 23;

fn id(text: &str) -> Id {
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

fn par() -> Profile {
    Profile {
        id: id("par"),
        name: "PAR".into(),
        manufacturer: "Test".into(),
        mode: "4ch".into(),
        source: None,
        kind: Kind::Par,
        channel_count: 4,
        channels: vec![
            channel(1, Function::Dimmer),
            channel(2, Function::Red),
            channel(3, Function::Green),
            channel(4, Function::Blue),
        ],
        pan: None,
        tilt: None,
        beam: Beam {
            shape: BeamShape::Cone,
            angle_deg: AngleRange {
                min: 25.0,
                max: 25.0,
            },
            margin_deg: 5.0,
        },
        dark: vec![DarkValue {
            channel: 1,
            value: 0,
        }],
        program_ranges: Vec::new(),
        parts: Vec::new(),
        calibration: Calibration::default(),
        motion: None,
        dimmer_response_ms: None,
    }
}

/// The venue with blackout at `stage` on a fault.
pub fn venue(stage: BlackoutStage) -> Venue {
    let profile = par();
    let fixture = Fixture {
        id: id("lamp"),
        name: "Lamp".into(),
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
    };
    Venue::build(VenueParts {
        id: id("venue"),
        name: "Venue".into(),
        profiles: vec![profile],
        fixtures: vec![fixture],
        groups: Vec::new(),
        room: Some(Room {
            name: "Room".into(),
            size: Size {
                width: 10.0,
                depth: 10.0,
                height: 4.0,
            },
            floor: [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)]
                .map(|(x, y)| Point2 { x, y })
                .to_vec(),
        }),
        zones: Some(Vec::new()),
        safety: SafetySettings {
            zone_protection: true,
            fault_blackout: stage,
            steps: false,
        },
    })
}

pub fn check(stage: BlackoutStage) -> SafetyCheck {
    SafetyCheck::new(&venue(stage))
}

/// The PAR lit in white.
pub fn lit() -> Request {
    let mut request = Request::new();
    for channel in 1..=4 {
        request.set(channel, 255);
    }
    request
}
