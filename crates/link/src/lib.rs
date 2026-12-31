//! The link between the host and the output process: messages with fixed limits over loopback
//! TCP, after a mutual challenge (DMX-15, research R-2 and R-3).
//!
//! The crate knows neither the engine nor the safety check: the host and the output process both
//! use it, and only the output process links the safety code (ADR 0003).

mod auth;
mod client;
mod message;
mod read;
mod secret;
mod server;
mod write;

pub use auth::{AuthError, client_answer, is_client_answer, is_server_proof, nonce, server_proof};
pub use client::{Client, ConnectError, Receiver};
pub use message::{
    Kind, MAX_PROBLEM_CODES, MAX_SCOPE_BYTES, Message, Reason, Role, SLOTS, Status, problem_code,
};
pub use read::{ReadError, Sender, read};
pub use secret::{FILE_NAME, Secret, SecretError, secret_folder};
pub use server::{
    AcceptError, CHALLENGE_TIME, Connection, FAILURE_PAUSE, Listener, MAX_WATCHERS, is_local,
};
pub use write::{WriteError, write};

/// The port of the output process when none is given.
pub const DEFAULT_PORT: u16 = 47615;
