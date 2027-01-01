//! Shared helpers for the safety tests: venues, zones, a simulated head with lag and `proptest`
//! strategies.
#![allow(dead_code)]

use aim::{Head, PanTilt, ZoneHit, beam_hits_zone};
use proptest::prelude::*;
use safety::{Millis, Request, SafetyCheck};
use venue::{
    AngleRange, Axis, Beam, BeamShape, BlackoutStage, Calibration, Channel, DarkValue, Fixture,
    Function, Id, Kind, Motion, Orientation, Point2, Point3, Profile, ProgramKind, ProgramRange,
    RawAddress, Room, Rule, SafetySettings, Shape, Size, StoredRule, Venue, VenueParts, Zone,
};

/// One update at 44 Hz, rounded up.
pub const FRAME_MS: Millis = 23;

/// Random cases per property test: 10,000 (SC-001, SC-002) in every test run. A coverage build
/// (`cfg(coverage)`, set by `cargo llvm-cov`) only records which lines run and takes 256, so
/// the instrumented run stays short; the test and safety stages run the full count (owner,
/// 2026-12-09).
pub const CASES: u32 = if cfg!(coverage) { 256 } else { 10_000 };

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

/// Channels of [`moving_head`]: pan 1 and 2, tilt 3 and 4, dimmer 5, program 6, reset 7.
pub const PAN: u16 = 1;
pub const TILT: u16 = 3;
pub const DIMMER: u16 = 5;
pub const PROGRAM: u16 = 6;
pub const RESET: u16 = 7;

/// A moving head: pan 540 and tilt 270 with fine channels, a dimmer dark at 0, a program
/// channel (8 to 255 start a program), a reset channel (200 to 255), a 15 degree beam with a
/// 5 degree margin.
pub fn moving_head(name: &str) -> Profile {
    Profile {
        id: id(name),
        name: name.into(),
        manufacturer: "Test".into(),
        mode: "7ch".into(),
        source: None,
        kind: Kind::MovingHead,
        channel_count: 7,
        channels: vec![
            channel(1, Function::Pan),
            channel(2, Function::PanFine),
            channel(3, Function::Tilt),
            channel(4, Function::TiltFine),
            channel(5, Function::Dimmer),
            channel(6, Function::Macro),
            channel(7, Function::Reset),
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
        program_ranges: vec![
            ProgramRange {
                channel: 6,
                min: 8,
                max: 255,
                kind: ProgramKind::Program,
            },
            ProgramRange {
                channel: 7,
                min: 200,
                max: 255,
                kind: ProgramKind::Reset,
            },
        ],
        parts: Vec::new(),
        calibration: Calibration::default(),
        motion: None,
        dimmer_response_ms: None,
    }
}

/// A moving head with a head speed and a dimmer response time.
pub fn fast_head(name: &str, pan: f64, tilt: f64, response_ms: u32) -> Profile {
    let mut profile = moving_head(name);
    profile.motion = Some(Motion {
        pan_deg_per_s: Some(pan),
        tilt_deg_per_s: Some(tilt),
    });
    profile.dimmer_response_ms = Some(response_ms);
    profile
}

/// A moving head without dimmer or shutter: its dark values are red, green and blue at 0
/// (channels 5, 6, 7).
pub fn rgb_head(name: &str) -> Profile {
    let mut profile = moving_head(name);
    profile.channels[4] = channel(5, Function::Red);
    profile.channels[5] = channel(6, Function::Green);
    profile.channels[6] = channel(7, Function::Blue);
    profile.dark = [5, 6, 7]
        .map(|channel| DarkValue { channel, value: 0 })
        .to_vec();
    profile.program_ranges.clear();
    profile
}

/// A moving head whose dimmer is dark at 255.
pub fn inverted_dimmer_head(name: &str) -> Profile {
    let mut profile = moving_head(name);
    profile.dark[0].value = 255;
    profile
}

/// A PAR: dimmer 1, red 2, green 3, blue 4; no pan and tilt.
pub fn par(name: &str) -> Profile {
    let mut profile = moving_head(name);
    profile.kind = Kind::Par;
    profile.channel_count = 4;
    profile.channels = vec![
        channel(1, Function::Dimmer),
        channel(2, Function::Red),
        channel(3, Function::Green),
        channel(4, Function::Blue),
    ];
    profile.pan = None;
    profile.tilt = None;
    profile.dark = vec![DarkValue {
        channel: 1,
        value: 0,
    }];
    profile.program_ranges.clear();
    profile
}

/// A laser: never driven.
pub fn laser(name: &str) -> Profile {
    let mut profile = par(name);
    profile.kind = Kind::Laser;
    profile
}

/// A fixture of `profile` at a channel, hanging at 3 m base up: pan 0 and tilt 0 point straight
/// down.
pub fn hanging(name: &str, profile: &Profile, channel: u16) -> Fixture {
    placed(name, profile, channel, (0.0, 0.0, 3.0), (0.0, 180.0, 0.0))
}

/// A fixture of `profile` at a channel, a position and yaw, pitch and roll.
pub fn placed(
    name: &str,
    profile: &Profile,
    channel: u16,
    at: (f64, f64, f64),
    ypr: (f64, f64, f64),
) -> Fixture {
    Fixture {
        id: id(name),
        name: name.into(),
        profile: profile.id.clone(),
        address: RawAddress {
            universe: 1,
            channel,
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

/// A box zone.
pub fn box_zone(name: &str, min: (f64, f64, f64), max: (f64, f64, f64), rule: Rule) -> Zone {
    Zone {
        id: id(name),
        name: name.into(),
        shape: Shape::Box {
            min: Point3 {
                x: min.0,
                y: min.1,
                z: min.2,
            },
            max: Point3 {
                x: max.0,
                y: max.1,
                z: max.2,
            },
        },
        rule: StoredRule::Known(rule),
    }
}

/// A prism zone on a triangle.
pub fn prism_zone(name: &str, floor: [(f64, f64); 3], z: (f64, f64), rule: Rule) -> Zone {
    Zone {
        id: id(name),
        name: name.into(),
        shape: Shape::Prism {
            floor: floor.iter().map(|&(x, y)| Point2 { x, y }).collect(),
            z_min: z.0,
            z_max: z.1,
        },
        rule: StoredRule::Known(rule),
    }
}

/// A 20 by 20 m room, 6 m high, centred on the origin.
pub fn room() -> Room {
    let p = |x, y| Point2 { x, y };
    Room {
        name: "Room".into(),
        size: Size {
            width: 20.0,
            depth: 20.0,
            height: 6.0,
        },
        floor: vec![
            p(-10.0, -10.0),
            p(10.0, -10.0),
            p(10.0, 10.0),
            p(-10.0, 10.0),
        ],
    }
}

/// A venue of these profiles, fixtures and zones, protection on, hard blackout on a fault.
pub fn venue(profiles: Vec<Profile>, fixtures: Vec<Fixture>, zones: Vec<Zone>) -> Venue {
    venue_with(profiles, fixtures, zones, SafetySettings::default())
}

pub fn venue_with(
    profiles: Vec<Profile>,
    fixtures: Vec<Fixture>,
    zones: Vec<Zone>,
    safety: SafetySettings,
) -> Venue {
    Venue::build(VenueParts {
        id: id("venue"),
        name: "Venue".into(),
        profiles,
        fixtures,
        groups: Vec::new(),
        room: Some(room()),
        zones: Some(zones),
        safety,
    })
}

/// Settings with the fault stage normal.
pub fn normal_on_fault() -> SafetySettings {
    SafetySettings {
        zone_protection: true,
        fault_blackout: BlackoutStage::Normal,
        steps: false,
    }
}

/// A zone straight under a head that hangs at the origin: its beam at pan 0, tilt 0 lands in it.
pub fn under(name: &str, rule: Rule) -> Zone {
    box_zone(name, (-0.5, -0.5, 0.0), (0.5, 0.5, 0.5), rule)
}

/// A zone off to one side, far from the beam at pan 0, tilt 0.
pub fn aside(name: &str, rule: Rule) -> Zone {
    box_zone(name, (4.0, -0.5, 0.0), (5.0, 0.5, 1.0), rule)
}

/// A request for one head at `first`: pan and tilt in 16 bit, the dimmer.
pub fn aim_request(request: &mut Request, first: u16, pan: u16, tilt: u16, dimmer: u8) {
    let [pc, pf] = pan.to_be_bytes();
    let [tc, tf] = tilt.to_be_bytes();
    for (offset, value) in [(0, pc), (1, pf), (2, tc), (3, tf), (4, dimmer)] {
        request.set(first + offset, value);
    }
}

/// The 16 bit value of an axis in a frame.
pub fn axis(slots: &[u8; 512], coarse: u16) -> u16 {
    let i = usize::from(coarse) - 1;
    u16::from_be_bytes([slots[i], slots[i + 1]])
}

/// The DMX value of an angle on an axis of 540 (pan) or 270 (tilt) degrees with the default
/// calibration (reference in the middle).
pub fn dmx(degrees: f64, range: f64) -> u16 {
    let value = 32767.0 + degrees / range * 65535.0;
    value.round().clamp(0.0, 65535.0) as u16
}

/// The degrees of a 16 bit value on an axis of `range` degrees.
pub fn degrees(value: u16, range: f64) -> f64 {
    (f64::from(value) - 32767.0) / 65535.0 * range
}

/// A head as the lights see it: it follows the last pan and tilt it received at its own speed
/// per axis, and its light goes dark a response time after the dark value arrives; a value other
/// than the dark value lights it at once (the worst case).
#[derive(Debug, Clone)]
pub struct SimHead {
    pub head: Head,
    /// The first channel of the fixture.
    pub first: u16,
    pub at: PanTilt,
    pub goal: PanTilt,
    /// Degrees per second, per axis.
    pub pan_speed: f64,
    pub tilt_speed: f64,
    /// From the dark value to a dark light.
    pub response_ms: Millis,
    pub lit: bool,
    dark_from: Option<Millis>,
    /// Time of the last update.
    pub time: Millis,
    /// Frames received.
    pub received: u32,
}

impl SimHead {
    pub fn new(
        fixture: &Fixture,
        profile: &Profile,
        speeds: (f64, f64),
        response_ms: Millis,
    ) -> Self {
        let zero = PanTilt {
            pan_deg: 0.0,
            tilt_deg: 0.0,
        };
        Self {
            head: Head::new(fixture, profile).unwrap(),
            first: fixture.address.channel,
            at: zero,
            goal: zero,
            pan_speed: speeds.0,
            tilt_speed: speeds.1,
            response_ms,
            lit: false,
            dark_from: None,
            time: 0,
            received: 0,
        }
    }

    /// The light and the head move on to `time`.
    pub fn advance(&mut self, time: Millis) {
        let dt = (time.saturating_sub(self.time)) as f64 / 1000.0;
        let step = |from: f64, to: f64, speed: f64| {
            let reach = speed * dt;
            if (to - from).abs() <= reach {
                to
            } else {
                from + reach.copysign(to - from)
            }
        };
        self.at.pan_deg = step(self.at.pan_deg, self.goal.pan_deg, self.pan_speed);
        self.at.tilt_deg = step(self.at.tilt_deg, self.goal.tilt_deg, self.tilt_speed);
        if let Some(from) = self.dark_from
            && time >= from + self.response_ms
        {
            self.lit = false;
        }
        self.time = time;
    }

    /// The head receives a frame at `time`.
    pub fn receive(&mut self, slots: &[u8; 512], time: Millis, dark_value: u8) {
        self.advance(time);
        self.received += 1;
        let pan = axis(slots, self.first);
        let tilt = axis(slots, self.first + 2);
        self.goal = self.head.to_degrees(pan, tilt).unwrap();
        let dimmer = slots[usize::from(self.first + 4) - 1];
        if dimmer == dark_value {
            if self.lit && self.dark_from.is_none() {
                self.dark_from = Some(time);
            }
            if self.response_ms == 0 {
                self.lit = false;
            }
        } else {
            self.lit = true;
            self.dark_from = None;
        }
    }

    /// Puts the head at its goal at once: a head that is already where the first frame aims.
    pub fn arrive(&mut self) {
        self.at = self.goal;
    }

    /// Puts the head at `at`, standing still, before any frame: a position the check does not
    /// know.
    pub fn place(&mut self, at: PanTilt) {
        self.at = at;
        self.goal = at;
    }

    /// True while the head moves toward its goal.
    pub fn moving(&self) -> bool {
        self.at != self.goal
    }

    /// The longest time, at least 1 ms, in which the moving head turns at most [`LOOK_DEG`] on
    /// each axis.
    fn look_step(&self) -> Millis {
        let fastest = self.pan_speed.max(self.tilt_speed);
        if fastest > 0.0 {
            ((LOOK_DEG * 1000.0 / fastest).floor() as Millis).max(1)
        } else {
            FRAME_MS
        }
    }

    /// True when the beam at the head's position can reach the zone.
    pub fn reaches(&self, zone: &Zone) -> bool {
        let beam = self.head.beam(self.at).unwrap();
        beam_hits_zone(&beam, &zone.shape) == ZoneHit::Hit
    }
}

/// Degrees a moving simulated head turns at most, per axis, between two looks of [`Run`]: far
/// below the 15 degree beam, so a beam cannot cross a zone between two looks unseen.
pub const LOOK_DEG: f64 = 1.0;

/// Runs a check frame by frame: each frame reaches the simulated head up to one update late, and
/// the head is looked at whenever it has turned [`LOOK_DEG`], when a frame arrives and at the end
/// of each frame.
pub struct Run {
    pub check: SafetyCheck,
    pub sim: SimHead,
    pub time: Millis,
    pub dark_value: u8,
}

impl Run {
    /// One frame of a request, reaching the head `late` ms after it goes out (at most
    /// [`FRAME_MS`], so frames keep their order); `look` sees the head and the time.
    pub fn frame(
        &mut self,
        request: &Request,
        late: Millis,
        mut look: impl FnMut(&SimHead, Millis),
    ) {
        assert!(late <= FRAME_MS, "a frame is at most one update late");
        let (frame, _) = self.check.check(request, self.time);
        let slots = *frame.slots();
        let arrives = self.time + late;
        self.watch(arrives, &mut look);
        self.sim.receive(&slots, arrives, self.dark_value);
        look(&self.sim, arrives);
        self.time += FRAME_MS;
        self.watch(self.time, &mut look);
    }

    /// The head moves on to `until`, looked at every [`LOOK_DEG`] while it moves. A head that
    /// stands still keeps its beam, and its light only goes out, so one look at `until` is enough.
    fn watch(&mut self, until: Millis, look: &mut impl FnMut(&SimHead, Millis)) {
        while self.sim.time < until {
            let next = if self.sim.moving() {
                (self.sim.time + self.sim.look_step()).min(until)
            } else {
                until
            };
            self.sim.advance(next);
            look(&self.sim, next);
        }
    }
}

/// A head mounting in a 20 m room: position and yaw, pitch and roll.
pub fn mounting() -> impl Strategy<Value = ((f64, f64, f64), (f64, f64, f64))> {
    (
        (-3.0..3.0, -3.0..3.0, 2.0..5.0),
        (
            -180.0..180.0,
            prop_oneof![Just(0.0), Just(180.0), -180.0..180.0],
            -30.0..30.0,
        ),
    )
}

/// A box zone within 6 m of the centre, at least 0.3 m on each side.
pub fn zone_box() -> impl Strategy<Value = ((f64, f64, f64), (f64, f64, f64))> {
    (
        (-6.0..5.0, -6.0..5.0, 0.0..4.0),
        (0.3..2.0, 0.3..2.0, 0.3..2.0),
    )
        .prop_map(|(min, size): ((f64, f64, f64), (f64, f64, f64))| {
            (min, (min.0 + size.0, min.1 + size.1, min.2 + size.2))
        })
}

pub fn rule() -> impl Strategy<Value = Rule> {
    prop_oneof![Just(Rule::Dark), Just(Rule::KeepOut), Just(Rule::Both)]
}

/// One step of a show: pan and tilt anywhere, the dimmer mostly up, held 1 to 60 frames.
pub fn show_step() -> impl Strategy<Value = (u16, u16, u8, u32)> {
    (
        any::<u16>(),
        any::<u16>(),
        prop_oneof![3 => Just(255u8), 1 => any::<u8>()],
        1u32..60,
    )
}
