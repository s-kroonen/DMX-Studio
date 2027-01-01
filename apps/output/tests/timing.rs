//! Measurements in release mode on the machine that runs them (SC-001, SC-004, SC-005, SC-008,
//! ASR-1, ASR-7). Ignored by default; `quickstart.md` has the command.

#![cfg(test)]

mod common;

use std::time::{Duration, Instant};

use common::*;
use engine::{Engine, Function, Target};
use link::{Client, Listener, Message, Role, Secret};
use venue::Venue;

#[test]
fn host_process() {
    run_host();
}

/// The median and the longest of some times.
fn median_and_longest(mut times: Vec<Duration>) -> (Duration, Duration) {
    times.sort();
    (times[times.len() / 2], times[times.len() - 1])
}

/// SC-001, SC-004: 30 s at 44 Hz with 512 changing channels and two processes.
#[test]
#[ignore = "measurement of 30 s in release mode"]
fn timing_of_the_loop_with_512_changing_channels() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "full");
    host.run(&["chase 30"]);
    let overruns = host.ask("overruns");
    let lateness = host.ask("lateness");
    let mut words = lateness.split(' ').map(|w| w.parse::<u64>().unwrap());
    let mut word = || words.next().unwrap();
    let (updates, p99, longest) = (word(), word(), word());
    let records = output.records();
    let changing = records
        .iter()
        .filter(|r| matches!(r, Record::Frame { changed, .. } if changed.len() == 512))
        .count();
    println!("updates {updates}, frames with 512 changed channels {changing}");
    println!(
        "overruns {overruns}, period in use {} us",
        host.ask("period")
    );
    println!("lateness: 99th percentile {p99} us, longest {longest} us");
    assert!(updates > 1_250, "{updates} updates in 30 s");
    assert!(
        changing > 1_250,
        "{changing} frames with 512 changed channels"
    );
    assert_eq!(overruns, "0");
}

/// SC-005: the engine's part of an update with 50 fixtures, and a change of all of them.
#[test]
#[ignore = "measurement in release mode"]
fn timing_of_the_engine_with_50_fixtures() {
    let mut parts = venue_parts("full");
    parts.fixtures.truncate(50);
    parts.groups[0].fixtures.truncate(50);
    let mut engine = Engine::new(Venue::build(parts));
    let all = Target::Group(id("all"));
    let (mut updates, mut sets) = (Vec::new(), Vec::new());
    for update in 0..10_000u64 {
        let start = Instant::now();
        engine
            .set(&all, Function::Dimmer, u16::from(update.to_le_bytes()[0]))
            .unwrap();
        sets.push(start.elapsed());
        let start = Instant::now();
        std::hint::black_box(engine.update(update * 23));
        updates.push(start.elapsed());
    }
    let (update, set) = (median_and_longest(updates), median_and_longest(sets));
    println!("update: median {:?}, longest {:?}", update.0, update.1);
    println!("set on a group: median {:?}, longest {:?}", set.0, set.1);
}

/// SC-008: from the send in the host until the other end has checked the message.
#[test]
#[ignore = "measurement in release mode"]
fn timing_of_the_link_with_1_and_16_universes() {
    let folder = new_folder().join("secret");
    let secret = Secret::create(&folder).unwrap();
    let listener = Listener::bind(0).unwrap();
    let port = listener.local_addr().unwrap().port();
    let accept = std::thread::spawn(move || listener.accept(&secret).unwrap());
    let mut client = Client::connect(port, &folder, Role::Host).unwrap();
    let connection = accept.join().unwrap();
    for universes in [1u16, 16] {
        let (arrivals, arrived) = std::sync::mpsc::channel();
        let count = usize::from(universes) * 200;
        let times = std::thread::scope(|scope| {
            scope.spawn(|| {
                let arrivals = arrivals;
                let mut buffer = Vec::new();
                for _ in 0..count {
                    connection.read(&mut buffer).unwrap();
                    arrivals.send(Instant::now()).unwrap();
                }
            });
            let mut times = Vec::new();
            for _ in 0..200 {
                let mut sent = Vec::new();
                for universe in 1..=universes {
                    sent.push(Instant::now());
                    let slots = &[7; 512];
                    let request = Message::Request { universe, slots };
                    client.send(&request).unwrap();
                }
                for start in sent {
                    times.push(arrived.recv().unwrap() - start);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            times
        });
        let (median, longest) = median_and_longest(times);
        println!("{universes} universes: median {median:?}, longest {longest:?} per request");
    }
}
