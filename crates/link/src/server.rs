//! The listener: loopback only, one host, up to 4 watchers (FR-024 to FR-026, FR-029).

use std::io::{self, Read};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::auth::{AuthError, is_client_answer, nonce, server_proof};
use crate::message::{Kind, Message, Reason, Role};
use crate::read::{ReadError, Sender, read};
use crate::secret::Secret;
use crate::write::{WriteError, write};

/// The time for the whole challenge.
pub const CHALLENGE_TIME: Duration = Duration::from_secs(1);

/// The wait after a wrong or a missing answer, before the next connection is accepted.
pub const FAILURE_PAUSE: Duration = Duration::from_secs(1);

/// The most watchers at a time.
pub const MAX_WATCHERS: usize = 4;

/// Why a connection did not come about.
#[derive(Debug, thiserror::Error)]
pub enum AcceptError {
    /// The client is refused and its connection closed.
    #[error("connection refused: {0}")]
    Refused(Reason),
    /// The connection failed during the challenge.
    #[error("the connection failed: {0}")]
    Io(#[from] io::Error),
    /// No challenge could be made.
    #[error(transparent)]
    Auth(#[from] AuthError),
}

/// True for a peer on this machine.
pub fn is_local(peer: SocketAddr) -> bool {
    peer.ip().to_canonical().is_loopback()
}

/// The taken places, shared with every connection.
#[derive(Debug, Default)]
struct Places {
    hosts: AtomicUsize,
    watchers: AtomicUsize,
}

impl Places {
    fn of(&self, role: Role) -> (&AtomicUsize, usize) {
        match role {
            Role::Host => (&self.hosts, 1),
            Role::Watcher => (&self.watchers, MAX_WATCHERS),
        }
    }
}

/// A taken place; free again when it drops.
#[derive(Debug)]
struct Place {
    places: Arc<Places>,
    role: Role,
}

impl Place {
    fn take(places: &Arc<Places>, role: Role) -> Option<Self> {
        let (count, most) = places.of(role);
        count
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |taken| {
                (taken < most).then_some(taken + 1)
            })
            .ok()?;
        Some(Self {
            places: Arc::clone(places),
            role,
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.places.of(self.role).0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Listens on 127.0.0.1 and lets a client in only after the challenge.
#[derive(Debug)]
pub struct Listener {
    socket: TcpListener,
    places: Arc<Places>,
}

impl Listener {
    /// Listens on `port` of the loopback address, never on another one (FR-024). Nobody gets in
    /// before [`Listener::accept`] runs with a secret.
    pub fn bind(port: u16) -> io::Result<Self> {
        Ok(Self {
            socket: TcpListener::bind((Ipv4Addr::LOCALHOST, port))?,
            places: Arc::default(),
        })
    }

    /// The address it listens on.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Waits for the next client and runs the challenge with it, for at most
    /// [`CHALLENGE_TIME`]. After a wrong or a missing answer it also waits [`FAILURE_PAUSE`], so
    /// the caller accepts nobody in that time; connected clients have their own threads (FR-029).
    pub fn accept(&self, secret: &Secret) -> Result<Connection, AcceptError> {
        let (stream, peer) = self.socket.accept()?;
        let refused = |reason, kind| {
            // The client may be gone already; it is refused either way.
            let _ = write(
                &mut &stream,
                &mut Vec::new(),
                &Message::Refused { kind, reason },
            );
            let _ = stream.shutdown(Shutdown::Both);
            AcceptError::Refused(reason)
        };
        if !is_local(peer) {
            return Err(refused(Reason::NotLocal, 0));
        }
        let answer = Kind::Answer as u8;
        match challenge(&stream, secret) {
            Ok(Ok((role, proof))) => {
                let Some(place) = Place::take(&self.places, role) else {
                    let reason = match role {
                        Role::Host => Reason::HostTaken,
                        Role::Watcher => Reason::WatchersFull,
                    };
                    return Err(refused(reason, answer));
                };
                write(&mut &stream, &mut Vec::new(), &proof).map_err(into_io)?;
                stream.set_read_timeout(None)?;
                // A slow reader waits in its own thread; it is never cut off in mid message.
                stream.set_write_timeout(None)?;
                Ok(Connection {
                    stream,
                    role,
                    _place: place,
                })
            }
            Ok(Err(reason)) => {
                let error = refused(reason, answer);
                thread::sleep(FAILURE_PAUSE);
                Err(error)
            }
            Err(error) => {
                let _ = stream.shutdown(Shutdown::Both);
                thread::sleep(FAILURE_PAUSE);
                Err(error)
            }
        }
    }
}

/// Sends the challenge and checks the answer: the role and the proof to send, or the reason the
/// client is refused.
fn challenge(
    stream: &TcpStream,
    secret: &Secret,
) -> Result<Result<(Role, Message<'static>), Reason>, AcceptError> {
    let deadline = Instant::now() + CHALLENGE_TIME;
    stream.set_nodelay(true)?;
    stream.set_write_timeout(Some(CHALLENGE_TIME))?;
    let server = nonce()?;
    let mut buffer = Vec::new();
    write(
        &mut &*stream,
        &mut buffer,
        &Message::Challenge { nonce: server },
    )
    .map_err(into_io)?;
    let mut input = Deadline { stream, deadline };
    let (role, client, mac) = match read(&mut input, &mut buffer, Sender::Stranger) {
        Ok(Message::Answer { role, nonce, mac }) => (role, nonce, mac),
        Ok(_) => return Ok(Err(Reason::NotAllowed)),
        Err(ReadError::Refused { reason, .. } | ReadError::Fatal { reason, .. }) => {
            return Ok(Err(reason));
        }
        Err(ReadError::Io(error)) if is_timeout(&error) => return Ok(Err(Reason::TooLate)),
        Err(ReadError::Io(error)) => return Err(error.into()),
    };
    // The answer first: a client without the secret learns nothing about roles.
    if !is_client_answer(secret, role, &server, &client, &mac) {
        return Ok(Err(Reason::WrongAnswer));
    }
    let Some(role) = Role::from_code(role) else {
        return Ok(Err(Reason::UnknownRole));
    };
    let mac = server_proof(secret, &server, &client)?;
    Ok(Ok((role, Message::Proof { mac })))
}

pub(crate) fn is_timeout(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

pub(crate) fn into_io(error: WriteError) -> io::Error {
    match error {
        WriteError::Io(error) => error,
        other => io::Error::other(other),
    }
}

/// Reads until a moment in time, however slowly the bytes come: a socket timeout alone starts
/// again with every byte.
pub(crate) struct Deadline<'a> {
    pub stream: &'a TcpStream,
    pub deadline: Instant,
}

impl Read for Deadline<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(buffer)
    }
}

/// A client that passed the challenge. Its place is free again when the connection drops.
#[derive(Debug)]
pub struct Connection {
    stream: TcpStream,
    role: Role,
    _place: Place,
}

impl Connection {
    /// The role of the client.
    pub fn role(&self) -> Role {
        self.role
    }

    /// The next message of the client; what its role may not send is refused.
    pub fn read<'a>(&self, buffer: &'a mut Vec<u8>) -> Result<Message<'a>, ReadError> {
        let sender = match self.role {
            Role::Host => Sender::Host,
            Role::Watcher => Sender::Watcher,
        };
        read(&mut &self.stream, buffer, sender)
    }

    /// Sends a message; one thread at a time writes to a connection.
    pub fn write(&self, buffer: &mut Vec<u8>, message: &Message<'_>) -> Result<(), WriteError> {
        write(&mut &self.stream, buffer, message)
    }

    /// Closes the connection for every thread that uses it.
    pub fn close(&self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}
