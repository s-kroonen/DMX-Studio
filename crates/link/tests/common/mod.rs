//! Shared helpers for the link tests.
#![allow(dead_code)]

use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use link::{Kind, Message, ReadError, Reason, Sender, read, write};
use venue::{
    BlackoutStage, Fixture, Group, Id, Orientation, Point2, Point3, Profile, RawAddress, Room,
    SafetySettings, Size, VenueParts,
};

pub fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

/// A fresh private folder path that does not exist yet.
pub fn new_folder(name: &str) -> PathBuf {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("dmx-link-{name}-{}-{count}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

/// A small venue with a profile, a fixture, a group and a room.
pub fn parts() -> VenueParts {
    let profile: Profile = serde_json::from_str(
        r#"{"id":"par","name":"PAR","manufacturer":"Test","mode":"1ch","source":null,"kind":"par",
        "channel_count":1,"channels":[{"number":1,"function":"dimmer","default":0,"ranges":[]}],
        "pan":null,"tilt":null,"dark":[{"channel":1,"value":0}],"program_ranges":[],"parts":[]}"#,
    )
    .unwrap();
    VenueParts {
        id: id("venue"),
        name: "Venue".into(),
        profiles: vec![profile],
        fixtures: vec![Fixture {
            id: id("lamp"),
            name: "Lamp".into(),
            profile: id("par"),
            address: RawAddress {
                universe: 1,
                channel: 1,
            },
            position: Point3 {
                x: 0.1,
                y: 0.2,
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
            default_wait_ms: 3_000,
            zone_protection: true,
        }],
        groups: vec![Group {
            id: id("all"),
            name: "All".into(),
            color: "#ff0000".into(),
            fixtures: vec![id("lamp")],
        }],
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
        safety: SafetySettings::default(),
    }
}

/// One of every message, with the end that sends it.
pub fn every_message(slots: &[u8; 512]) -> Vec<(Sender, Message<'_>)> {
    use Sender::{Host, OutputProcess, Stranger};
    vec![
        (OutputProcess, Message::Challenge { nonce: [7; 32] }),
        (
            Stranger,
            Message::Answer {
                role: 1,
                nonce: [8; 32],
                mac: [9; 32],
            },
        ),
        (OutputProcess, Message::Proof { mac: [3; 32] }),
        (Host, Message::Venue(Box::new(parts()))),
        (Host, Message::Request { universe: 1, slots }),
        (
            Host,
            Message::Request {
                universe: 0x1234,
                slots,
            },
        ),
        (Host, Message::Blackout(BlackoutStage::Normal)),
        (Host, Message::Blackout(BlackoutStage::Hard)),
        (Host, Message::Release),
        (
            Host,
            Message::ZoneProtection {
                on: false,
                fixture: None,
            },
        ),
        (
            Host,
            Message::ZoneProtection {
                on: true,
                fixture: Some(id("lamp")),
            },
        ),
        (Host, Message::Bye),
        (
            OutputProcess,
            Message::Refused {
                kind: Kind::Venue as u8,
                reason: Reason::VenueJson,
            },
        ),
        (
            OutputProcess,
            Message::VenueProblems {
                count: 2,
                codes: vec![0x101, 5],
            },
        ),
        (
            OutputProcess,
            Message::VenueProblems {
                count: 1_000,
                codes: vec![2; 64],
            },
        ),
        (
            OutputProcess,
            Message::Status(link::Status {
                period_us: 22_727,
                blackout: Some(BlackoutStage::Hard),
                overruns: 70_000,
            }),
        ),
        (OutputProcess, Message::Frame { universe: 1, slots }),
    ]
}

/// The bytes of a message by hand: length, kind and payload.
pub fn raw(kind: u8, payload: &[u8]) -> Vec<u8> {
    let length = u32::try_from(payload.len() + 1).unwrap();
    let mut bytes = length.to_le_bytes().to_vec();
    bytes.push(kind);
    bytes.extend_from_slice(payload);
    bytes
}

/// A plain socket to the listener.
pub fn plain(port: u16) -> TcpStream {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    stream
}

/// The challenge the listener sends first.
pub fn challenge(stream: &TcpStream) -> [u8; 32] {
    let mut buffer = Vec::new();
    match read(&mut &*stream, &mut buffer, Sender::OutputProcess).unwrap() {
        Message::Challenge { nonce } => nonce,
        other => panic!("{other:?} instead of a challenge"),
    }
}

pub fn send(stream: &TcpStream, message: &Message<'_>) {
    write(&mut &*stream, &mut Vec::new(), message).unwrap();
}

/// The reason the output process gives before it closes the connection.
pub fn refusal(stream: &TcpStream) -> Reason {
    let mut buffer = Vec::new();
    let reason = match read(&mut &*stream, &mut buffer, Sender::OutputProcess).unwrap() {
        Message::Refused { reason, .. } => reason,
        other => panic!("{other:?} instead of a refusal"),
    };
    assert!(
        matches!(
            read(&mut &*stream, &mut buffer, Sender::OutputProcess),
            Err(ReadError::Io(_))
        ),
        "the connection closes"
    );
    reason
}
