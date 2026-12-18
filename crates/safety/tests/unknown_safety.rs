//! An unknown position keeps a head dark until it has surely arrived (FR-012).

#![cfg(test)]

mod common;

use common::*;
use safety::{Millis, Reason, Request, SafetyCheck};
use venue::{Fixture, Profile, Rule, Venue};

/// One hanging head at channel 1 and a dark zone off to the side.
fn venue_of(profile: &Profile, fixture: &Fixture) -> Venue {
    venue(
        vec![profile.clone()],
        vec![fixture.clone()],
        vec![aside("aside", Rule::Dark)],
    )
}

/// A lit request at pan 0 and tilt 0, the reset channel at `reset`.
fn lit(reset: u8) -> Request {
    let mut request = Request::new();
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(0.0, 270.0), 255);
    request.set(RESET, reset);
    request
}

/// Runs frames from `from` while the dimmer is dark for an unknown position; the time of the
/// first lit frame. Every dark frame reports `PositionUnknown` on the dimmer.
fn first_lit(check: &mut SafetyCheck, request: &Request, from: Millis) -> Millis {
    let mut now = from;
    loop {
        let (frame, report) = check.check(request, now);
        if frame.get(DIMMER) == Some(255) {
            return now;
        }
        assert_eq!(
            report.entry(DIMMER).map(|e| e.reason),
            Some(Reason::PositionUnknown),
            "at {now} ms"
        );
        assert!(now < from + 20_000, "still dark after 20 s");
        now += FRAME_MS;
    }
}

/// Travel over the full range of the test heads at 180 and 90 degrees per second: 540 / 180
/// and 270 / 90 are both 3 s, plus one update of 23 ms.
const FULL_TRAVEL_MS: Millis = 3_023;

/// FR-012: at start-up a head is dark until it has surely travelled over its whole range.
#[test]
fn safety_start_up_is_dark_until_travel_time() {
    let profile = fast_head("head", 180.0, 90.0, 0);
    let fixture = hanging("head", &profile, 1);
    let mut check = SafetyCheck::new(&venue_of(&profile, &fixture));
    let lit_at = first_lit(&mut check, &lit(0), 0);
    assert!(lit_at >= FULL_TRAVEL_MS, "lit at {lit_at} ms");
    assert!(lit_at < FULL_TRAVEL_MS + FRAME_MS, "lit at {lit_at} ms");
}

/// FR-012: a reset value makes the position unknown again: dark for the full travel time from
/// the next frame.
#[test]
fn safety_reset_value_makes_position_unknown() {
    let profile = fast_head("head", 180.0, 90.0, 0);
    let fixture = hanging("head", &profile, 1);
    let mut check = SafetyCheck::new(&venue_of(&profile, &fixture));
    let settled = first_lit(&mut check, &lit(0), 0);
    let reset_at = settled + 10 * FRAME_MS;
    let (frame, report) = check.check(&lit(220), reset_at);
    assert_eq!(frame.get(DIMMER), Some(0));
    assert_eq!(
        report.entry(DIMMER).map(|e| e.reason),
        Some(Reason::PositionUnknown)
    );
    let lit_at = first_lit(&mut check, &lit(0), reset_at + FRAME_MS);
    assert!(
        lit_at >= reset_at + FRAME_MS + FULL_TRAVEL_MS,
        "lit {} ms after the reset",
        lit_at - reset_at
    );
}

/// FR-012: a profile without head speeds waits the fixture's default wait for a move over the
/// whole range.
#[test]
fn safety_without_motion_uses_fixture_default_wait() {
    let profile = moving_head("head");
    let mut fixture = hanging("head", &profile, 1);
    fixture.default_wait_ms = 1_000;
    let mut check = SafetyCheck::new(&venue_of(&profile, &fixture));
    let lit_at = first_lit(&mut check, &lit(0), 0);
    assert!(lit_at >= 1_023, "lit at {lit_at} ms");
    assert!(lit_at < 1_023 + FRAME_MS, "lit at {lit_at} ms");
}

/// FR-012: a venue update makes every position unknown; pan and tilt stay at the values last
/// sent while the light is dark.
#[test]
fn safety_venue_update_makes_every_position_unknown() {
    let profile = fast_head("head", 180.0, 90.0, 0);
    let fixture = hanging("head", &profile, 1);
    let venue = venue_of(&profile, &fixture);
    let mut check = SafetyCheck::new(&venue);
    let settled = first_lit(&mut check, &lit(0), 0);
    let (frame, _) = check.check(&lit(0), settled + FRAME_MS);
    let before = (axis(frame.slots(), PAN), axis(frame.slots(), TILT));
    check.update_venue(&venue);
    let at = settled + 2 * FRAME_MS;
    let (frame, report) = check.check(&lit(0), at);
    assert_eq!(frame.get(DIMMER), Some(0));
    assert_eq!(
        report.entry(DIMMER).map(|e| e.reason),
        Some(Reason::PositionUnknown)
    );
    assert_eq!(
        (axis(frame.slots(), PAN), axis(frame.slots(), TILT)),
        before
    );
    let lit_at = first_lit(&mut check, &lit(0), at + FRAME_MS);
    assert!(lit_at >= at + FULL_TRAVEL_MS, "lit at {lit_at} ms");
}
