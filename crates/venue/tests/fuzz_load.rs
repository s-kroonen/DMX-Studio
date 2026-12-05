//! Broken input never makes the loader panic (FR-014, SC-003). Ignored by default;
//! `FUZZ_CMD` runs it for `FUZZ_SECONDS` seconds (default 30).
#![cfg(test)]

mod common;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use venue::{import_v1, load, save};

const FILES: [&str; 6] = [
    "venue.json",
    "room.json",
    "fixtures.json",
    "groups.json",
    "zones.json",
    "profiles/generic-rgbw-moving-head-14ch.json",
];

/// One case: which file, and what happens to it.
#[derive(Debug, Clone)]
enum Damage {
    /// Replace the file with random bytes.
    Bytes(usize, Vec<u8>),
    /// Flip, insert or remove bytes of the valid file, then cut it.
    Mutate(usize, Vec<(usize, u8, u8)>, Option<usize>),
}

fn damage() -> impl Strategy<Value = Damage> {
    prop_oneof![
        (0..FILES.len(), prop::collection::vec(any::<u8>(), 0..512))
            .prop_map(|(f, b)| Damage::Bytes(f, b)),
        (
            0..FILES.len(),
            prop::collection::vec((any::<usize>(), 0u8..3, any::<u8>()), 1..16),
            prop::option::of(any::<usize>()),
        )
            .prop_map(|(f, m, cut)| Damage::Mutate(f, m, cut)),
    ]
}

fn apply(folder: &Path, damage: &Damage) {
    let (file, bytes) = match damage {
        Damage::Bytes(f, bytes) => (FILES[*f], bytes.clone()),
        Damage::Mutate(f, steps, cut) => {
            let mut bytes = fs::read(folder.join(FILES[*f])).unwrap_or_default();
            for (at, op, value) in steps {
                let at = if bytes.is_empty() {
                    0
                } else {
                    at % bytes.len()
                };
                match op {
                    0 if !bytes.is_empty() => bytes[at] = *value,
                    1 => bytes.insert(at, *value),
                    _ if !bytes.is_empty() => {
                        bytes.remove(at);
                    }
                    _ => {}
                }
            }
            if let Some(cut) = cut {
                let len = bytes.len();
                bytes.truncate(cut % (len + 1));
            }
            (FILES[*f], bytes)
        }
    };
    fs::write(folder.join(file), bytes).unwrap();
}

#[test]
#[ignore = "fuzz run; FUZZ_CMD runs it"]
fn fuzz_load() {
    let seconds = std::env::var("FUZZ_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let venue = common::full_venue();
    let dir = common::scratch("fuzz");
    let clean = dir.join("clean");
    save(&venue, &clean).unwrap();
    let mut runner = TestRunner::default();
    let strategy = damage();
    let mut cases = 0u64;
    while Instant::now() < deadline {
        let case = strategy.new_tree(&mut runner).unwrap().current();
        let folder = dir.join("case");
        let _ = fs::remove_dir_all(&folder);
        save(&venue, &folder).unwrap();
        apply(&folder, &case);
        let _ = load(&folder);
        let v1 = dir.join("v1.json");
        if let Damage::Bytes(_, bytes) = &case {
            fs::write(&v1, bytes).unwrap();
            let _ = import_v1(&v1);
        }
        cases += 1;
    }
    println!("fuzz_load: {cases} cases in {seconds} s, no panic");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_few_damaged_folders_load_without_panic() {
    let venue = common::full_venue();
    let dir = common::scratch("fuzz-short");
    let mut runner = TestRunner::default();
    for _ in 0..50 {
        let case = damage().new_tree(&mut runner).unwrap().current();
        let folder = dir.join("case");
        let _ = fs::remove_dir_all(&folder);
        save(&venue, &folder).unwrap();
        apply(&folder, &case);
        let _ = load(&folder);
    }
    let _ = fs::remove_dir_all(dir);
}
