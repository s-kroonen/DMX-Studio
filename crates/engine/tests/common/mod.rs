//! Venues, a fake clock and strategies for the engine tests.
//!
//! The venue has these fixtures on universe 1, by first channel:
//!
//! | Fixture | Channel | Profile |
//! |---|---|---|
//! | `head` | 1 | dimmer 1, pan 2, pan fine 3, tilt 4, tilt fine 5, speed 6; 90 and 45 degrees/s |
//! | `basic` | 20 | dimmer 1 (default 7), pan 2, tilt 3; no speed, default wait 2 s |
//! | `par-1`, `par-2` | 40, 50 | dimmer 1, red 2, green 3, blue 4 |
//! | `odd` | 60 | shutter with a strobe range 1, haze (custom) 2, colour wheel 3 (default 12) |
//! | `far` | 1 on universe 2 | as `par-1` |
//!
//! Group `left` holds `head` and `par-1`, `right` holds `par-1` and `par-2`, `empty` none.
#![allow(dead_code)]

use engine::{Engine, Function, SLOTS, Target};
use proptest::prelude::*;
use venue::{
    Axis, Channel, Fixture, Function as V, Group, Id, Motion, NamedRange, Orientation, Point3,
    Profile, RawAddress, SafetySettings, Venue, VenueParts,
};

pub fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

pub fn fixture(name: &str) -> Target {
    Target::Fixture(id(name))
}

pub fn group(name: &str) -> Target {
    Target::Group(id(name))
}

fn channel(number: u16, function: V) -> Channel {
    Channel {
        number,
        function,
        label: String::new(),
        default: 0,
        ranges: Vec::new(),
        limit: None,
    }
}

fn profile(name: &str, channels: Vec<Channel>) -> Profile {
    let mut profile: Profile = empty_profile();
    profile.id = id(name);
    profile.channel_count = channels.len() as u16;
    profile.channels = channels;
    profile
}

fn empty_profile() -> Profile {
    Profile {
        id: id("x"),
        name: "Profile".into(),
        manufacturer: "Test".into(),
        mode: "test".into(),
        source: None,
        kind: venue::Kind::Par,
        channel_count: 0,
        channels: Vec::new(),
        pan: None,
        tilt: None,
        beam: venue::Beam::default(),
        dark: vec![venue::DarkValue {
            channel: 1,
            value: 0,
        }],
        program_ranges: Vec::new(),
        parts: Vec::new(),
        calibration: venue::Calibration::default(),
        motion: None,
        dimmer_response_ms: None,
    }
}

fn axis(coarse: u16, fine: Option<u16>, range_deg: f64) -> Option<Axis> {
    Some(Axis {
        coarse,
        fine,
        range_deg,
    })
}

fn profiles() -> Vec<Profile> {
    let mut head = profile(
        "head",
        vec![
            channel(1, V::Dimmer),
            channel(2, V::Pan),
            channel(3, V::PanFine),
            channel(4, V::Tilt),
            channel(5, V::TiltFine),
            channel(6, V::PanTiltSpeed),
        ],
    );
    head.pan = axis(2, Some(3), 540.0);
    head.tilt = axis(4, Some(5), 270.0);
    head.motion = Some(Motion {
        pan_deg_per_s: Some(90.0),
        tilt_deg_per_s: Some(45.0),
    });
    let mut basic = profile(
        "basic",
        vec![
            channel(1, V::Dimmer),
            channel(2, V::Pan),
            channel(3, V::Tilt),
        ],
    );
    basic.channels[0].default = 7;
    basic.pan = axis(2, None, 540.0);
    basic.tilt = axis(3, None, 270.0);
    let par = profile(
        "par",
        vec![
            channel(1, V::Dimmer),
            channel(2, V::Red),
            channel(3, V::Green),
            channel(4, V::Blue),
        ],
    );
    let mut odd = profile(
        "odd",
        vec![
            channel(1, V::Shutter),
            channel(2, V::Custom),
            channel(3, V::ColorWheel),
        ],
    );
    let range = |label: &str, function, min, max| NamedRange {
        label: label.into(),
        function,
        min,
        max,
    };
    odd.channels[0].ranges = vec![
        range("closed", None, 0, 9),
        range("strobe", Some(V::Strobe), 100, 200),
    ];
    odd.channels[1].label = "haze".into();
    odd.channels[2].default = 12;
    vec![head, basic, par, odd]
}

fn placed(name: &str, profile: &str, universe: u16, channel: u16) -> Fixture {
    Fixture {
        id: id(name),
        name: name.into(),
        profile: id(profile),
        address: RawAddress { universe, channel },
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
        default_wait_ms: 2_000,
        zone_protection: true,
    }
}

fn grouped(name: &str, fixtures: &[&str]) -> Group {
    Group {
        id: id(name),
        name: name.into(),
        color: "#ff0000".into(),
        fixtures: fixtures.iter().map(|name| id(name)).collect(),
    }
}

/// The parts of the venue above.
pub fn parts() -> VenueParts {
    VenueParts {
        id: id("venue"),
        name: "Venue".into(),
        profiles: profiles(),
        fixtures: vec![
            placed("head", "head", 1, 1),
            placed("basic", "basic", 1, 20),
            placed("par-1", "par", 1, 40),
            placed("par-2", "par", 1, 50),
            placed("odd", "odd", 1, 60),
            placed("far", "par", 2, 1),
        ],
        groups: vec![
            grouped("left", &["head", "par-1"]),
            grouped("right", &["par-1", "par-2"]),
            grouped("empty", &[]),
        ],
        room: None,
        zones: Some(Vec::new()),
        safety: SafetySettings::default(),
    }
}

pub fn engine() -> Engine {
    Engine::new(Venue::build(parts()))
}

/// The value of a DMX channel, from 1, in the next request.
pub fn sent(engine: &mut Engine, channel: usize) -> u8 {
    engine.update(0)[channel - 1]
}

/// The channels, from 1, that differ from a new engine for the same venue, with their value.
pub fn changed(engine: &mut Engine) -> Vec<(usize, u8)> {
    let base = *Engine::new(engine.venue().clone()).update(0);
    let now: [u8; SLOTS] = *engine.update(0);
    (1..)
        .zip(base.iter().zip(now))
        .filter(|(_, (before, after))| *before != after)
        .map(|(channel, (_, after))| (channel, after))
        .collect()
}

/// A clock in microseconds that moves only when told to.
#[derive(Debug, Default)]
pub struct FakeClock(pub u64);

impl FakeClock {
    pub fn advance(&mut self, micros: u64) -> u64 {
        self.0 += micros;
        self.0
    }
}

/// Any target of the venue.
pub fn any_target() -> impl Strategy<Value = Target> {
    prop::sample::select(vec![
        fixture("head"),
        fixture("basic"),
        fixture("par-1"),
        fixture("par-2"),
        fixture("odd"),
        group("left"),
        group("right"),
    ])
}

/// Any function with a value in its range.
pub fn any_value() -> impl Strategy<Value = (Function, u16)> {
    let functions = vec![
        Function::Dimmer,
        Function::Red,
        Function::Green,
        Function::Strobe,
        Function::Pan,
        Function::Tilt,
        Function::Custom("haze".into()),
        Function::Channel(1),
    ];
    (prop::sample::select(functions), any::<u16>()).prop_map(|(function, value)| {
        let value = value.min(function.max());
        (function, value)
    })
}

/// A new pan and tilt.
pub fn any_move() -> impl Strategy<Value = (u16, u16)> {
    (any::<u16>(), any::<u16>())
}
