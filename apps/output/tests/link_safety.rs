//! Broken messages, wrong clients and slow clients leave the output as it is (FR-021, FR-025,
//! FR-026).

#![cfg(test)]

mod common;

use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use common::*;
use link::{
    Client, ConnectError, Kind, Listener, Message, Reason, Role, Secret, Sender, client_answer,
    nonce, read, write,
};
use output_process::clients::{Clients, serve};
use output_process::output_thread::Shared;

#[test]
fn host_process() {
    run_host();
}

/// A connected host as a plain socket, to send broken messages.
struct RawHost {
    stream: TcpStream,
}

impl RawHost {
    fn connect(output: &OutputProcess) -> Self {
        let stream = TcpStream::connect(("127.0.0.1", output.port)).unwrap();
        let mut buffer = Vec::new();
        let first = read(&mut &stream, &mut buffer, Sender::OutputProcess).unwrap();
        let Message::Challenge { nonce: server } = first else {
            panic!("{first:?}")
        };
        let secret = Secret::load(&output.secret_folder()).unwrap();
        let client = nonce().unwrap();
        let mac = client_answer(&secret, 0, &server, &client).unwrap();
        let mut host = Self { stream };
        host.send(&Message::Answer {
            role: 0,
            nonce: client,
            mac,
        });
        host
    }

    fn send(&mut self, message: &Message<'_>) {
        write(&mut self.stream, &mut Vec::new(), message).unwrap();
    }

    fn send_raw(&mut self, kind: u8, payload: &[u8]) {
        let length = payload.len() as u32 + 1;
        let mut bytes = length.to_le_bytes().to_vec();
        bytes.push(kind);
        bytes.extend_from_slice(payload);
        self.stream.write_all(&bytes).unwrap();
    }

    /// The next refusal: its kind byte and the reason.
    fn refusal(&mut self) -> (u8, Reason) {
        let mut buffer = Vec::new();
        let deadline = Deadline::new();
        loop {
            deadline.check("the refusal");
            match read(&mut self.stream, &mut buffer, Sender::OutputProcess).unwrap() {
                Message::Refused { kind, reason } => return (kind, reason),
                _ => continue,
            }
        }
    }
}

#[test]
fn safety_broken_messages_are_refused_and_the_state_stays() {
    let output = OutputProcess::start();
    let mut host = RawHost::connect(&output);
    let mut slots = [0; 512];
    slots[WASH_DIMMER - 1] = 200;
    let universe = 1;
    let request = Message::Request {
        universe,
        slots: &slots,
    };
    // Values without their venue go nowhere.
    host.send(&request);
    assert_eq!(host.refusal(), (Kind::Request as u8, Reason::NoVenue));
    let off = Message::ZoneProtection {
        on: false,
        fixture: None,
    };
    host.send(&off);
    let refused = (Kind::ZoneProtection as u8, Reason::NoVenue);
    assert_eq!(host.refusal(), refused);
    host.send(&Message::Venue(Box::new(venue_parts("plain"))));
    let broken: [(Kind, &[u8], Reason); 6] = [
        (Kind::Venue, b"{\"id\":", Reason::VenueJson),
        (Kind::Blackout, &[2], Reason::OutOfRange),
        (Kind::Request, &[1, 0, 255], Reason::WrongSize),
        (Kind::ZoneProtection, b"\x00nobody", Reason::OutOfRange),
        (Kind::Status, &[0; 9], Reason::NotAllowed),
        (Kind::Release, &[], Reason::NotAllowed),
    ];
    let mut lit = None;
    for round in 0..40 {
        host.send(&request);
        if let Some((kind, payload, reason)) = broken.get(round).filter(|b| b.0 != Kind::Release) {
            host.send_raw(*kind as u8, payload);
            assert_eq!(host.refusal(), (*kind as u8, *reason));
        }
        thread::sleep(Duration::from_millis(20));
        let records = output.records();
        lit = lit.or_else(|| records.iter().position(Record::is_lit));
    }
    let records = output.records();
    let lit = lit.expect("lit");
    for record in &records[lit..] {
        assert_eq!(record.value(WASH_DIMMER), Some(200), "the last state");
    }
}

/// A length above the limit ends the connection, and that is a fault of the host.
#[test]
fn safety_oversized_message_closes_the_host_connection() {
    let output = OutputProcess::start();
    let mut host = RawHost::connect(&output);
    host.send(&Message::Venue(Box::new(venue_parts("plain"))));
    let mut slots = [0; 512];
    slots[WASH_DIMMER - 1] = 200;
    let deadline = Deadline::new();
    while !output.records().iter().any(Record::is_lit) {
        deadline.check("lit");
        host.send(&Message::Request {
            universe: 1,
            slots: &slots,
        });
        thread::sleep(Duration::from_millis(20));
    }
    let lit = output.records().len() - 1;
    host.stream.write_all(&[255, 255, 255, 255, 5]).unwrap();
    output.wait_for(lit, "dark", Record::is_dark);
}

#[test]
fn safety_second_host_and_wrong_secret_refused_end_to_end() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["set wash dimmer 200"]);
    let lit = output.wait_for(0, "lit", |r| r.value(WASH_DIMMER) == Some(200));
    let (_second, state) = Host::start_only(&output, "plain");
    assert!(state.contains("another host is connected"), "{state}");
    let folder = new_folder().join("other");
    Secret::create(&folder).unwrap();
    let result = Client::connect(output.port, &folder, Role::Host);
    assert!(
        matches!(result, Err(ConnectError::Refused(Reason::WrongAnswer))),
        "{result:?}"
    );
    // The first host did not notice.
    for record in &output.more(20)[lit..] {
        assert_eq!(record.value(WASH_DIMMER), Some(200));
    }
}

#[test]
fn safety_watcher_reads_status_and_frames_and_controls_nothing() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["set wash dimmer 200"]);
    let lit = output.wait_for(0, "lit", |r| r.value(WASH_DIMMER) == Some(200));
    let mut watcher = output.client(Role::Watcher);
    let mut receiver = watcher.receiver().unwrap();
    let (mut status, mut frame, mut refused) = (false, false, Vec::new());
    watcher
        .send(&Message::Blackout(venue::BlackoutStage::Hard))
        .unwrap();
    watcher.send(&Message::Bye).unwrap();
    let deadline = Deadline::new();
    while !(status && frame && refused.len() == 2) {
        deadline.check("status, frame and refusals");
        match receiver.read().unwrap() {
            Message::Status(state) => {
                assert_eq!(state.blackout, None);
                status = true;
            }
            Message::Frame { universe, slots } => {
                assert_eq!((universe, slots[WASH_DIMMER - 1]), (1, 200));
                frame = true;
            }
            Message::Refused { kind, reason } => refused.push((kind, reason)),
            other => panic!("{other:?}"),
        }
    }
    let kinds = [Kind::Blackout, Kind::Bye].map(|kind| (kind as u8, Reason::NotAllowed));
    assert_eq!(refused, kinds);
    drop(watcher);
    for record in &output.more(10)[lit..] {
        assert_eq!(record.value(WASH_DIMMER), Some(200));
    }
}

/// The output thread leaves a frame for a watcher whose socket is full, and does not wait.
#[test]
fn safety_watcher_that_stops_reading_does_not_delay_the_output_thread() {
    let folder = new_folder().join("secret");
    let secret = Secret::create(&folder).unwrap();
    let listener = Listener::bind(0).unwrap();
    let port = listener.local_addr().unwrap().port();
    let watcher = thread::spawn(move || Client::connect(port, &folder, Role::Watcher).unwrap());
    let connection = listener.accept(&secret).unwrap();
    let watcher = watcher.join().unwrap();
    let clients = Arc::new(Clients::default());
    serve(connection, &Arc::new(Shared::default()), &clients).unwrap();
    // Far more than the socket holds, and nobody reads.
    let slots = [7; 512];
    let end = Instant::now() + Duration::from_secs(2);
    let mut slowest = Duration::ZERO;
    let mut frames = 0u32;
    while Instant::now() < end {
        let start = Instant::now();
        clients.frame(1, &slots);
        slowest = slowest.max(start.elapsed());
        frames += 1;
        if frames.is_multiple_of(64) {
            thread::yield_now();
        }
    }
    assert!(frames > 20_000, "{frames} frames");
    assert!(slowest < Duration::from_millis(100), "{slowest:?}");
    drop(watcher);
}

#[test]
fn a_killed_output_process_is_reported_and_the_live_values_stay() {
    let mut output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["set wash dimmer 123"]);
    output.kill();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !host.ask("state").starts_with("Lost") {
        assert!(Instant::now() < deadline, "the host does not notice");
        thread::sleep(Duration::from_millis(10));
    }
    // A new output process gets the venue and the values the engine kept.
    let mut next = OutputProcess::try_start(output.port, &[]);
    while next.is_none() {
        assert!(Instant::now() < deadline, "the port stays taken");
        next = OutputProcess::try_start(output.port, &[]);
    }
    let next = next.unwrap();
    // The host reads the secret of the folder it was started with.
    let secret = std::fs::read(next.secret_folder().join(link::FILE_NAME)).unwrap();
    std::fs::write(output.secret_folder().join(link::FILE_NAME), secret).unwrap();
    assert_eq!(host.ask(&format!("reconnect {}", next.port)), "Running");
    next.wait_for(0, "the kept value", |r| r.value(WASH_DIMMER) == Some(123));
}
