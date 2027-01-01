//! The update thread: one request per period in use (FR-010 to FR-012, research R-4).

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use link::{Client, Message, Reason, Receiver, Status, WriteError};
use venue::DRIVEN_UNIVERSE;

use crate::{Control, Engine, SLOTS, Scope};

/// The longest sleep between two looks at the controls, so that a blackout goes out at once
/// also at a low rate.
const LOOK: Duration = Duration::from_millis(20);

/// The longest time without a request: at a period above it the last request goes out again, so
/// the output process does not take a slow rate for a stopped host (250 ms).
const KEEP_ALIVE: Duration = Duration::from_millis(100);

/// The wait for the answer to the first venue.
const VENUE_TIME: Duration = Duration::from_secs(10);

/// When updates are due, on a clock in microseconds the caller reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pace {
    /// The due time of the last update.
    last_due: Option<u64>,
    now: u64,
}

impl Pace {
    /// True at most once per period: the lateness of the update in microseconds when one is due.
    /// Updates that were missed by a whole period are left out, not caught up. A time before the
    /// last one counts as the last one.
    pub fn poll(&mut self, now: u64, period: u32) -> Option<u64> {
        self.now = self.now.max(now);
        let due = match self.last_due {
            None => self.now,
            Some(last) => last + u64::from(period),
        };
        let late = self.now.checked_sub(due)?;
        let missed = late >= u64::from(period);
        self.last_due = Some(if missed { self.now } else { due });
        Some(late)
    }

    /// The time until the next update is due.
    pub fn wait(&self, period: u32) -> Duration {
        let due = self.last_due.map_or(0, |last| last + u64::from(period));
        Duration::from_micros(due.saturating_sub(self.now))
    }
}

/// How late updates start: a count per microsecond up to 50 ms, allocated once (SC-004).
#[derive(Debug, Clone)]
pub struct Lateness {
    buckets: Box<[u32]>,
    /// Updates later than the last bucket.
    pub overflow: u32,
    /// The latest one, in microseconds.
    pub max_us: u64,
    /// How many updates.
    pub count: u64,
}

impl Default for Lateness {
    fn default() -> Self {
        Self {
            buckets: vec![0; 50_000].into_boxed_slice(),
            overflow: 0,
            max_us: 0,
            count: 0,
        }
    }
}

impl Lateness {
    /// Counts one update.
    pub fn record(&mut self, late_us: u64) {
        let bucket = usize::try_from(late_us)
            .ok()
            .and_then(|late| self.buckets.get_mut(late));
        match bucket {
            Some(bucket) => *bucket += 1,
            None => self.overflow += 1,
        }
        self.max_us = self.max_us.max(late_us);
        self.count += 1;
    }

    /// The lateness that `percent` of the updates stay at or under, in microseconds.
    pub fn percentile(&self, percent: u64) -> u64 {
        let wanted = (self.count * percent).div_ceil(100);
        let mut seen = 0;
        for (late, count) in (0..).zip(&self.buckets) {
            seen += u64::from(*count);
            if seen >= wanted {
                return late;
            }
        }
        self.max_us
    }
}

/// The connection to the output process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkState {
    /// The venue is on its way; no request goes out yet.
    Starting,
    /// Requests go out.
    Running,
    /// The connection failed; the engine keeps its values.
    Lost(String),
    /// Stopped on purpose.
    Stopped,
}

/// What the output process said.
#[derive(Debug, Clone, Default)]
struct Heard {
    status: Option<Status>,
    problems: Option<(u32, Vec<u16>)>,
    refused: Option<(u8, Reason)>,
}

const RUN: u8 = 0;
/// Stop with `Bye`.
const STOP: u8 = 1;
/// Close without `Bye`: the output process treats it as a crash.
const ABANDON: u8 = 2;

#[derive(Debug)]
struct Shared {
    engine: Mutex<Engine>,
    state: Mutex<LinkState>,
    heard: Mutex<Heard>,
    /// A venue was answered, or the connection ended.
    news: Condvar,
    lateness: Mutex<Lateness>,
    order: AtomicU8,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The engine on its thread.
#[derive(Debug)]
pub struct EngineHandle {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

/// Runs the engine on its own thread: the venue first, then one request per period in use over
/// the link (FR-010, FR-021).
pub fn spawn(engine: Engine, link: Client) -> EngineHandle {
    let mut handle = EngineHandle {
        shared: Arc::new(Shared {
            engine: Mutex::new(engine),
            state: Mutex::new(LinkState::Starting),
            heard: Mutex::default(),
            news: Condvar::new(),
            lateness: Mutex::default(),
            order: AtomicU8::new(RUN),
        }),
        thread: None,
    };
    handle.reconnect(link);
    handle
}

impl EngineHandle {
    /// Runs a call on the engine between two updates. It holds the updates back, so it is
    /// short: after 250 ms without a request the output process blacks out.
    pub fn with<T>(&self, call: impl FnOnce(&mut Engine) -> T) -> T {
        call(&mut lock(&self.shared.engine))
    }

    /// The connection.
    pub fn link_state(&self) -> LinkState {
        lock(&self.shared.state).clone()
    }

    /// The last status of the output process.
    pub fn status(&self) -> Option<Status> {
        lock(&self.shared.heard).status
    }

    /// The count and the codes of the problems the output process found in the last venue.
    pub fn venue_problems(&self) -> Option<(u32, Vec<u16>)> {
        lock(&self.shared.heard).problems.clone()
    }

    /// The last message the output process refused: its kind byte and the reason.
    pub fn refused(&self) -> Option<(u8, Reason)> {
        lock(&self.shared.heard).refused
    }

    /// How late the updates started.
    pub fn lateness(&self) -> Lateness {
        lock(&self.shared.lateness).clone()
    }

    /// Goes on with the same engine over a new connection, after the last one was lost.
    pub fn reconnect(&mut self, link: Client) {
        self.end(ABANDON);
        self.shared.order.store(RUN, Ordering::SeqCst);
        *lock(&self.shared.state) = LinkState::Starting;
        *lock(&self.shared.heard) = Heard::default();
        lock(&self.shared.engine).start_over();
        let shared = Arc::clone(&self.shared);
        let thread = thread::Builder::new()
            .name("engine".into())
            .spawn(move || run(&shared, link));
        match thread {
            Ok(thread) => self.thread = Some(thread),
            Err(error) => *lock(&self.shared.state) = LinkState::Lost(error.to_string()),
        }
    }

    /// Stops on purpose: the output process takes a normal blackout that the next host lifts.
    pub fn stop(&mut self) {
        self.end(STOP);
    }

    fn end(&mut self, order: u8) {
        self.shared.order.store(order, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            // A panic of the thread already closed its connection.
            let _ = thread.join();
        }
    }
}

impl Drop for EngineHandle {
    /// Without [`EngineHandle::stop`] nothing says that the host stops on purpose, so the
    /// output process treats it as a fault.
    fn drop(&mut self) {
        self.end(ABANDON);
    }
}

fn run(shared: &Arc<Shared>, mut link: Client) {
    let listener = link.receiver().and_then(|receiver| {
        let shared = Arc::clone(shared);
        thread::Builder::new()
            .name("engine-link".into())
            .spawn(move || listen(&shared, receiver))
    });
    let end = match &listener {
        Ok(_) => updates(shared, &mut link),
        Err(error) => LinkState::Lost(error.to_string()),
    };
    link.close();
    if let Ok(listener) = listener {
        let _ = listener.join();
    }
    *lock(&shared.state) = end;
}

/// Reads what the output process sends until the connection ends.
fn listen(shared: &Shared, mut receiver: Receiver) {
    loop {
        let message = receiver.read();
        let mut heard = lock(&shared.heard);
        match message {
            Ok(Message::Status(status)) => {
                heard.status = Some(status);
                drop(heard);
                lock(&shared.engine).set_output_status(status);
            }
            Ok(Message::VenueProblems { count, codes }) => {
                heard.problems = Some((count, codes));
                shared.news.notify_all();
            }
            Ok(Message::Refused { kind, reason }) => heard.refused = Some((kind, reason)),
            Ok(_) | Err(link::ReadError::Refused { .. }) => {}
            Err(error) => {
                drop(heard);
                *lock(&shared.state) = LinkState::Lost(error.to_string());
                shared.news.notify_all();
                return;
            }
        }
    }
}

fn is_lost(shared: &Shared) -> Option<LinkState> {
    let state = lock(&shared.state).clone();
    matches!(state, LinkState::Lost(_)).then_some(state)
}

/// Sends until an order or a lost connection ends it; the state after it.
fn updates(shared: &Shared, link: &mut Client) -> LinkState {
    match updates_until_error(shared, link) {
        Ok(end) => end,
        Err(error) => LinkState::Lost(error.to_string()),
    }
}

fn updates_until_error(shared: &Shared, link: &mut Client) -> Result<LinkState, WriteError> {
    let mut sender = Sender {
        shared,
        link,
        start: Instant::now(),
        slots: [0; SLOTS],
        sent: Instant::now(),
    };
    sender.controls()?;
    if let Err(end) = wait_for_problems(shared) {
        if shared.order.load(Ordering::SeqCst) == STOP && end == LinkState::Stopped {
            // A stop on purpose is no fault, also before the first request.
            sender.link.send(&Message::Bye)?;
        }
        return Ok(end);
    }
    {
        // The other thread may have found the connection lost already.
        let mut state = lock(&shared.state);
        if *state == LinkState::Starting {
            *state = LinkState::Running;
        }
    }
    let mut pace = Pace::default();
    loop {
        if let Some(lost) = is_lost(shared) {
            return Ok(lost);
        }
        let changed = sender.controls()?;
        match shared.order.load(Ordering::SeqCst) {
            RUN => {}
            STOP => {
                sender.link.send(&Message::Bye)?;
                return Ok(LinkState::Stopped);
            }
            _ => return Ok(LinkState::Stopped),
        }
        let now = Instant::now();
        let period = lock(&shared.engine).period_in_use();
        let late = pace.poll(micros(now - sender.start), period);
        if let Some(late) = late {
            lock(&shared.lateness).record(late);
        }
        if late.is_some() || changed {
            sender.update()?;
        } else if sender.sent.elapsed() >= KEEP_ALIVE {
            sender.request()?;
        }
        thread::sleep(pace.wait(period).saturating_sub(now.elapsed()).min(LOOK));
    }
}

/// Sends the engine's requests and controls.
struct Sender<'a> {
    shared: &'a Shared,
    link: &'a mut Client,
    start: Instant,
    slots: [u8; SLOTS],
    /// When the last request went out.
    sent: Instant,
}

impl Sender<'_> {
    /// Computes the request and sends it.
    fn update(&mut self) -> Result<(), WriteError> {
        let now = u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.slots = *lock(&self.shared.engine).update(now);
        self.request()
    }

    fn request(&mut self) -> Result<(), WriteError> {
        self.sent = Instant::now();
        self.link.send(&Message::Request {
            universe: DRIVEN_UNIVERSE,
            slots: &self.slots,
        })
    }

    /// Sends every waiting control in order; true when there was one. The engine is free while a
    /// message goes out.
    fn controls(&mut self) -> Result<bool, WriteError> {
        let mut any = false;
        loop {
            let Some(control) = lock(&self.shared.engine).take_control() else {
                return Ok(any);
            };
            any = true;
            let message = match control {
                Control::Venue => {
                    let parts = lock(&self.shared.engine).venue().parts().clone();
                    Message::Venue(Box::new(parts))
                }
                Control::Blackout(stage) => Message::Blackout(stage),
                Control::Release => {
                    // The values of this moment first: at a low rate the output process holds
                    // older ones, and the release would light them.
                    self.update()?;
                    Message::Release
                }
                Control::ZoneProtection { scope, on } => Message::ZoneProtection {
                    on,
                    fixture: match scope {
                        Scope::Venue => None,
                        Scope::Fixture(id) => Some(id),
                    },
                },
            };
            self.link.send(&message)?;
        }
    }
}

fn micros(time: Duration) -> u64 {
    u64::try_from(time.as_micros()).unwrap_or(u64::MAX)
}

/// Waits until the output process answered the first venue.
fn wait_for_problems(shared: &Shared) -> Result<(), LinkState> {
    let deadline = Instant::now() + VENUE_TIME;
    let mut heard = lock(&shared.heard);
    while heard.problems.is_none() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(LinkState::Lost("no answer to the venue".into()));
        }
        if shared.order.load(Ordering::SeqCst) != RUN {
            return Err(LinkState::Stopped);
        }
        heard = shared
            .news
            .wait_timeout(heard, left.min(LOOK))
            .unwrap_or_else(PoisonError::into_inner)
            .0;
        if let Some(lost) = is_lost(shared) {
            return Err(lost);
        }
    }
    Ok(())
}
