//! The rate follows what the output keeps up with (FR-012, research R-5).

#![cfg(test)]

mod common;

use std::thread;
use std::time::{Duration, Instant};

use common::*;
use output_process::rate::{MAX_PERIOD_US, MIN_PERIOD_US, RateRule};

#[test]
fn host_process() {
    run_host();
}

const SETTING: u32 = MIN_PERIOD_US;

#[test]
fn a_long_tick_raises_the_period_at_once() {
    let mut rule = RateRule::new(SETTING);
    assert_eq!(rule.record(0, 1_000), SETTING);
    assert_eq!(rule.record(23_000, 140_000), 154_000);
    assert_eq!(rule.record(400_000, 200_000), 220_000);
    // A tick within the margin of the setting changes nothing.
    let mut rule = RateRule::new(SETTING);
    assert_eq!(rule.record(0, 20_000), SETTING);
}

#[test]
fn the_period_falls_by_at_most_ten_percent_per_second() {
    let mut rule = RateRule::new(SETTING);
    let mut now = 0;
    rule.record(now, 140_000);
    // The long tick counts for 8 ticks.
    for _ in 0..7 {
        now += 100_000;
        assert_eq!(rule.record(now, 1_000), 154_000);
    }
    let mut period = rule.period();
    let start = now;
    while period > SETTING {
        let before = period;
        for _ in 0..10 {
            now += 100_000;
            period = rule.record(now, 1_000);
        }
        assert!(
            f64::from(period) >= f64::from(before) * 0.899,
            "{before} {period}"
        );
        assert!(period < before);
        assert!(now < start + 60_000_000, "reaches the setting");
    }
    assert_eq!(period, SETTING);
    // A long pause between two ticks counts as one second.
    let mut rule = RateRule::new(SETTING);
    rule.record(0, 140_000);
    for tick in 1..=7 {
        rule.record(tick, 0);
    }
    assert_eq!(rule.record(60_000_000, 0), 154_000 - 15_400);
}

#[test]
fn the_period_never_passes_one_second_or_the_setting() {
    let mut rule = RateRule::new(SETTING);
    assert_eq!(rule.record(0, u32::MAX), MAX_PERIOD_US);
    assert_eq!(rule.record(0, 950_000), MAX_PERIOD_US);
    let mut slow = RateRule::new(100_000);
    assert_eq!(slow.record(0, 0), 100_000);
    assert_eq!(RateRule::new(u32::MAX).period(), MAX_PERIOD_US);
    // A time that steps back changes nothing.
    assert_eq!(rule.record(1_000_000, 0), MAX_PERIOD_US);
    assert_eq!(rule.record(0, 0), MAX_PERIOD_US);
}

/// Two processes: a slow interface lowers the rate of both, and normal speed restores it.
#[test]
fn a_slow_simulator_lowers_the_rate_and_it_climbs_back() {
    // 60 frames of 30 ms: a period of at least 33 ms.
    let output = OutputProcess::start_with(&["--slow-frames", "60:30"]);
    let mut host = Host::start(&output, "plain");
    host.run(&["set wash dimmer 200"]);
    let period = |host: &mut Host| host.ask("period").parse::<u32>().unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    // The first status follows the answer to the venue.
    while period(&mut host) == 0 {
        assert!(Instant::now() < deadline, "no status");
    }
    let slow = period(&mut host);
    assert!((33_000..60_000).contains(&slow), "{slow}");
    let records = output.records();
    let gaps = records.windows(2).map(|pair| pair[1].at() - pair[0].at());
    assert!(gaps.skip(3).all(|gap| gap >= 29), "slow frames");
    while period(&mut host) > SETTING {
        assert!(Instant::now() < deadline, "still at {}", period(&mut host));
        thread::sleep(Duration::from_millis(50));
    }
    let from = output.records().len();
    let records = output.more(44);
    let time = records[from + 43].at() - records[from].at();
    assert!((900..1_300).contains(&time), "44 updates in {time} ms");
}

/// A slow engine is no silent engine: at 1 Hz the output stays lit.
#[test]
fn safety_lowest_rate_of_the_engine_is_no_fault() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["rate 1", "set wash dimmer 200"]);
    let lit = output.wait_for(0, "lit", Record::is_lit);
    let records = output.more(90);
    assert!(records[lit..].iter().all(Record::is_lit));
}
