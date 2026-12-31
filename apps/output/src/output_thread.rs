//! The output loop on its own thread (FR-020, FR-022, research R-4).
//!
//! The connection threads put requests and commands into [`Shared`]; the output thread takes
//! them, ticks the [`OutputLoop`] and passes its state to the clients. It waits for nobody but
//! its own clock, and a tick without a command allocates nothing (FR-011).

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use output::{Output, OutputError, OutputLoop};
use safety::{CheckedFrame, Millis, Origin, Request, SafetyCheck, Scope, Stage, Trigger};
use venue::{BlackoutStage, DRIVEN_UNIVERSE, IdError, Venue};

use crate::clients::Clients;
use crate::rate::{MIN_PERIOD_US, RateRule};

/// Commands that may wait; a host that sends more waits itself.
const COMMANDS: usize = 64;

/// The longest time between two reports of the status to the clients.
const STATUS_TIME: Duration = Duration::from_secs(1);

/// Why the host is gone. A silent host is found by the output loop itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// It stopped on purpose: normal blackout, lifted by the first request of the next host.
    Bye,
    /// The connection closed without `Bye`: blackout at the venue's fault stage.
    Closed,
}

/// What a connection thread asks of the output thread besides requests.
#[derive(Debug)]
pub enum Command {
    /// The host's venue, built and checked.
    Venue(Box<Venue>),
    /// Blackout from the operator.
    Blackout(BlackoutStage),
    /// The operator releases blackout.
    Release,
    /// Zone protection from the host.
    ZoneProtection(Scope, bool),
    /// The host is gone.
    Stop(StopReason),
}

impl Command {
    /// Blackout, release and a stop go out at once, not at the next period.
    fn is_urgent(&self) -> bool {
        matches!(self, Self::Blackout(_) | Self::Release | Self::Stop(_))
    }
}

/// The latest request of the driven universe and the commands, in their order.
#[derive(Debug)]
struct Inbox {
    slots: [u8; safety::SLOTS],
    at: Millis,
    fresh: bool,
    commands: VecDeque<Command>,
}

/// Between the connection threads and the output thread.
#[derive(Debug)]
pub struct Shared {
    inbox: Mutex<Inbox>,
    /// Wakes the output thread.
    news: Condvar,
    /// Wakes a connection thread that waits for room.
    room: Condvar,
    start: Instant,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            inbox: Mutex::new(Inbox {
                slots: [0; safety::SLOTS],
                at: 0,
                fresh: false,
                // Room for the stop of the host, which never waits.
                commands: VecDeque::with_capacity(2 * COMMANDS),
            }),
            news: Condvar::new(),
            room: Condvar::new(),
            start: Instant::now(),
        }
    }
}

impl Shared {
    /// Microseconds since the start.
    pub fn now_us(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_micros()).unwrap_or(u64::MAX)
    }

    fn now(&self) -> Millis {
        self.now_us() / 1_000
    }

    fn lock(&self) -> MutexGuard<'_, Inbox> {
        self.inbox.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The latest request of universe 1; one that was not taken yet is replaced.
    pub fn request(&self, slots: &[u8; safety::SLOTS]) {
        let now = self.now();
        let mut inbox = self.lock();
        inbox.slots = *slots;
        inbox.at = now;
        inbox.fresh = true;
        drop(inbox);
        self.news.notify_one();
    }

    /// A command, applied in order and before the request that waits. Waits for room when the
    /// host sends faster than the output thread takes; a stop never waits.
    pub fn command(&self, command: Command) {
        let mut inbox = self.lock();
        if let Command::Stop(_) = command {
            // Nothing of a host that is gone goes out any more.
            inbox.fresh = false;
        } else {
            while inbox.commands.len() >= COMMANDS {
                inbox = self
                    .room
                    .wait(inbox)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }
        inbox.commands.push_back(command);
        drop(inbox);
        self.news.notify_one();
    }
}

/// Keeps the last frame that went out, for the watchers.
#[derive(Debug)]
struct Watched<O> {
    output: O,
    last: [u8; safety::SLOTS],
    sent: bool,
}

impl<O: Output> Output for Watched<O> {
    fn send(&mut self, frame: &CheckedFrame, now: Millis) -> Result<(), OutputError> {
        self.output.send(frame, now)?;
        self.last = *frame.slots();
        self.sent = true;
        Ok(())
    }

    fn device_blackout(&mut self, now: Millis) -> Result<(), OutputError> {
        self.output.device_blackout(now)
    }
}

/// The output loop with its inbox, its rate and its clients.
#[derive(Debug)]
pub struct OutputThread<O: Output> {
    output: OutputLoop<Watched<O>>,
    shared: Arc<Shared>,
    clients: Arc<Clients>,
    rate: RateRule,
    /// Start of the last tick.
    last_tick: u64,
    /// The last tick came early for a command; the next one keeps its distance, so commands
    /// cannot raise the rate.
    was_urgent: bool,
    overruns: u32,
    failing: bool,
    reported: Option<(link::Status, u64)>,
}

impl<O: Output> OutputThread<O> {
    /// An output thread without a venue: normal blackout until a host sends a venue and a
    /// request (FR-022).
    pub fn new(output: O, shared: Arc<Shared>, clients: Arc<Clients>) -> Result<Self, IdError> {
        let output = Watched {
            output,
            last: [0; safety::SLOTS],
            sent: false,
        };
        Ok(Self {
            output: OutputLoop::new(SafetyCheck::new(&no_venue()?), output),
            shared,
            clients,
            rate: RateRule::new(MIN_PERIOD_US),
            last_tick: 0,
            was_urgent: false,
            overruns: 0,
            failing: false,
            reported: None,
        })
    }

    /// Ticks for as long as the process lives.
    pub fn run(mut self) {
        loop {
            self.wait();
            self.tick();
        }
    }

    /// Waits until a tick is due: at once for an urgent command, 0.9 periods after the last
    /// start with a request or another command, 1.5 periods after it without.
    fn wait(&mut self) {
        let period = u64::from(self.rate.period());
        let mut inbox = self.shared.lock();
        loop {
            let urgent = !self.was_urgent && inbox.commands.iter().any(Command::is_urgent);
            let distance = if urgent {
                0
            } else if inbox.fresh || !inbox.commands.is_empty() {
                period * 9 / 10
            } else {
                period * 3 / 2
            };
            let due = self.last_tick + distance;
            let left = due.saturating_sub(self.shared.now_us());
            if left == 0 {
                self.was_urgent = urgent;
                return;
            }
            inbox = self
                .shared
                .news
                .wait_timeout(inbox, Duration::from_micros(left))
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// One update: the commands, the latest request, the output loop, the rate and the clients.
    pub fn tick(&mut self) {
        let start = self.shared.now_us();
        self.last_tick = start;
        let period = self.rate.period();
        self.take_commands();
        self.take_request();
        let result = self.output.tick(self.shared.now());
        self.log(&result);
        let end = self.shared.now_us();
        let time = u32::try_from(end - start).unwrap_or(u32::MAX);
        if time > period {
            self.overruns = self.overruns.saturating_add(1);
        }
        self.rate.record(end, time);
        self.report(end);
    }

    fn take_commands(&mut self) {
        // One at a time: the connection threads never wait for a venue change.
        loop {
            let command = self.shared.lock().commands.pop_front();
            let Some(command) = command else {
                return;
            };
            self.shared.room.notify_all();
            self.apply(command);
        }
    }

    fn apply(&mut self, command: Command) {
        let now = self.shared.now();
        match command {
            Command::Venue(venue) => self.output.check().update_venue(&venue),
            Command::Blackout(stage) => {
                let stage = match stage {
                    BlackoutStage::Normal => Stage::Normal,
                    BlackoutStage::Hard => Stage::Hard,
                };
                self.output.check().blackout(stage, Trigger::Operator, now);
            }
            Command::Release => self.output.check().release(),
            Command::ZoneProtection(scope, on) => {
                let result = self
                    .output
                    .check()
                    .set_zone_protection(scope, on, Origin::Host);
                if let Err(error) = result {
                    eprintln!("zone protection stays as it is: {error}");
                }
            }
            Command::Stop(StopReason::Bye) => self.output.source_stopped(Stage::Normal, now),
            Command::Stop(StopReason::Closed) => {
                let stage = self.output.check().fault_stage();
                self.output.source_stopped(stage, now);
            }
        }
    }

    fn take_request(&mut self) {
        let mut inbox = self.shared.lock();
        // A command that arrived after `take_commands` comes before this request.
        if !inbox.fresh || !inbox.commands.is_empty() {
            return;
        }
        inbox.fresh = false;
        let request = Request::from_slots(inbox.slots);
        let at = inbox.at;
        drop(inbox);
        self.output.request(&request, at);
    }

    /// One line when the output starts to fail and one when it works again.
    fn log(&mut self, result: &Result<(), OutputError>) {
        match result {
            Err(error) if !self.failing => eprintln!("the output is dark: {error}"),
            Ok(()) if self.failing => eprintln!("the output works again"),
            _ => {}
        }
        self.failing = result.is_err();
    }

    /// The status to every client after a change and once a second, the frame to the watchers.
    fn report(&mut self, now: u64) {
        let watched = self.output.output_mut();
        if std::mem::take(&mut watched.sent) {
            self.clients.frame(DRIVEN_UNIVERSE, &watched.last);
        }
        let blackout = self
            .output
            .check()
            .blackout_stage()
            .map(|stage| match stage {
                Stage::Normal => BlackoutStage::Normal,
                Stage::Hard => BlackoutStage::Hard,
            });
        let status = link::Status {
            period_us: self.rate.period(),
            blackout,
            overruns: self.overruns,
        };
        let due = self.reported.is_none_or(|(last, at)| {
            last.period_us != status.period_us
                || last.blackout != status.blackout
                || u128::from(now - at) >= STATUS_TIME.as_micros()
        });
        if due {
            self.reported = Some((status, now));
            self.clients.status(status);
        }
    }
}

/// The venue before a host sent one: no fixtures, so every slot stays 0.
fn no_venue() -> Result<Venue, IdError> {
    Ok(Venue::build(venue::VenueParts {
        id: venue::Id::new("none")?,
        name: String::new(),
        profiles: Vec::new(),
        fixtures: Vec::new(),
        groups: Vec::new(),
        room: None,
        zones: Some(Vec::new()),
        safety: venue::SafetySettings::default(),
    }))
}
