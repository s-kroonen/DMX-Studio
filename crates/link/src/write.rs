//! Writes a message (FR-021).

use std::io::{self, Write};

use venue::BlackoutStage;

use crate::message::{Kind, MAX_PROBLEM_CODES, Message};

/// Why a message did not go out.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// The payload is above the limit of its kind; nothing was written.
    #[error("a {0:?} message is longer than its limit")]
    TooLong(Kind),
    /// The venue does not serialize; nothing was written.
    #[error("the venue does not serialize: {0}")]
    Venue(#[from] serde_json::Error),
    /// The connection closed or failed.
    #[error("the connection failed: {0}")]
    Io(#[from] io::Error),
}

/// Writes one message in one call to `output`. `buffer` holds the bytes on the way: it grows to
/// the longest message and allocates nothing for a request after that.
pub fn write(
    output: &mut impl Write,
    buffer: &mut Vec<u8>,
    message: &Message<'_>,
) -> Result<(), WriteError> {
    let kind = message.kind();
    buffer.clear();
    buffer.extend_from_slice(&[0; 4]);
    buffer.push(kind as u8);
    payload(buffer, message)?;
    let payload = buffer.len() - 5;
    let length = u32::try_from(payload + 1)
        .ok()
        .filter(|_| payload <= kind.limit())
        .ok_or(WriteError::TooLong(kind))?;
    buffer[..4].copy_from_slice(&length.to_le_bytes());
    output.write_all(buffer)?;
    Ok(())
}

fn payload(buffer: &mut Vec<u8>, message: &Message<'_>) -> Result<(), WriteError> {
    match message {
        Message::Challenge { nonce } => buffer.extend_from_slice(nonce),
        Message::Answer { role, nonce, mac } => {
            buffer.push(*role);
            buffer.extend_from_slice(nonce);
            buffer.extend_from_slice(mac);
        }
        Message::Proof { mac } => buffer.extend_from_slice(mac),
        Message::Venue(parts) => serde_json::to_writer(buffer, parts)?,
        Message::Request { universe, slots } | Message::Frame { universe, slots } => {
            buffer.extend_from_slice(&universe.to_le_bytes());
            buffer.extend_from_slice(*slots);
        }
        Message::Blackout(stage) => buffer.push(stage_code(*stage)),
        Message::Release | Message::Bye => {}
        Message::ZoneProtection { on, fixture } => {
            buffer.push(u8::from(*on));
            if let Some(id) = fixture {
                buffer.extend_from_slice(id.as_str().as_bytes());
            }
        }
        Message::Refused { kind, reason } => buffer.extend_from_slice(&[*kind, *reason as u8]),
        Message::VenueProblems { count, codes } => {
            buffer.extend_from_slice(&count.to_le_bytes());
            for code in codes.iter().take(MAX_PROBLEM_CODES) {
                buffer.extend_from_slice(&code.to_le_bytes());
            }
        }
        Message::Status(status) => {
            buffer.extend_from_slice(&status.period_us.to_le_bytes());
            buffer.push(status.blackout.map_or(0, |stage| 1 + stage_code(stage)));
            buffer.extend_from_slice(&status.overruns.to_le_bytes());
        }
    }
    Ok(())
}

fn stage_code(stage: BlackoutStage) -> u8 {
    match stage {
        BlackoutStage::Normal => 0,
        BlackoutStage::Hard => 1,
    }
}
