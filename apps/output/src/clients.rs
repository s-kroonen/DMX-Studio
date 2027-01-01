//! Two threads per connection of the link (FR-021, FR-026): one reads and checks the messages of
//! the client, one sends what the output process has for it. The output thread only leaves the
//! latest status and frame in an [`Outbox`], so no client can delay it.

use std::collections::{BTreeSet, VecDeque};
use std::io;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use link::{Connection, MAX_PROBLEM_CODES, Message, ReadError, Reason, Role, SLOTS, Status};
use safety::Scope;
use venue::{DRIVEN_UNIVERSE, Id, Venue, VenueParts};

use crate::notes::note;
use crate::output_thread::{Command, Shared, StopReason};

/// Answers that may wait for one client; its next message waits for room.
const ANSWERS: usize = 16;

/// An answer to a message of the client.
#[derive(Debug)]
enum Answer {
    Refused { kind: u8, reason: Reason },
    VenueProblems { count: u32, codes: Vec<u16> },
}

#[derive(Debug)]
struct Waiting {
    status: Option<Status>,
    /// The universe of the frame in `slots`, for watchers.
    frame: Option<u16>,
    slots: [u8; SLOTS],
    answers: VecDeque<Answer>,
    closed: bool,
}

/// What waits for one client: the latest status and frame, and the answers in their order.
#[derive(Debug)]
struct Outbox {
    role: Role,
    waiting: Mutex<Waiting>,
    change: Condvar,
}

impl Outbox {
    fn new(role: Role) -> Self {
        Self {
            role,
            waiting: Mutex::new(Waiting {
                status: None,
                frame: None,
                slots: [0; SLOTS],
                answers: VecDeque::new(),
                closed: false,
            }),
            change: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, waiting: MutexGuard<'a, Waiting>) -> MutexGuard<'a, Waiting> {
        self.change
            .wait(waiting)
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn answer(&self, answer: Answer) {
        let mut waiting = self.lock();
        while waiting.answers.len() >= ANSWERS && !waiting.closed {
            waiting = self.wait(waiting);
        }
        waiting.answers.push_back(answer);
        self.change.notify_all();
    }

    fn close(&self) {
        self.lock().closed = true;
        self.change.notify_all();
    }

    /// Sends what waits until the connection closes. The lock is free while a message goes out.
    fn send_all(&self, connection: &Connection) {
        let mut buffer = Vec::new();
        let mut slots = [0; SLOTS];
        loop {
            let mut waiting = self.lock();
            while waiting.status.is_none()
                && waiting.frame.is_none()
                && waiting.answers.is_empty()
                && !waiting.closed
            {
                waiting = self.wait(waiting);
            }
            if waiting.closed {
                return;
            }
            let answer = waiting.answers.pop_front();
            let status = waiting.status.take();
            let frame = waiting.frame.take();
            if frame.is_some() {
                slots = waiting.slots;
            }
            drop(waiting);
            // Room for the next answer.
            self.change.notify_all();
            let answer = answer.map(|answer| match answer {
                Answer::Refused { kind, reason } => Message::Refused { kind, reason },
                Answer::VenueProblems { count, codes } => Message::VenueProblems { count, codes },
            });
            let frame = frame.map(|universe| Message::Frame {
                universe,
                slots: &slots,
            });
            let messages = [answer, status.map(Message::Status), frame];
            for message in messages.iter().flatten() {
                if connection.write(&mut buffer, message).is_err() {
                    return;
                }
            }
        }
    }
}

/// The outboxes of the connected clients.
#[derive(Debug, Default)]
pub struct Clients {
    outboxes: Mutex<Vec<Arc<Outbox>>>,
    /// The last status, for a client that connects.
    last: Mutex<Option<Status>>,
}

impl Clients {
    fn lock(&self) -> MutexGuard<'_, Vec<Arc<Outbox>>> {
        self.outboxes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Leaves the status for every client.
    pub fn status(&self, status: Status) {
        *self.last.lock().unwrap_or_else(PoisonError::into_inner) = Some(status);
        for outbox in self.lock().iter() {
            outbox.lock().status = Some(status);
            outbox.change.notify_all();
        }
    }

    /// Leaves the frame for every watcher, in place of one it has not taken.
    pub fn frame(&self, universe: u16, slots: &[u8; SLOTS]) {
        for outbox in self.lock().iter().filter(|o| o.role == Role::Watcher) {
            let mut waiting = outbox.lock();
            waiting.frame = Some(universe);
            waiting.slots = *slots;
            outbox.change.notify_all();
        }
    }

    fn add(&self, outbox: &Arc<Outbox>) {
        let mut outboxes = self.lock();
        outbox.lock().status = *self.last.lock().unwrap_or_else(PoisonError::into_inner);
        outboxes.push(Arc::clone(outbox));
    }

    fn remove(&self, outbox: &Arc<Outbox>) {
        self.lock().retain(|other| !Arc::ptr_eq(other, outbox));
    }
}

/// Runs the threads of a connection that passed the challenge.
pub fn serve(
    connection: Connection,
    shared: &Arc<Shared>,
    clients: &Arc<Clients>,
) -> io::Result<()> {
    let connection = Arc::new(connection);
    let outbox = Arc::new(Outbox::new(connection.role()));
    let writer = {
        let connection = Arc::clone(&connection);
        let outbox = Arc::clone(&outbox);
        move || {
            outbox.send_all(&connection);
            // The reader ends too, and with it the client's place.
            connection.close();
            outbox.close();
        }
    };
    let reader = Reader {
        connection,
        outbox,
        shared: Arc::clone(shared),
        clients: Arc::clone(clients),
        fixtures: None,
        bye: false,
    };
    // Before the first message is read, so an answer finds its writer. A thread that does not
    // start drops the reader, and that closes the connection.
    thread::Builder::new()
        .name("client-out".into())
        .spawn(writer)?;
    thread::Builder::new()
        .name("client-in".into())
        .spawn(move || reader.run())?;
    Ok(())
}

/// Reads the messages of one client. Dropping it ends the connection, also after a panic, and a
/// host that did not say `Bye` counts as crashed (FR-022).
struct Reader {
    connection: Arc<Connection>,
    outbox: Arc<Outbox>,
    shared: Arc<Shared>,
    clients: Arc<Clients>,
    /// The fixtures of the last venue on this connection.
    fixtures: Option<BTreeSet<Id>>,
    bye: bool,
}

impl Drop for Reader {
    fn drop(&mut self) {
        // The stop first: the place of the host is free only after it.
        if self.connection.role() == Role::Host {
            let reason = if self.bye {
                StopReason::Bye
            } else {
                StopReason::Closed
            };
            self.shared.command(Command::Stop(reason));
        }
        self.clients.remove(&self.outbox);
        self.outbox.close();
        self.connection.close();
    }
}

impl Reader {
    fn run(mut self) {
        self.clients.add(&self.outbox);
        let connection = Arc::clone(&self.connection);
        let mut buffer = Vec::new();
        while !self.bye {
            let (kind, result) = match connection.read(&mut buffer) {
                Ok(message) => (message.kind() as u8, self.take(message)),
                Err(ReadError::Refused { kind, reason }) => (kind, Err(reason)),
                Err(ReadError::Fatal { kind, reason }) => {
                    note(format!("connection closed, message kind {kind}: {reason}"));
                    return;
                }
                Err(ReadError::Io(_)) => return,
            };
            if let Err(reason) = result {
                self.outbox.answer(Answer::Refused { kind, reason });
            }
        }
    }

    /// Hands a message to the output thread; a refused one changes nothing. `Connection::read`
    /// lets only the messages of a host through.
    fn take(&mut self, message: Message<'_>) -> Result<(), Reason> {
        match message {
            Message::Venue(parts) => self.venue(*parts),
            Message::Request { universe, .. } if universe != DRIVEN_UNIVERSE => {
                return Err(Reason::Universe);
            }
            Message::Request { slots, .. } => {
                // Without its venue the values mean something else, or nothing.
                self.fixtures.as_ref().ok_or(Reason::NoVenue)?;
                self.shared.request(slots);
            }
            Message::Blackout(stage) => self.shared.command(Command::Blackout(stage)),
            Message::Release => self.shared.command(Command::Release),
            Message::ZoneProtection { on, fixture } => {
                let fixtures = self.fixtures.as_ref().ok_or(Reason::NoVenue)?;
                let scope = match fixture {
                    None => Scope::Venue,
                    Some(id) if fixtures.contains(&id) => Scope::Fixture(id),
                    Some(_) => return Err(Reason::OutOfRange),
                };
                self.shared.command(Command::ZoneProtection(scope, on));
            }
            Message::Bye => self.bye = true,
            _ => return Err(Reason::NotAllowed),
        }
        Ok(())
    }

    /// Checks a venue here, so the output thread only takes it over.
    fn venue(&mut self, parts: VenueParts) {
        let venue = Venue::build(parts);
        let fixtures = venue.parts().fixtures.iter().map(|f| f.id.clone());
        self.fixtures = Some(fixtures.collect());
        let problems = venue.problems();
        let answer = Answer::VenueProblems {
            count: u32::try_from(problems.len()).unwrap_or(u32::MAX),
            codes: problems
                .iter()
                .take(MAX_PROBLEM_CODES)
                .map(link::problem_code)
                .collect(),
        };
        self.shared.command(Command::Venue(Box::new(venue)));
        self.outbox.answer(answer);
    }
}
