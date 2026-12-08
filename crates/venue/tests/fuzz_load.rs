//! Broken input never makes the loader panic (FR-014, SC-003). Ignored by default;
//! `FUZZ_CMD` runs it for `FUZZ_SECONDS` seconds (default 30); `FUZZ_SEED` replays a run.
#![cfg(test)]

mod common;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use venue::{StoredRule, import_v1, load, save};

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

/// One to three damaged files per case, so faults that need two files at once can occur.
fn damages() -> impl Strategy<Value = Vec<Damage>> {
    prop::collection::vec(damage(), 1..4)
}

/// Flips, inserts or removes bytes, then cuts the result.
fn mutate(mut bytes: Vec<u8>, steps: &[(usize, u8, u8)], cut: Option<usize>) -> Vec<u8> {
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
    bytes
}

fn apply(folder: &Path, damage: &Damage) {
    let (file, bytes) = match damage {
        Damage::Bytes(f, bytes) => (FILES[*f], bytes.clone()),
        Damage::Mutate(f, steps, cut) => {
            let bytes = fs::read(folder.join(FILES[*f])).unwrap_or_default();
            (FILES[*f], mutate(bytes, steps, *cut))
        }
    };
    fs::write(folder.join(file), bytes).unwrap();
}

/// The v1 file for one case: random bytes, or the real v1 file with the same byte changes.
fn v1_bytes(damage: &Damage, real: &[u8]) -> Vec<u8> {
    match damage {
        Damage::Bytes(_, bytes) => bytes.clone(),
        Damage::Mutate(_, steps, cut) => mutate(real.to_vec(), steps, *cut),
    }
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
    let real_v1 = fs::read(common::v1_file()).unwrap();
    // The seed is printed first, so a failing run shows it; `FUZZ_SEED` replays that run.
    let seed: u64 = std::env::var("FUZZ_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_secs())
        });
    println!("fuzz_load: seed {seed} (FUZZ_SEED={seed} replays this run)");
    let mut bytes = [0u8; 32];
    bytes[..8].copy_from_slice(&seed.to_le_bytes());
    let mut runner = TestRunner::new_with_rng(
        proptest::test_runner::Config::default(),
        proptest::test_runner::TestRng::from_seed(
            proptest::test_runner::RngAlgorithm::ChaCha,
            &bytes,
        ),
    );
    let strategy = damages();
    let numbers = numbers();
    let mut cases = 0u64;
    while Instant::now() < deadline {
        let case = strategy.new_tree(&mut runner).unwrap().current();
        let folder = dir.join("case");
        let _ = fs::remove_dir_all(&folder);
        save(&venue, &folder).unwrap();
        for damage in &case {
            apply(&folder, damage);
        }
        load_save_load(&folder);
        let v1 = dir.join("v1.json");
        fs::write(&v1, v1_bytes(&case[0], &real_v1)).unwrap();
        let _ = import_v1(&v1);
        let n = numbers.new_tree(&mut runner).unwrap().current();
        let mut parts = common::full_parts();
        apply_numbers(&mut parts, &n);
        let _ = venue::Venue::build(parts);
        cases += 1;
    }
    println!("fuzz_load: {cases} cases in {seconds} s, no panic");
    let _ = fs::remove_dir_all(dir);
}

/// Loads a damaged folder, saves what loaded and loads again: the second load reads the same
/// parts (FR-012), with a missing or unknown zone rule saved as its safe fallback `both`; a save
/// after a file changed outside the studio keeps the earlier copy as a backup (owner decision of
/// 2026-12-07).
fn load_save_load(folder: &Path) {
    let Ok(first) = load(folder) else { return };
    let edited = first
        .problems()
        .iter()
        .any(|p| p.reason.contains("changed outside the studio"));
    let backups_before = backups(folder);
    if save(&first, folder).is_err() {
        return;
    }
    if edited {
        assert_eq!(
            backups(folder),
            backups_before + 1,
            "a save after a hand edit keeps the earlier copy"
        );
    }
    let second =
        load(folder).unwrap_or_else(|e| panic!("a save of a loaded venue does not load: {e}"));
    let mut expected = first.parts().clone();
    for zone in expected.zones.iter_mut().flatten() {
        zone.rule = StoredRule::Known(zone.rule());
    }
    assert_eq!(
        second.parts(),
        &expected,
        "a save and a load change the venue"
    );
}

/// The number of backups next to `folder`.
fn backups(folder: &Path) -> usize {
    let prefix = format!("{}.backup-", folder.file_name().unwrap().to_string_lossy());
    fs::read_dir(folder.parent().unwrap())
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .is_ok_and(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        })
        .count()
}

/// Arbitrary numbers in the fields that the checks compute with, set across several files at
/// once (profile counts and channel numbers with fixture addresses): the case that byte damage to
/// one file at a time rarely reaches.
#[derive(Debug, Clone)]
struct Numbers {
    counts: Vec<u16>,
    channel_numbers: Vec<u16>,
    defaults: Vec<u16>,
    addresses: Vec<(u16, u16)>,
    floats: Vec<f64>,
}

fn numbers() -> impl Strategy<Value = Numbers> {
    let edge_u16 = prop_oneof![
        Just(0u16),
        Just(1),
        Just(512),
        Just(513),
        Just(u16::MAX),
        any::<u16>()
    ];
    let edge_f64 = prop_oneof![
        Just(f64::NAN),
        Just(f64::INFINITY),
        Just(f64::NEG_INFINITY),
        Just(0.0),
        Just(f64::MAX),
        any::<f64>()
    ];
    (
        prop::collection::vec(edge_u16.clone(), 8),
        prop::collection::vec(edge_u16.clone(), 16),
        prop::collection::vec(edge_u16.clone(), 16),
        prop::collection::vec((edge_u16.clone(), edge_u16), 3),
        prop::collection::vec(edge_f64, 12),
    )
        .prop_map(
            |(counts, channel_numbers, defaults, addresses, floats)| Numbers {
                counts,
                channel_numbers,
                defaults,
                addresses,
                floats,
            },
        )
}

fn apply_numbers(parts: &mut venue::VenueParts, n: &Numbers) {
    for (profile, count) in parts.profiles.iter_mut().zip(&n.counts) {
        profile.channel_count = *count;
        for (i, channel) in profile.channels.iter_mut().enumerate() {
            channel.number = n.channel_numbers[i % n.channel_numbers.len()];
            channel.default = n.defaults[i % n.defaults.len()];
        }
    }
    let mut floats = n.floats.iter().copied().cycle();
    let mut next = || floats.next().unwrap_or_default();
    for (fixture, (universe, channel)) in parts.fixtures.iter_mut().zip(&n.addresses) {
        fixture.address.universe = *universe;
        fixture.address.channel = *channel;
        fixture.position.x = next();
        fixture.position.z = next();
        fixture.orientation.pitch_deg = next();
        fixture.pan_offset_deg = next();
    }
    if let Some(room) = parts.room.as_mut() {
        room.size.height = next();
        room.floor[0].x = next();
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// FR-014: building, saving and loading never panic, whatever the numbers in the files.
    #[test]
    fn arbitrary_numbers_across_files_never_panic(n in numbers()) {
        let mut parts = common::full_parts();
        apply_numbers(&mut parts, &n);
        let venue = venue::Venue::build(parts);
        let folder = common::scratch("numbers").join("venue");
        if save(&venue, &folder).is_ok() {
            let _ = load(&folder);
        }
        let _ = fs::remove_dir_all(folder.parent().unwrap_or(&folder));
    }
}

#[test]
fn a_few_damaged_folders_load_without_panic() {
    let venue = common::full_venue();
    let dir = common::scratch("fuzz-short");
    let mut runner = TestRunner::default();
    let real_v1 = fs::read(common::v1_file()).unwrap();
    for _ in 0..50 {
        let case = damages().new_tree(&mut runner).unwrap().current();
        let folder = dir.join("case");
        let _ = fs::remove_dir_all(&folder);
        save(&venue, &folder).unwrap();
        for damage in &case {
            apply(&folder, damage);
        }
        load_save_load(&folder);
        let v1 = dir.join("v1.json");
        fs::write(&v1, v1_bytes(&case[0], &real_v1)).unwrap();
        let _ = import_v1(&v1);
    }
    let _ = fs::remove_dir_all(dir);
}
