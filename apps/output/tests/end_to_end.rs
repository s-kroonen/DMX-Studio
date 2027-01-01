//! Live values, blackout and zones from the engine to the frames of the simulator, with the host
//! and the output process as two processes (FR-009, FR-020, FR-023, FR-028).

#![cfg(test)]

mod common;

use common::*;
use link::{Message, Reason, Role};
use safety::{Request, SafetyCheck};
use venue::Venue;

#[test]
fn host_process() {
    run_host();
}

#[test]
fn a_dimmer_of_the_host_reaches_the_simulator_as_a_checked_frame() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["set wash red 77", "set wash dimmer 200"]);
    let lit = output.wait_for(0, "lit", |r| r.value(WASH_DIMMER) == Some(200));
    let records = output.records();
    assert_eq!(records[lit].value(WASH_RED), Some(77));
    // Only the channels that changed go to a driver.
    let Record::Frame { changed, .. } = &records[lit] else {
        panic!("a frame")
    };
    assert!(changed.iter().all(|c| [10, 11].contains(c)), "{changed:?}");
    for record in output.more(10).split_off(lit + 3) {
        let Record::Frame { changed, .. } = record else {
            panic!("a frame")
        };
        assert!(changed.is_empty(), "nothing changes: {changed:?}");
    }
}

/// FR-014: the stop point is the one the safety check gives for the same venue and move.
#[test]
fn safety_steps_off_move_into_keep_out_stops_at_edge() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "keep-out");
    host.run(&["aim -60 255"]);
    let lit = output.wait_for(0, "lit at -60 degrees", |r| {
        r.value(SPOT_DIMMER) == Some(255)
    });
    host.run(&["aim 0 255"]);
    let expected = edge();
    assert!(expected > dmx(-60.0, 270.0) && expected < dmx(-5.0, 270.0));
    output.wait_for(lit, "the edge", |r| {
        r.slots().is_some_and(|slots| axis(slots, TILT) == expected)
    });
    for record in &output.more(20)[lit..] {
        let tilt = axis(record.slots().unwrap(), TILT);
        assert!(tilt <= expected, "past the edge: {tilt}");
    }
}

/// Where the safety check stops the move of the test above.
fn edge() -> u16 {
    stop_of(&[dmx(-60.0, 270.0), dmx(0.0, 270.0)])
}

/// The last tilt before the zone: a move in steps can end a little nearer to it than one in one
/// go, because the check looks for the stop point from where the head is.
fn last_tilt_before_zone() -> u16 {
    let edge = edge();
    let near: Vec<u16> = (edge..edge + 200).collect();
    stop_of(&[&[dmx(-60.0, 270.0)], &near[..]].concat())
}

/// The tilt the check sends at the end of these targets, each held for half a second.
fn stop_of(targets: &[u16]) -> u16 {
    let mut check = SafetyCheck::new(&Venue::build(venue_parts("keep-out")));
    let mut now = 0;
    let mut tilt = 0;
    for target in targets {
        let mut request = Request::new();
        let [pan, pan_fine] = dmx(0.0, 540.0).to_be_bytes();
        let [high, low] = target.to_be_bytes();
        for (channel, value) in (1..).zip([pan, pan_fine, high, low, 255]) {
            request.set(channel, value);
        }
        for _ in 0..22 {
            now += 23;
            tilt = axis(check.check(&request, now).0.slots(), TILT);
        }
    }
    tilt
}

/// FR-014: a move in one go across a dark zone is dark until the head arrived.
#[test]
fn safety_steps_off_move_across_dark_zone_is_dark() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "dark");
    host.run(&["aim -60 255"]);
    let lit = |r: &Record| r.value(SPOT_DIMMER) == Some(255);
    let start = output.wait_for(0, "lit before the zone", lit);
    host.run(&["aim 60 255"]);
    let dark = output.wait_for(start, "dark", |r| r.value(SPOT_DIMMER) == Some(0));
    let arrived = output.wait_for(dark, "lit behind the zone", lit);
    let records = output.records();
    let tilt = |r: &Record| axis(r.slots().unwrap(), TILT);
    let (from, to) = (dmx(-60.0, 270.0), dmx(60.0, 270.0));
    for record in &records[start..arrived] {
        assert!([from, to].contains(&tilt(record)), "in one go");
        assert_eq!(lit(record), record.at() < records[dark].at());
    }
    assert_eq!(tilt(&records[arrived]), to);
    // 120 degrees at 500 degrees/s.
    let time = records[arrived].at() - records[dark].at();
    assert!(time >= 240, "{time} ms");
}

/// FR-028: universe 2 is refused, and the request of universe 1 stays.
#[test]
fn a_request_for_universe_2_is_refused_and_universe_1_goes_on() {
    let output = OutputProcess::start();
    let mut host = output.client(Role::Host);
    let parts = Box::new(venue_parts("plain"));
    host.send(&Message::Venue(parts)).unwrap();
    let mut first = [0; 512];
    first[WASH_DIMMER - 1] = 90;
    let mut second = [0; 512];
    second[WASH_DIMMER - 1] = 180;
    let mut lit = None;
    for _ in 0..40 {
        for (universe, slots) in [(1, &first), (2, &second)] {
            host.send(&Message::Request { universe, slots }).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        lit = lit.or_else(|| output.records().iter().position(Record::is_lit));
    }
    let mut receiver = host.receiver().unwrap();
    let deadline = Deadline::new();
    let reason = loop {
        deadline.check("the refusal");
        if let Message::Refused { reason, .. } = receiver.read().unwrap() {
            break reason;
        }
    };
    assert_eq!(reason, Reason::Universe);
    let records = output.records();
    assert!(lit.is_some());
    for record in &records {
        assert_ne!(record.value(WASH_DIMMER), Some(180));
    }
}

/// FR-009: whatever the host changes, no frame between blackout and release is lit.
#[test]
fn safety_no_lit_frame_during_engine_blackout_for_any_change() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    for stage in ["normal", "hard"] {
        host.run(&["set all dimmer 200"]);
        let from = output.records().len();
        let lit = output.wait_for(from, "lit", |r| r.value(WASH_DIMMER) == Some(200));
        host.run(&[&format!("blackout {stage}")]);
        let dark = output.wait_for(lit, "dark", Record::is_dark);
        host.run(&[
            "set wash dimmer 255",
            "set all dimmer 120",
            "aim 30 255",
            "clear spot",
            "set wash red 255",
            "protection off",
            "protection on",
            "venue normal-fault",
            "rate 30",
            "venue plain",
            "rate 44",
            "set all dimmer 200",
        ]);
        let records = output.more(40);
        for record in &records[dark..] {
            assert!(!record.is_lit(), "{record:?}");
        }
        let commands = records[dark..]
            .iter()
            .filter(|r| r.slots().is_none())
            .count();
        assert_eq!(commands, usize::from(stage == "hard"), "device blackout");
        host.run(&["release"]);
        output.wait_for(records.len(), "lit again", Record::is_lit);
    }
}

#[test]
fn safety_live_values_return_after_release() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["aim 40 210", "set wash dimmer 200", "set wash red 10"]);
    let before = output.wait_for(0, "lit", |r| r.value(SPOT_DIMMER) == Some(210));
    host.run(&["blackout normal"]);
    let dark = output.wait_for(before, "dark", Record::is_dark);
    let records = output.more(5);
    let tilt = |r: &Record| axis(r.slots().unwrap(), TILT);
    assert_eq!(
        tilt(&records[dark]),
        tilt(&records[before]),
        "keeps its aim"
    );
    host.run(&["set wash red 20", "release"]);
    let after = output.wait_for(dark, "lit", |r| {
        r.value(SPOT_DIMMER) == Some(210) && r.value(WASH_DIMMER) == Some(200)
    });
    let records = output.records();
    assert_eq!(records[after].value(WASH_RED), Some(20), "the change too");
    assert_eq!(tilt(&records[after]), tilt(&records[before]));
}

/// At a low rate the release still shows the values of this moment, not those of the last update.
#[test]
fn safety_release_at_a_low_rate_never_shows_older_values() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["set wash dimmer 200"]);
    let lit = output.wait_for(0, "lit", Record::is_lit);
    host.run(&["rate 1", "blackout normal"]);
    let dark = output.wait_for(lit, "dark", Record::is_dark);
    for value in 100..110 {
        let from = output.records().len();
        host.run(&[&format!("set wash dimmer {value}"), "release"]);
        let first = output.wait_for(from, "lit again", Record::is_lit);
        assert!(first > dark);
        assert_eq!(output.records()[first].value(WASH_DIMMER), Some(value));
        host.run(&["blackout normal"]);
        output.wait_for(first, "dark again", Record::is_dark);
    }
}

/// A change of the venue reaches the safety check of the output process.
#[test]
fn safety_venue_change_reaches_the_output_process() {
    let output = OutputProcess::start();
    let mut host = Host::start(&output, "plain");
    host.run(&["aim 0 255"]);
    let lit = output.wait_for(0, "lit", |r| r.value(SPOT_DIMMER) == Some(255));
    host.run(&["venue dark"]);
    let dark = output.wait_for(lit, "dark in the dark zone", |r| {
        r.value(SPOT_DIMMER) == Some(0)
    });
    let records = output.more(100);
    let lit = records[dark..]
        .iter()
        .find(|r| r.value(SPOT_DIMMER) > Some(0));
    assert_eq!(lit, None);
    host.run(&["protection off"]);
    output.wait_for(records.len(), "lit without protection", |r| {
        r.value(SPOT_DIMMER) == Some(255)
    });
}

/// FR-013: with steps on the head crosses the dark zone in small steps, dark only near the zone,
/// and it never enters a keep-out zone.
#[test]
fn safety_steps_on_move_near_zones_is_small_steps() {
    // The slower axis: 500 degrees/s for one period at 44 Hz.
    let longest = (500.0 * 0.022_727 / 270.0 * 65_535.0) as u16;
    for (zone, arrives) in [("dark-steps", true), ("keep-out-steps", false)] {
        let output = OutputProcess::start();
        let mut host = Host::start(&output, zone);
        let (from, to) = (dmx(-60.0, 270.0), dmx(60.0, 270.0));
        let tilt = |r: &Record| axis(r.slots().unwrap(), TILT);
        host.run(&["aim -60 255"]);
        let start = output.wait_for(0, "lit before the zone", |r| {
            r.value(SPOT_DIMMER) == Some(255) && tilt(r) == from
        });
        host.run(&["aim 60 255"]);
        let end = if arrives {
            output.wait_for(start, "lit behind the zone", |r| {
                r.value(SPOT_DIMMER) == Some(255) && tilt(r) == to
            })
        } else {
            output.more(60).len() - 1
        };
        let records = &output.records()[start..=end];
        if arrives {
            let lit = |r: &&Record| r.value(SPOT_DIMMER) == Some(255);
            // Before the zone the check holds the head until the light is dark and then lets the
            // steps it held through at once; a lit head only takes steps. Two of them when a
            // tick missed a request.
            for pair in records.windows(2).filter(|pair| lit(&&pair[1])) {
                let step = tilt(&pair[0]).abs_diff(tilt(&pair[1]));
                assert!(step <= 2 * longest, "{step}");
            }
            let moving = |r: &&Record| ![from, to].contains(&tilt(r));
            assert!(records.iter().filter(moving).any(|r| lit(&r)), "lit steps");
            assert!(!records.iter().all(|r| lit(&r)), "dark in the zone");
        } else {
            let last = last_tilt_before_zone();
            let furthest = records.iter().map(tilt).max().unwrap();
            assert!(furthest <= last, "{furthest} is past the edge at {last}");
            assert!(furthest >= edge(), "it gets as far as in one go");
        }
    }
}
