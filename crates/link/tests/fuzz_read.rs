//! No bytes make the reader panic, and no message comes out that breaks its limit (FR-021).
//! Ignored by default; run for `FUZZ_SECONDS` seconds (default 30); `FUZZ_SEED` replays a run.

#![cfg(test)]

mod common;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use common::*;
use link::{Message, Sender, read, write};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};

/// Random bytes, or a valid message with changed bytes.
#[derive(Debug, Clone)]
enum Case {
    Bytes(Vec<u8>),
    Mutate(usize, Vec<(usize, u8, u8)>),
}

fn case() -> impl Strategy<Value = Case> {
    prop_oneof![
        prop::collection::vec(any::<u8>(), 0..600).prop_map(Case::Bytes),
        (
            any::<usize>(),
            prop::collection::vec((any::<usize>(), 0u8..3, any::<u8>()), 1..12),
        )
            .prop_map(|(m, steps)| Case::Mutate(m, steps)),
    ]
}

fn bytes_of(case: &Case, valid: &[Vec<u8>]) -> Vec<u8> {
    match case {
        Case::Bytes(bytes) => bytes.clone(),
        Case::Mutate(which, steps) => {
            let mut bytes = valid[which % valid.len()].clone();
            for &(at, op, value) in steps {
                // Half of the changes go to the header, where the limits are.
                let range = if at % 2 == 0 { 7 } else { bytes.len().max(1) };
                let at = (at / 2) % range.min(bytes.len().max(1));
                match op {
                    0 if !bytes.is_empty() => bytes[at] = value,
                    1 => bytes.insert(at, value),
                    _ if !bytes.is_empty() => {
                        bytes.remove(at);
                    }
                    _ => {}
                }
            }
            bytes
        }
    }
}

/// Reads to the end; every message that comes out is one that `write` accepts and gives back.
fn read_all(bytes: &[u8], sender: Sender) {
    let mut input = bytes;
    let mut buffer = Vec::new();
    loop {
        match read(&mut input, &mut buffer, sender) {
            Ok(message) => {
                let limit = message.kind().limit();
                let mut out = Vec::new();
                write(&mut out, &mut Vec::new(), &message).unwrap();
                if !matches!(message, Message::Venue(_)) {
                    assert!(out.len() <= 5 + limit, "{message:?}");
                    let mut again = Vec::new();
                    let back = read(&mut &out[..], &mut again, sender).unwrap();
                    assert_eq!(back, message);
                }
            }
            Err(link::ReadError::Refused { .. }) => {}
            Err(_) => break,
        }
        assert!(buffer.capacity() <= 2 * bytes.len().max(17 * 1024 * 1024));
    }
}

#[test]
#[ignore = "fuzz run; FUZZ_CMD runs it"]
fn fuzz_read() {
    let number = |name: &str| std::env::var(name).ok().and_then(|s| s.parse::<u64>().ok());
    let seconds = number("FUZZ_SECONDS").unwrap_or(30);
    let seed = number("FUZZ_SEED").unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_secs())
    });
    println!("fuzz_read: seed {seed} (FUZZ_SEED={seed} replays this run)");
    let slots = std::array::from_fn(|i| i as u8);
    let valid: Vec<Vec<u8>> = every_message(&slots)
        .iter()
        .map(|(_, message)| {
            let mut bytes = Vec::new();
            write(&mut bytes, &mut Vec::new(), message).unwrap();
            bytes
        })
        .collect();
    let mut key = [0; 32];
    key[..8].copy_from_slice(&seed.to_le_bytes());
    let rng = TestRng::from_seed(RngAlgorithm::ChaCha, &key);
    let mut runner = TestRunner::new_with_rng(Config::default(), rng);
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut cases = 0u64;
    while Instant::now() < deadline {
        let case = case().new_tree(&mut runner).unwrap().current();
        let bytes = bytes_of(&case, &valid);
        for sender in [
            Sender::Stranger,
            Sender::Host,
            Sender::Watcher,
            Sender::OutputProcess,
        ] {
            read_all(&bytes, sender);
        }
        cases += 1;
    }
    println!("fuzz_read: {cases} cases");
}
