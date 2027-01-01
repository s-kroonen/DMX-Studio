//! The messages and their limits (data-model.md "Messages", research R-3).

use venue::{BlackoutStage, Id, Item, MAX_FILE_BYTES, Problem, VenueParts};

/// The slots of one universe.
pub const SLOTS: usize = 512;

/// The most bytes a zone protection scope takes.
pub const MAX_SCOPE_BYTES: usize = 256;

/// The most problem codes one `VenueProblems` message carries; the count holds them all.
pub const MAX_PROBLEM_CODES: usize = 64;

/// What a connection may do; fixed at the challenge (FR-026).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Sends the venue, requests, blackout, release and zone protection; one at a time.
    Host,
    /// Reads status and checked frames.
    Watcher,
}

impl Role {
    /// The byte in the signed answer.
    pub fn code(self) -> u8 {
        match self {
            Self::Host => 0,
            Self::Watcher => 1,
        }
    }

    pub(crate) fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Host),
            1 => Some(Self::Watcher),
            _ => None,
        }
    }
}

/// The kind byte of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum Kind {
    Challenge = 1,
    Answer = 2,
    Proof = 3,
    Venue = 4,
    Request = 5,
    Blackout = 6,
    Release = 7,
    ZoneProtection = 8,
    Bye = 9,
    Refused = 10,
    VenueProblems = 11,
    Status = 12,
    Frame = 13,
}

impl Kind {
    /// Every kind, in the order of its byte.
    pub const ALL: [Self; 13] = [
        Self::Challenge,
        Self::Answer,
        Self::Proof,
        Self::Venue,
        Self::Request,
        Self::Blackout,
        Self::Release,
        Self::ZoneProtection,
        Self::Bye,
        Self::Refused,
        Self::VenueProblems,
        Self::Status,
        Self::Frame,
    ];

    /// The kind of a byte.
    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| *kind as u8 == code)
    }

    /// The most payload bytes of this kind.
    pub fn limit(self) -> usize {
        match self {
            Self::Challenge | Self::Proof => 32,
            Self::Answer => 65,
            Self::Venue => usize::try_from(MAX_FILE_BYTES).unwrap_or(usize::MAX),
            Self::Request | Self::Frame => 2 + SLOTS,
            Self::Blackout => 1,
            Self::Release | Self::Bye => 0,
            Self::ZoneProtection => 1 + MAX_SCOPE_BYTES,
            Self::Refused => 2,
            Self::VenueProblems => 4 + 2 * MAX_PROBLEM_CODES,
            Self::Status => 9,
        }
    }
}

/// Why a message or a connection is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[repr(u8)]
pub enum Reason {
    /// The answer to the challenge is wrong.
    #[error("the answer to the challenge is wrong")]
    WrongAnswer = 1,
    /// No answer within the time of the challenge.
    #[error("no answer to the challenge in time")]
    TooLate = 2,
    /// A role other than host or watcher.
    #[error("the role does not exist")]
    UnknownRole = 3,
    /// Another host is connected.
    #[error("another host is connected")]
    HostTaken = 4,
    /// Every watcher place is taken.
    #[error("every watcher place is taken")]
    WatchersFull = 5,
    /// The peer is not on this machine.
    #[error("the peer is not on this machine")]
    NotLocal = 6,
    /// The length is above the limit of the kind.
    #[error("the message is longer than its kind allows")]
    TooLong = 7,
    /// No such kind.
    #[error("the kind of the message is unknown")]
    UnknownKind = 8,
    /// The sender may not send this kind.
    #[error("the sender may not send this kind of message")]
    NotAllowed = 9,
    /// The payload has the wrong size for its kind.
    #[error("the payload has the wrong size")]
    WrongSize = 10,
    /// A value of the payload is outside its range.
    #[error("a value is out of range")]
    OutOfRange = 11,
    /// The venue does not parse.
    #[error("the venue does not parse")]
    VenueJson = 12,
    /// The output process does not drive this universe.
    #[error("the universe is not driven")]
    Universe = 13,
    /// The host sent no venue on this connection yet.
    #[error("no venue on this connection yet")]
    NoVenue = 14,
}

impl Reason {
    const ALL: [Self; 14] = [
        Self::WrongAnswer,
        Self::TooLate,
        Self::UnknownRole,
        Self::HostTaken,
        Self::WatchersFull,
        Self::NotLocal,
        Self::TooLong,
        Self::UnknownKind,
        Self::NotAllowed,
        Self::WrongSize,
        Self::OutOfRange,
        Self::VenueJson,
        Self::Universe,
        Self::NoVenue,
    ];

    pub(crate) fn from_code(code: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| *reason as u8 == code)
    }
}

/// The state the output process reports (FR-012).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    /// The period in use, in microseconds.
    pub period_us: u32,
    /// The active blackout.
    pub blackout: Option<BlackoutStage>,
    /// Ticks that took longer than the period in use.
    pub overruns: u32,
}

/// One message. A request and a frame borrow their slots from the buffer they were read into.
#[derive(Debug, Clone, PartialEq)]
pub enum Message<'a> {
    /// The output process challenges a client; its first message.
    Challenge {
        /// Random bytes, once per connection.
        nonce: [u8; 32],
    },
    /// A client answers; its first message.
    Answer {
        /// The role byte, checked by the listener after the answer itself.
        role: u8,
        /// The client's own challenge.
        nonce: [u8; 32],
        /// See [`client_answer`](crate::client_answer).
        mac: [u8; 32],
    },
    /// The output process proves that it holds the secret.
    Proof {
        /// See [`server_proof`](crate::server_proof).
        mac: [u8; 32],
    },
    /// The venue; the receiver checks it with `Venue::build`.
    Venue(Box<VenueParts>),
    /// The values the host asks for, one universe.
    Request {
        /// Universe, from 1.
        universe: u16,
        /// Slot 0 is channel 1.
        slots: &'a [u8; SLOTS],
    },
    /// Blackout at a stage.
    Blackout(BlackoutStage),
    /// The operator releases blackout.
    Release,
    /// Zone protection on or off.
    ZoneProtection {
        /// On.
        on: bool,
        /// One fixture, or the venue.
        fixture: Option<Id>,
    },
    /// The host stops on purpose.
    Bye,
    /// A message or a connection is refused.
    Refused {
        /// The kind byte of the refused message; 0 for a connection.
        kind: u8,
        /// Why.
        reason: Reason,
    },
    /// What the venue check found, after every `Venue`.
    VenueProblems {
        /// How many problems.
        count: u32,
        /// The first of them, see [`problem_code`].
        codes: Vec<u16>,
    },
    /// The state of the output process.
    Status(Status),
    /// The checked values that went out, for watchers.
    Frame {
        /// Universe, from 1.
        universe: u16,
        /// Slot 0 is channel 1.
        slots: &'a [u8; SLOTS],
    },
}

impl Message<'_> {
    /// The kind of this message.
    pub fn kind(&self) -> Kind {
        match self {
            Self::Challenge { .. } => Kind::Challenge,
            Self::Answer { .. } => Kind::Answer,
            Self::Proof { .. } => Kind::Proof,
            Self::Venue(_) => Kind::Venue,
            Self::Request { .. } => Kind::Request,
            Self::Blackout(_) => Kind::Blackout,
            Self::Release => Kind::Release,
            Self::ZoneProtection { .. } => Kind::ZoneProtection,
            Self::Bye => Kind::Bye,
            Self::Refused { .. } => Kind::Refused,
            Self::VenueProblems { .. } => Kind::VenueProblems,
            Self::Status(_) => Kind::Status,
            Self::Frame { .. } => Kind::Frame,
        }
    }
}

/// The code of a problem in `VenueProblems`: the item in the low byte (venue 0, profile 1,
/// fixture 2, group 3, room 4, zone 5, file 6) and bit 8 for an error. The host holds the same
/// venue and shows the full text itself.
pub fn problem_code(problem: &Problem) -> u16 {
    let item = match problem.item {
        Item::Venue => 0,
        Item::Profile(_) => 1,
        Item::Fixture(_) => 2,
        Item::Group(_) => 3,
        Item::Room => 4,
        Item::Zone(_) => 5,
        Item::File(_) => 6,
    };
    item | (u16::from(problem.is_error()) << 8)
}
