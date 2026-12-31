//! The mutual challenge (FR-025, research R-2): each end proves the secret over the random bytes
//! of both, so the secret never crosses the link and a recorded answer is worth nothing on the
//! next connection. The protocol version is part of the signed text.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::secret::Secret;

const CLIENT_TEXT: &[u8] = b"dmx-link/1 client";
const SERVER_TEXT: &[u8] = b"dmx-link/1 server";

/// The system gave no random bytes or no HMAC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AuthError {
    /// The system's random source failed.
    #[error("the system gives no random bytes")]
    Random,
    /// The HMAC refused the key.
    #[error("the secret does not work as a key")]
    Key,
}

/// 32 random bytes for one connection.
pub fn nonce() -> Result<[u8; 32], AuthError> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| AuthError::Random)?;
    Ok(bytes)
}

/// The answer of a client in a role to the challenge `server`, with its own challenge `client`.
pub fn client_answer(
    secret: &Secret,
    role: u8,
    server: &[u8; 32],
    client: &[u8; 32],
) -> Result<[u8; 32], AuthError> {
    let mac = signed(secret, &[CLIENT_TEXT, &[role], server, client])?;
    Ok(mac.finalize().into_bytes().into())
}

/// True when `answer` is the one of [`client_answer`]; compared in constant time.
pub fn is_client_answer(
    secret: &Secret,
    role: u8,
    server: &[u8; 32],
    client: &[u8; 32],
    answer: &[u8; 32],
) -> bool {
    signed(secret, &[CLIENT_TEXT, &[role], server, client])
        .is_ok_and(|mac| mac.verify_slice(answer).is_ok())
}

/// The proof of the output process over both challenges.
pub fn server_proof(
    secret: &Secret,
    server: &[u8; 32],
    client: &[u8; 32],
) -> Result<[u8; 32], AuthError> {
    let mac = signed(secret, &[SERVER_TEXT, server, client])?;
    Ok(mac.finalize().into_bytes().into())
}

/// True when `proof` is the one of [`server_proof`]; compared in constant time.
pub fn is_server_proof(
    secret: &Secret,
    server: &[u8; 32],
    client: &[u8; 32],
    proof: &[u8; 32],
) -> bool {
    signed(secret, &[SERVER_TEXT, server, client]).is_ok_and(|mac| mac.verify_slice(proof).is_ok())
}

fn signed(secret: &Secret, text: &[&[u8]]) -> Result<Hmac<Sha256>, AuthError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.bytes()).map_err(|_| AuthError::Key)?;
    for part in text {
        mac.update(part);
    }
    Ok(mac)
}
