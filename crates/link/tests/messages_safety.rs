//! Every message comes back as it was written, and one that breaks a limit is refused before
//! use (FR-021, FR-026, FR-028).

#![cfg(test)]

mod common;

use std::io::{Cursor, Read};

use common::*;
use link::{Kind, Message, ReadError, Reason, Sender, WriteError, problem_code, read, write};
use venue::{Item, Problem};

/// Reads one message of the host from bytes, and how many bytes the reader took.
fn read_host(bytes: &[u8]) -> (Result<Kind, ReadError>, u64) {
    let mut input = Cursor::new(bytes);
    let kind = read(&mut input, &mut Vec::new(), Sender::Host).map(|m| m.kind());
    (kind, input.position())
}

fn assert_refused(bytes: &[u8], expected: Reason) {
    let (result, taken) = read_host(bytes);
    match result {
        Err(ReadError::Refused { reason, .. }) => assert_eq!(reason, expected),
        other => panic!("{other:?}"),
    }
    assert_eq!(taken, bytes.len() as u64, "the next message follows");
}

#[test]
fn every_message_comes_back_equal() {
    let slots = std::array::from_fn(|i| (i % 251) as u8);
    let mut bytes = Vec::new();
    let mut buffer = Vec::new();
    for (_, message) in every_message(&slots) {
        write(&mut bytes, &mut buffer, &message).unwrap();
    }
    let mut input = Cursor::new(&bytes);
    let mut into = Vec::new();
    for (sender, message) in every_message(&slots) {
        assert_eq!(read(&mut input, &mut into, sender).unwrap(), message);
    }
    assert!(matches!(
        read(&mut input, &mut into, Sender::Host),
        Err(ReadError::Io(_))
    ));
}

#[test]
fn a_request_is_519_bytes() {
    let mut bytes = Vec::new();
    let request = Message::Request {
        universe: 1,
        slots: &[0; 512],
    };
    write(&mut bytes, &mut Vec::new(), &request).unwrap();
    assert_eq!(bytes.len(), 519);
}

/// An input that fails the test when more than the header is read.
struct HeaderOnly {
    header: Cursor<Vec<u8>>,
}

impl Read for HeaderOnly {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let count = self.header.read(buffer)?;
        assert!(count > 0 || buffer.is_empty(), "the payload was read");
        Ok(count)
    }
}

#[test]
fn safety_link_length_above_limit_closes_before_payload() {
    for kind in Kind::ALL {
        let sender = match kind {
            Kind::Answer => Sender::Stranger,
            Kind::Venue
            | Kind::Request
            | Kind::Blackout
            | Kind::Release
            | Kind::ZoneProtection
            | Kind::Bye => Sender::Host,
            _ => Sender::OutputProcess,
        };
        for length in [kind.limit() as u32 + 2, u32::MAX] {
            let mut header = length.to_le_bytes().to_vec();
            header.push(kind as u8);
            let mut input = HeaderOnly {
                header: Cursor::new(header),
            };
            let mut buffer = Vec::new();
            let result = read(&mut input, &mut buffer, sender);
            assert!(
                matches!(
                    result,
                    Err(ReadError::Fatal {
                        reason: Reason::TooLong,
                        ..
                    })
                ),
                "{kind:?}: {result:?}"
            );
            assert_eq!(buffer.capacity(), 0, "nothing allocated");
        }
    }
}

#[test]
fn safety_link_unknown_kind_refused() {
    for code in [0, 14, 99, 255] {
        let (result, taken) = read_host(&raw(code, &[0; 4]));
        assert!(
            matches!(
                result,
                Err(ReadError::Fatal {
                    kind,
                    reason: Reason::UnknownKind
                }) if kind == code
            ),
            "{result:?}"
        );
        assert_eq!(taken, 5, "the payload stays unread");
    }
    let (result, _) = read_host(&0u32.to_le_bytes());
    assert!(matches!(result, Err(ReadError::Fatal { .. })), "no kind");
}

#[test]
fn safety_link_wrong_payload_size_refused() {
    for (kind, size) in [
        (Kind::Request, 513),
        (Kind::Request, 2),
        (Kind::Request, 1),
        (Kind::Request, 0),
        (Kind::Blackout, 0),
        (Kind::ZoneProtection, 0),
    ] {
        assert_refused(&raw(kind as u8, &vec![0; size]), Reason::WrongSize);
    }
    for (kind, size) in [
        (Kind::Challenge, 31),
        (Kind::Proof, 0),
        (Kind::Refused, 1),
        (Kind::Status, 8),
        (Kind::Frame, 513),
        (Kind::VenueProblems, 3),
    ] {
        let bytes = raw(kind as u8, &vec![0; size]);
        let result = read(&mut &bytes[..], &mut Vec::new(), Sender::OutputProcess).map(|_| ());
        assert!(
            matches!(
                result,
                Err(ReadError::Refused {
                    reason: Reason::WrongSize,
                    ..
                })
            ),
            "{kind:?}: {result:?}"
        );
    }
    let answer = raw(Kind::Answer as u8, &[0; 64]);
    assert!(read(&mut &answer[..], &mut Vec::new(), Sender::Stranger).is_err());
}

#[test]
fn safety_link_venue_json_that_does_not_parse_refused() {
    let good = serde_json::to_string(&parts()).unwrap();
    let unknown_field = good.replacen('{', r#"{"extra":1,"#, 1);
    for json in [
        "",
        "{}",
        "null",
        "not json",
        &good[..good.len() - 1],
        &unknown_field,
        &"[".repeat(100_000),
    ] {
        assert_refused(&raw(Kind::Venue as u8, json.as_bytes()), Reason::VenueJson);
    }
}

#[test]
fn safety_link_blackout_stage_other_than_0_or_1_refused() {
    for stage in 2..=255 {
        assert_refused(&raw(Kind::Blackout as u8, &[stage]), Reason::OutOfRange);
    }
}

#[test]
fn safety_link_zone_protection_scope_above_256_bytes_refused() {
    let mut payload = vec![0];
    payload.extend_from_slice(&[b'a'; 257]);
    let (result, taken) = read_host(&raw(Kind::ZoneProtection as u8, &payload));
    assert!(
        matches!(
            result,
            Err(ReadError::Fatal {
                reason: Reason::TooLong,
                ..
            })
        ),
        "{result:?}"
    );
    assert_eq!(taken, 5);
}

#[test]
fn safety_link_zone_protection_that_is_no_switch_or_fixture_refused() {
    let long = [&[0][..], &[b'a'; 256]].concat();
    for payload in [
        &[2][..],
        &[1, 0xff, 0xfe],
        b"\x01Not an id",
        b"\x01../x",
        &long,
    ] {
        assert_refused(
            &raw(Kind::ZoneProtection as u8, payload),
            Reason::OutOfRange,
        );
    }
}

/// FR-025, FR-026: what a role may not send is refused; before the answer it closes the
/// connection, unread.
#[test]
fn safety_link_message_outside_the_role_refused() {
    let slots = [0; 512];
    for (from, message) in every_message(&slots) {
        for sender in [
            Sender::Stranger,
            Sender::Host,
            Sender::Watcher,
            Sender::OutputProcess,
        ] {
            let mut bytes = Vec::new();
            write(&mut bytes, &mut Vec::new(), &message).unwrap();
            let mut input = Cursor::new(&bytes);
            let mut into = Vec::new();
            let result = read(&mut input, &mut into, sender).map(|_| ());
            let kind = message.kind();
            match sender {
                _ if sender == from => assert!(result.is_ok(), "{kind:?}: {result:?}"),
                Sender::Stranger => {
                    assert!(matches!(result, Err(ReadError::Fatal { .. })), "{kind:?}");
                    assert_eq!(input.position(), 5);
                }
                _ => {
                    assert!(
                        matches!(
                            result,
                            Err(ReadError::Refused {
                                reason: Reason::NotAllowed,
                                ..
                            })
                        ),
                        "{sender:?} {kind:?}: {result:?}"
                    );
                    assert_eq!(input.position(), bytes.len() as u64);
                }
            }
        }
    }
}

#[test]
fn a_status_with_an_unknown_blackout_and_a_wrong_problem_count_are_refused() {
    for payload in [
        raw(Kind::Status as u8, &[0, 0, 0, 0, 3, 0, 0, 0, 0]),
        raw(Kind::Refused as u8, &[5, 0]),
        raw(Kind::VenueProblems as u8, &[2, 0, 0, 0, 1, 1]),
        raw(Kind::VenueProblems as u8, &[0, 0, 0, 0, 1]),
    ] {
        let result = read(&mut &payload[..], &mut Vec::new(), Sender::OutputProcess).map(|_| ());
        assert!(
            matches!(result, Err(ReadError::Refused { .. })),
            "{result:?}"
        );
    }
}

#[test]
fn a_message_above_its_limit_is_not_written() {
    let mut parts = parts();
    parts.name = "x".repeat(17 * 1024 * 1024);
    let mut out = Vec::new();
    let result = write(&mut out, &mut Vec::new(), &Message::Venue(Box::new(parts)));
    assert!(matches!(result, Err(WriteError::TooLong(Kind::Venue))));
    assert!(out.is_empty());
}

#[test]
fn problem_codes_name_the_item_and_the_level() {
    assert_eq!(problem_code(&Problem::warning(Item::Venue, "x")), 0);
    let codes = [
        (Item::Profile(id("p")), 0x101),
        (Item::Fixture(id("f")), 0x102),
        (Item::Group(id("g")), 0x103),
        (Item::Room, 0x104),
        (Item::Zone(id("z")), 0x105),
        (Item::File("f".into()), 0x106),
    ];
    for (item, code) in codes {
        assert_eq!(problem_code(&Problem::error(item, "x")), code);
    }
}
