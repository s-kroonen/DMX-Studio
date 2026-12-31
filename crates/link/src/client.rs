//! The client end of the link, for a host and a watcher (FR-025, FR-026).

use std::io;
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::auth::{AuthError, client_answer, is_server_proof, nonce};
use crate::message::{Message, Reason, Role};
use crate::read::{ReadError, Sender, read};
use crate::secret::{Secret, SecretError};
use crate::server::{Deadline, into_io};
use crate::write::{WriteError, write};

/// The wait for the challenge: longer than the listener's pause after a failed challenge of
/// another client, and the time such a client can take before it (FR-029).
const WAIT: Duration = Duration::from_secs(5);

/// The longest a message may take to leave; an output process that takes nothing counts as lost.
const SEND_TIME: Duration = Duration::from_secs(1);

/// Why there is no link.
#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    /// The output process refuses this client.
    #[error("the output process refuses the connection: {0}")]
    Refused(Reason),
    /// The program on the port does not hold the secret.
    #[error("the program on the port is not the output process: its proof is wrong")]
    FalseOutputProcess,
    /// The program on the port does not speak the protocol.
    #[error("the program on the port does not answer like the output process")]
    Protocol,
    /// The secret file cannot be read.
    #[error(transparent)]
    Secret(#[from] SecretError),
    /// No answer could be made.
    #[error(transparent)]
    Auth(#[from] AuthError),
    /// The connection failed.
    #[error("no connection to the output process: {0}")]
    Io(#[from] io::Error),
}

/// A connection to the output process that passed the mutual challenge.
#[derive(Debug)]
pub struct Client {
    stream: TcpStream,
    buffer: Vec<u8>,
}

impl Client {
    /// Connects to `port` on this machine and proves the secret in `folder`. The secret is read
    /// after the challenge arrives, so it is the one of the running output process. Nothing but
    /// the answer goes out before the output process has proven the secret too.
    pub fn connect(port: u16, folder: &Path, role: Role) -> Result<Self, ConnectError> {
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(SEND_TIME))?;
        let mut buffer = Vec::new();
        let deadline = Instant::now() + WAIT;
        let mut input = Deadline {
            stream: &stream,
            deadline,
        };
        let server = match next(&mut input, &mut buffer)? {
            Message::Challenge { nonce } => nonce,
            _ => return Err(ConnectError::Protocol),
        };
        let secret = Secret::load(folder)?;
        let client = nonce()?;
        let role = role.code();
        let mac = client_answer(&secret, role, &server, &client)?;
        let answer = Message::Answer {
            role,
            nonce: client,
            mac,
        };
        write(&mut &stream, &mut buffer, &answer).map_err(into_io)?;
        match next(&mut input, &mut buffer)? {
            Message::Proof { mac } if is_server_proof(&secret, &server, &client, &mac) => {}
            Message::Proof { .. } => {
                let _ = stream.shutdown(Shutdown::Both);
                return Err(ConnectError::FalseOutputProcess);
            }
            _ => return Err(ConnectError::Protocol),
        }
        stream.set_read_timeout(None)?;
        Ok(Self { stream, buffer })
    }

    /// Sends a message; for a request it allocates nothing.
    pub fn send(&mut self, message: &Message<'_>) -> Result<(), WriteError> {
        write(&mut &self.stream, &mut self.buffer, message)
    }

    /// The reading end, for another thread.
    pub fn receiver(&self) -> io::Result<Receiver> {
        Ok(Receiver {
            stream: self.stream.try_clone()?,
            buffer: Vec::new(),
        })
    }

    /// Closes the connection, for the reading end too.
    pub fn close(&self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

fn next<'a>(
    input: &mut Deadline<'_>,
    buffer: &'a mut Vec<u8>,
) -> Result<Message<'a>, ConnectError> {
    match read(input, buffer, Sender::OutputProcess) {
        Ok(Message::Refused { reason, .. }) => Err(ConnectError::Refused(reason)),
        Ok(message) => Ok(message),
        Err(ReadError::Io(error)) => Err(error.into()),
        Err(ReadError::Refused { .. } | ReadError::Fatal { .. }) => Err(ConnectError::Protocol),
    }
}

/// Reads what the output process sends.
#[derive(Debug)]
pub struct Receiver {
    stream: TcpStream,
    buffer: Vec<u8>,
}

impl Receiver {
    /// The next message; an error after the connection closed.
    pub fn read(&mut self) -> Result<Message<'_>, ReadError> {
        read(&mut &self.stream, &mut self.buffer, Sender::OutputProcess)
    }

    /// The longest [`Receiver::read`] waits; no limit at first. After a timeout the connection
    /// is of no more use when part of a message was read.
    pub fn set_timeout(&self, time: Option<Duration>) -> io::Result<()> {
        self.stream.set_read_timeout(time)
    }
}
