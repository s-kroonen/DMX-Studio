//! Reads a message: length, kind and payload are checked before use (FR-021).

use std::io::{self, Read};

use venue::{BlackoutStage, Id, VenueParts};

use crate::message::{Kind, MAX_PROBLEM_CODES, Message, Reason, SLOTS, Status};

/// Who sends on the connection; it decides which kinds are allowed (FR-025, FR-026).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sender {
    /// A client before its answer passed: `Answer` only, anything else closes the connection.
    Stranger,
    /// A client in the host role.
    Host,
    /// A client in the watcher role: nothing after its answer.
    Watcher,
    /// The output process.
    OutputProcess,
}

impl Sender {
    fn may_send(self, kind: Kind) -> bool {
        match self {
            Self::Stranger => kind == Kind::Answer,
            Self::Host => matches!(
                kind,
                Kind::Venue
                    | Kind::Request
                    | Kind::Blackout
                    | Kind::Release
                    | Kind::ZoneProtection
                    | Kind::Bye
            ),
            Self::Watcher => false,
            Self::OutputProcess => matches!(
                kind,
                Kind::Challenge
                    | Kind::Proof
                    | Kind::Refused
                    | Kind::VenueProblems
                    | Kind::Status
                    | Kind::Frame
            ),
        }
    }
}

/// Why no message came out.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    /// The message is refused; it was read to its end, so the next one can follow.
    #[error("message kind {kind} refused: {reason}")]
    Refused {
        /// Its kind byte.
        kind: u8,
        /// Why.
        reason: Reason,
    },
    /// The message is refused before its payload was read; the reader cannot find the next one,
    /// so the connection closes.
    #[error("message kind {kind} refused, connection closes: {reason}")]
    Fatal {
        /// Its kind byte; 0 when the message has none.
        kind: u8,
        /// Why.
        reason: Reason,
    },
    /// The connection closed or failed.
    #[error("the connection failed: {0}")]
    Io(#[from] io::Error),
}

/// Reads one message of `sender`. The payload goes into `buffer`, which grows to the longest
/// message and allocates nothing for a request after that. The length is checked against the
/// limit of the kind before any payload byte is read, and the payload before it is used.
pub fn read<'a>(
    input: &mut impl Read,
    buffer: &'a mut Vec<u8>,
    sender: Sender,
) -> Result<Message<'a>, ReadError> {
    let mut header = [0; 4];
    input.read_exact(&mut header)?;
    let length = u32::from_le_bytes(header);
    let fatal = |kind, reason| ReadError::Fatal { kind, reason };
    let Some(payload) = length.checked_sub(1) else {
        return Err(fatal(0, Reason::WrongSize));
    };
    let mut code = [0];
    input.read_exact(&mut code)?;
    let [code] = code;
    // An unknown kind has no limit, so its payload is never read.
    let kind = Kind::from_code(code).ok_or(fatal(code, Reason::UnknownKind))?;
    let allowed = sender.may_send(kind);
    if !allowed && sender == Sender::Stranger {
        return Err(fatal(code, Reason::NotAllowed));
    }
    let payload = usize::try_from(payload)
        .ok()
        .filter(|&length| length <= kind.limit())
        .ok_or(fatal(code, Reason::TooLong))?;
    if !allowed {
        skip(input, payload)?;
        return Err(ReadError::Refused {
            kind: code,
            reason: Reason::NotAllowed,
        });
    }
    buffer.clear();
    buffer.resize(payload, 0);
    input.read_exact(buffer)?;
    parse(kind, buffer).map_err(|reason| ReadError::Refused { kind: code, reason })
}

/// Reads past a payload without keeping it.
fn skip(input: &mut impl Read, mut length: usize) -> io::Result<()> {
    let mut chunk = [0; 1024];
    while length > 0 {
        let part = length.min(chunk.len());
        input.read_exact(&mut chunk[..part])?;
        length -= part;
    }
    Ok(())
}

fn parse(kind: Kind, payload: &[u8]) -> Result<Message<'_>, Reason> {
    match kind {
        Kind::Challenge => Ok(Message::Challenge {
            nonce: exact(payload)?,
        }),
        Kind::Answer => {
            let (&role, rest) = payload.split_first().ok_or(Reason::WrongSize)?;
            let (nonce, mac) = rest.split_at_checked(32).ok_or(Reason::WrongSize)?;
            Ok(Message::Answer {
                role,
                nonce: exact(nonce)?,
                mac: exact(mac)?,
            })
        }
        Kind::Proof => Ok(Message::Proof {
            mac: exact(payload)?,
        }),
        Kind::Venue => {
            let parts: VenueParts =
                serde_json::from_slice(payload).map_err(|_| Reason::VenueJson)?;
            Ok(Message::Venue(Box::new(parts)))
        }
        Kind::Request => {
            universe(payload).map(|(universe, slots)| Message::Request { universe, slots })
        }
        Kind::Frame => {
            universe(payload).map(|(universe, slots)| Message::Frame { universe, slots })
        }
        Kind::Blackout => match exact(payload)? {
            [0] => Ok(Message::Blackout(BlackoutStage::Normal)),
            [1] => Ok(Message::Blackout(BlackoutStage::Hard)),
            [_] => Err(Reason::OutOfRange),
        },
        Kind::Release => exact::<0>(payload).map(|_| Message::Release),
        Kind::Bye => exact::<0>(payload).map(|_| Message::Bye),
        Kind::ZoneProtection => zone_protection(payload),
        Kind::Refused => {
            let [kind, reason] = exact(payload)?;
            let reason = Reason::from_code(reason).ok_or(Reason::OutOfRange)?;
            Ok(Message::Refused { kind, reason })
        }
        Kind::VenueProblems => venue_problems(payload),
        Kind::Status => status(payload),
    }
}

fn exact<const N: usize>(payload: &[u8]) -> Result<[u8; N], Reason> {
    payload.try_into().map_err(|_| Reason::WrongSize)
}

fn universe(payload: &[u8]) -> Result<(u16, &[u8; SLOTS]), Reason> {
    let (number, slots) = payload.split_first_chunk().ok_or(Reason::WrongSize)?;
    let slots = slots.try_into().map_err(|_| Reason::WrongSize)?;
    Ok((u16::from_le_bytes(*number), slots))
}

fn zone_protection(payload: &[u8]) -> Result<Message<'_>, Reason> {
    let (&on, scope) = payload.split_first().ok_or(Reason::WrongSize)?;
    let on = match on {
        0 => false,
        1 => true,
        _ => return Err(Reason::OutOfRange),
    };
    let fixture = if scope.is_empty() {
        None
    } else {
        let text = std::str::from_utf8(scope).map_err(|_| Reason::OutOfRange)?;
        Some(Id::new(text).map_err(|_| Reason::OutOfRange)?)
    };
    Ok(Message::ZoneProtection { on, fixture })
}

fn venue_problems(payload: &[u8]) -> Result<Message<'_>, Reason> {
    let (count, rest) = payload.split_first_chunk().ok_or(Reason::WrongSize)?;
    let count = u32::from_le_bytes(*count);
    let (pairs, odd) = rest.as_chunks::<2>();
    let expected = usize::try_from(count).unwrap_or(usize::MAX);
    if !odd.is_empty() || pairs.len() != expected.min(MAX_PROBLEM_CODES) {
        return Err(Reason::WrongSize);
    }
    let codes = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    Ok(Message::VenueProblems { count, codes })
}

fn status(payload: &[u8]) -> Result<Message<'_>, Reason> {
    let [p0, p1, p2, p3, blackout, o0, o1, o2, o3] = exact(payload)?;
    let blackout = match blackout {
        0 => None,
        1 => Some(BlackoutStage::Normal),
        2 => Some(BlackoutStage::Hard),
        _ => return Err(Reason::OutOfRange),
    };
    Ok(Message::Status(Status {
        period_us: u32::from_le_bytes([p0, p1, p2, p3]),
        blackout,
        overruns: u32::from_le_bytes([o0, o1, o2, o3]),
    }))
}
