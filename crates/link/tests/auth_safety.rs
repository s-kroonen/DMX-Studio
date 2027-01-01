//! Only a client that passes the mutual challenge gets in, in its role; a failed challenge
//! delays the next one and nobody else (FR-025, FR-026, FR-029).

#![cfg(test)]

mod common;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use common::*;
use link::{
    AcceptError, Client, ConnectError, Connection, Kind, Listener, Message, ReadError, Reason,
    Role, Secret, client_answer, nonce, server_proof,
};

/// A listener with its secret in a file, and what it accepts and refuses.
struct Server {
    port: u16,
    folder: PathBuf,
    secret: Secret,
    accepted: Receiver<Result<Connection, AcceptError>>,
}

fn server() -> Server {
    let folder = new_folder("auth");
    let secret = Secret::create(&folder).unwrap();
    let listener = Listener::bind(0).unwrap();
    let port = listener.local_addr().unwrap().port();
    let (sender, accepted) = channel();
    let inner = secret.clone();
    thread::spawn(move || while sender.send(listener.accept(&inner)).is_ok() {});
    Server {
        port,
        folder,
        secret,
        accepted,
    }
}

impl Server {
    fn next(&self) -> Result<Connection, AcceptError> {
        self.accepted.recv_timeout(Duration::from_secs(10)).unwrap()
    }

    fn refused(&self) -> Reason {
        match self.next() {
            Err(AcceptError::Refused(reason)) => reason,
            other => panic!("{other:?}"),
        }
    }

    fn connect(&self, role: Role) -> Result<Client, ConnectError> {
        Client::connect(self.port, &self.folder, role)
    }
}

/// An answer with this secret to this challenge.
fn answer(secret: &Secret, role: u8, server: &[u8; 32]) -> Message<'static> {
    let client = nonce().unwrap();
    Message::Answer {
        role,
        nonce: client,
        mac: client_answer(secret, role, server, &client).unwrap(),
    }
}

#[test]
fn safety_link_host_and_watcher_with_the_secret_get_in() {
    let server = server();
    let _host = server.connect(Role::Host).unwrap();
    assert_eq!(server.next().unwrap().role(), Role::Host);
    let _watcher = server.connect(Role::Watcher).unwrap();
    assert_eq!(server.next().unwrap().role(), Role::Watcher);
}

#[test]
fn safety_link_wrong_secret_refused() {
    let server = server();
    let stream = plain(server.port);
    let challenge = challenge(&stream);
    send(&stream, &answer(&Secret::random().unwrap(), 0, &challenge));
    assert_eq!(refusal(&stream), Reason::WrongAnswer);
    assert_eq!(server.refused(), Reason::WrongAnswer);
}

/// The role is part of the signed text: an answer for a watcher does not make a host.
#[test]
fn safety_link_answer_with_a_changed_role_refused() {
    let server = server();
    let stream = plain(server.port);
    let challenge = challenge(&stream);
    let Message::Answer { nonce, mac, .. } = answer(&server.secret, 1, &challenge) else {
        panic!("an answer")
    };
    let role = 0;
    send(&stream, &Message::Answer { role, nonce, mac });
    assert_eq!(refusal(&stream), Reason::WrongAnswer);
}

#[test]
fn safety_link_replayed_answer_refused() {
    let server = server();
    let first = plain(server.port);
    let recorded = answer(&server.secret, 1, &challenge(&first));
    send(&first, &recorded);
    server.next().unwrap();
    let second = plain(server.port);
    challenge(&second);
    send(&second, &recorded);
    assert_eq!(refusal(&second), Reason::WrongAnswer);
}

/// Also when the bytes drip in: the second counts for the whole challenge.
#[test]
fn safety_link_answer_after_one_second_closed() {
    let server = server();
    let mut stream = plain(server.port);
    challenge(&stream);
    let start = Instant::now();
    for byte in raw(Kind::Answer as u8, &[0; 65]).iter().take(5) {
        stream.write_all(&[*byte]).unwrap();
        thread::sleep(Duration::from_millis(150));
    }
    assert_eq!(refusal(&stream), Reason::TooLate);
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(900), "{took:?}");
    assert!(took < Duration::from_millis(1_900), "{took:?}");
    assert_eq!(server.refused(), Reason::TooLate);
}

#[test]
fn safety_link_message_before_challenge_closed() {
    let server = server();
    let stream = plain(server.port);
    challenge(&stream);
    send(&stream, &Message::Release);
    assert_eq!(refusal(&stream), Reason::NotAllowed);
    assert_eq!(server.refused(), Reason::NotAllowed);
}

/// CS-4: a browser request fails the length limit.
#[test]
fn safety_link_http_request_closed() {
    let server = server();
    let mut stream = plain(server.port);
    challenge(&stream);
    stream.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    let refused = server.refused();
    assert!(
        matches!(refused, Reason::UnknownKind | Reason::TooLong),
        "{refused:?}"
    );
}

/// A program on the port that does not know the secret: the host reports it and sends nothing
/// after its answer.
#[test]
fn safety_link_fake_output_process_fails_host_check() {
    let folder = new_folder("fake");
    Secret::create(&folder).unwrap();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let fake = thread::spawn(move || {
        let (stream, _) = socket.accept().unwrap();
        send(&stream, &Message::Challenge { nonce: [1; 32] });
        let mut answer = [0; 70];
        (&stream).read_exact(&mut answer).unwrap();
        let guess = Secret::random().unwrap();
        let client = answer[6..38].try_into().unwrap();
        let mac = server_proof(&guess, &[1; 32], &client).unwrap();
        send(&stream, &Message::Proof { mac });
        let mut rest = Vec::new();
        let _ = (&stream).read_to_end(&mut rest);
        (answer, rest)
    });
    let result = Client::connect(port, &folder, Role::Host);
    assert!(
        matches!(result, Err(ConnectError::FalseOutputProcess)),
        "{result:?}"
    );
    let (answer, rest) = fake.join().unwrap();
    assert!(rest.is_empty(), "nothing after the answer");
    let secret = std::fs::read(folder.join(link::FILE_NAME)).unwrap();
    assert!(!answer.windows(32).any(|part| part == secret), "never sent");
}

#[test]
fn safety_link_role_outside_host_and_watcher_refused() {
    let server = server();
    let stream = plain(server.port);
    let challenge = challenge(&stream);
    send(&stream, &answer(&server.secret, 2, &challenge));
    assert_eq!(refusal(&stream), Reason::UnknownRole);
}

#[test]
fn safety_link_second_host_refused() {
    let server = server();
    let _first = server.connect(Role::Host).unwrap();
    let connection = server.next().unwrap();
    let start = Instant::now();
    let second = server.connect(Role::Host);
    assert!(
        matches!(second, Err(ConnectError::Refused(Reason::HostTaken))),
        "{second:?}"
    );
    assert_eq!(server.refused(), Reason::HostTaken);
    // The place is free again once the first connection is gone.
    drop(connection);
    server.connect(Role::Host).unwrap();
    assert!(start.elapsed() < Duration::from_millis(900), "no pause");
}

#[test]
fn safety_link_fifth_watcher_refused() {
    let server = server();
    let mut taken = Vec::new();
    for _ in 0..4 {
        let client = server.connect(Role::Watcher).unwrap();
        taken.push((client, server.next().unwrap()));
    }
    let fifth = server.connect(Role::Watcher);
    assert!(
        matches!(fifth, Err(ConnectError::Refused(Reason::WatchersFull))),
        "{fifth:?}"
    );
    server.refused();
    server.connect(Role::Host).unwrap();
}

#[test]
fn safety_link_watcher_control_message_refused() {
    let server = server();
    let mut watcher = server.connect(Role::Watcher).unwrap();
    let connection = server.next().unwrap();
    let slots = [255; 512];
    let mut buffer = Vec::new();
    for message in [
        Message::Request {
            universe: 1,
            slots: &slots,
        },
        Message::Release,
        Message::ZoneProtection {
            on: false,
            fixture: None,
        },
        Message::Venue(Box::new(parts())),
        Message::Bye,
    ] {
        watcher.send(&message).unwrap();
        let result = connection.read(&mut buffer);
        assert!(
            matches!(
                result,
                Err(ReadError::Refused {
                    reason: Reason::NotAllowed,
                    ..
                })
            ),
            "{result:?}"
        );
    }
}

#[test]
fn safety_link_failed_challenge_delays_next_accept() {
    let server = server();
    let stream = plain(server.port);
    let first = challenge(&stream);
    let start = Instant::now();
    send(&stream, &answer(&Secret::random().unwrap(), 0, &first));
    assert_eq!(refusal(&stream), Reason::WrongAnswer);
    let _host = server.connect(Role::Host).unwrap();
    let took = start.elapsed();
    assert!(took >= Duration::from_secs(1), "{took:?}");
    assert!(took < Duration::from_secs(3), "{took:?}");
}

#[test]
fn safety_link_failed_challenge_leaves_connected_host_alone() {
    let server = server();
    let mut host = server.connect(Role::Host).unwrap();
    let connection = server.next().unwrap();
    let intruder = plain(server.port);
    let first = challenge(&intruder);
    send(&intruder, &answer(&Secret::random().unwrap(), 0, &first));
    let end = Instant::now() + Duration::from_millis(900);
    let mut buffer = Vec::new();
    let mut slowest = Duration::ZERO;
    while Instant::now() < end {
        let start = Instant::now();
        host.send(&Message::Release).unwrap();
        assert_eq!(connection.read(&mut buffer).unwrap(), Message::Release);
        slowest = slowest.max(start.elapsed());
        thread::sleep(Duration::from_millis(10));
    }
    assert!(slowest < Duration::from_millis(200), "{slowest:?}");
}
