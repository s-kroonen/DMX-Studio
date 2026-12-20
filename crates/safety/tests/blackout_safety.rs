//! Blackout stages, the latch and its release (FR-020, FR-021, FR-023).

#![cfg(test)]

mod common;

use common::*;
use safety::{Millis, Origin, Reason, Request, SafetyCheck, Scope, Stage, Trigger};
use venue::{FixtureLimit, Limit, Rule, SafetySettings, Venue};

/// A head at channel 1 whose dimmer is dark at 255, and a PAR at channel 11 dark at 0.
fn two_fixtures(zones: Vec<venue::Zone>) -> Venue {
    let head = inverted_dimmer_head("head");
    let lamp = par("par");
    let fixtures = vec![
        hanging("head", &head, 1),
        placed("lamp", &lamp, 11, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0)),
    ];
    venue(vec![head, lamp], fixtures, zones)
}

/// Head lit (dimmer 0 is dark, so 100), program 50, reset 0; PAR at full in white.
fn show() -> Request {
    let mut request = Request::new();
    aim_request(&mut request, 1, 30_000, 20_000, 100);
    request.set(PROGRAM, 50);
    for channel in 11..=14 {
        request.set(channel, 255);
    }
    request
}

/// FR-020: normal blackout sets dimmer, shutter and program channels to their off values and
/// holds every other channel.
#[test]
fn safety_normal_blackout_sets_dark_and_program_off_values() {
    let mut check = SafetyCheck::new(&two_fixtures(Vec::new()));
    let before = *check.check(&show(), 0).0.slots();
    assert_eq!(before[usize::from(PROGRAM) - 1], 50);
    let frame = *check.blackout(Stage::Normal, Trigger::Operator, 10).slots();
    assert_eq!(frame[usize::from(DIMMER) - 1], 255, "head dimmer dark");
    assert_eq!(frame[usize::from(PROGRAM) - 1], 0, "program off");
    assert_eq!(frame[usize::from(RESET) - 1], 0, "reset off");
    assert_eq!(frame[10], 0, "PAR dimmer dark");
    for channel in [1u16, 2, 3, 4, 12, 13, 14] {
        let i = usize::from(channel) - 1;
        assert_eq!(frame[i], before[i], "channel {channel} held");
    }
    let (sent, report) = check.check(&show(), 20);
    assert_eq!(sent.slots(), &frame);
    assert_eq!(
        report.entry(DIMMER).map(|e| e.reason),
        Some(Reason::Blackout(Stage::Normal))
    );
}

/// FR-021: hard blackout sends 0 on every channel, also on a dimmer whose dark value is 255
/// (owner, 2026-12-10: the same as the supervisor).
#[test]
fn safety_hard_blackout_is_zero_on_every_channel() {
    let mut check = SafetyCheck::new(&two_fixtures(Vec::new()));
    check.check(&show(), 0);
    let frame = *check.blackout(Stage::Hard, Trigger::Operator, 10).slots();
    for (i, &value) in frame.iter().enumerate() {
        assert_eq!(value, 0, "channel {}", i + 1);
    }
    let (sent, report) = check.check(&show(), 20);
    assert_eq!(sent.slots(), &frame);
    assert_eq!(
        report.entry(11).map(|e| e.reason),
        Some(Reason::Blackout(Stage::Hard))
    );
}

/// FR-021: while blackout is active no request changes the frame, at any stage. Normal keeps the
/// head's inverted dimmer at its dark value 255; hard sends 0 there like everywhere else (owner,
/// 2026-12-10), and the device blackout command darkens that light.
#[test]
fn safety_no_lit_value_during_blackout() {
    for stage in [Stage::Normal, Stage::Hard] {
        let mut check = SafetyCheck::new(&two_fixtures(Vec::new()));
        check.check(&show(), 0);
        let frame = *check.blackout(stage, Trigger::Operator, 10).slots();
        for step in 1..200u8 {
            let mut request = Request::from_slots([step; 512]);
            request.set(DIMMER, step.wrapping_mul(7));
            let (sent, _) = check.check(&request, Millis::from(step) * FRAME_MS);
            assert_eq!(sent.slots(), &frame, "{stage:?}, step {step}");
            let dimmer = if stage == Stage::Hard { 0 } else { 255 };
            assert_eq!(sent.get(DIMMER), Some(dimmer));
            assert_eq!(sent.get(11), Some(0));
        }
    }
}

/// A request that lights the head at pan 0 and tilt 0; dark is 255.
fn lit() -> Request {
    let mut request = Request::new();
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(0.0, 270.0), 100);
    request
}

/// Runs frames until the head is lit; the time.
fn settle(check: &mut SafetyCheck, from: Millis) -> Millis {
    let mut now = from;
    while check.check(&lit(), now).0.get(DIMMER) != Some(100) {
        assert!(now < from + 20_000, "still dark after 20 s");
        now += FRAME_MS;
    }
    now
}

/// FR-023: after a hard blackout every position is unknown, because 0 on pan and tilt moved the
/// heads; after a normal blackout, which held pan and tilt, the position stays known.
#[test]
fn safety_hard_blackout_release_makes_positions_unknown() {
    let mut check = SafetyCheck::new(&two_fixtures(vec![aside("aside", Rule::Dark)]));
    let now = settle(&mut check, 0);

    check.blackout(Stage::Normal, Trigger::Operator, now + FRAME_MS);
    check.release();
    let (frame, _) = check.check(&lit(), now + 2 * FRAME_MS);
    assert_eq!(frame.get(DIMMER), Some(100), "lit after a normal blackout");

    check.blackout(Stage::Hard, Trigger::Operator, now + 3 * FRAME_MS);
    check.release();
    let (frame, report) = check.check(&lit(), now + 4 * FRAME_MS);
    assert_eq!(frame.get(DIMMER), Some(255), "dark after a hard blackout");
    assert_eq!(
        report.entry(DIMMER).map(|e| e.reason),
        Some(Reason::PositionUnknown)
    );
}

/// FR-023: requests that come back lift only a normal blackout that a stopped source caused;
/// any other blackout waits for the operator.
#[test]
fn safety_source_returned_lifts_only_normal_blackout_from_stopped_source() {
    let cases = [
        (vec![(Stage::Normal, Trigger::SourceStopped)], true),
        (vec![(Stage::Hard, Trigger::SourceStopped)], false),
        (vec![(Stage::Normal, Trigger::Operator)], false),
        (vec![(Stage::Normal, Trigger::OutputFault)], false),
        (
            vec![
                (Stage::Normal, Trigger::SourceStopped),
                (Stage::Normal, Trigger::Operator),
            ],
            false,
        ),
        (
            vec![
                (Stage::Normal, Trigger::SourceStopped),
                (Stage::Hard, Trigger::SourceStopped),
            ],
            false,
        ),
    ];
    for (blackouts, lifts) in cases {
        let mut check = SafetyCheck::new(&two_fixtures(Vec::new()));
        check.check(&show(), 0);
        for &(stage, trigger) in &blackouts {
            check.blackout(stage, trigger, 10);
        }
        let stage = check.blackout_stage();
        check.source_returned();
        if lifts {
            assert_eq!(check.blackout_stage(), None, "{blackouts:?}");
        } else {
            assert_eq!(check.blackout_stage(), stage, "{blackouts:?}");
            check.release();
            assert_eq!(check.blackout_stage(), None);
        }
    }
}

/// A PAR in white at full: dimmer, red, green and blue at 255 from `first`.
fn white_par(first: u16) -> Request {
    let mut request = Request::new();
    for channel in first..first + 4 {
        request.set(channel, 255);
    }
    request
}

/// The venue of one PAR at a channel.
fn par_at(channel: u16) -> Venue {
    let lamp = par("par");
    let fixture = placed("lamp", &lamp, channel, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    venue(vec![lamp], vec![fixture], Vec::new())
}

/// FR-020 with FR-023: a venue change during a normal blackout keeps the lights of the new venue
/// dark. The PAR moves from channel 1 to channel 2, so its dimmer lands on the slot where the old
/// patch held red at 255.
#[test]
fn safety_venue_change_during_normal_blackout_keeps_new_dimmer_dark() {
    let mut check = SafetyCheck::new(&par_at(1));
    check.check(&white_par(1), 0);
    check.blackout(Stage::Normal, Trigger::Operator, 10);
    check.update_venue(&par_at(2));
    let (frame, _) = check.check(&white_par(2), 20);
    assert_eq!(frame.get(2), Some(0), "dimmer of the re-patched PAR");
    assert_eq!(check.blackout_stage(), Some(Stage::Normal));
}

/// FR-004 with FR-023: after a venue change during a normal blackout, a slot that no fixture owns
/// is 0. The PAR moves from channel 1 to channel 11; red, green and blue held at 255 stay behind.
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_slots_without_fixture() {
    let mut check = SafetyCheck::new(&par_at(1));
    check.check(&white_par(1), 0);
    check.blackout(Stage::Normal, Trigger::Operator, 10);
    check.update_venue(&par_at(11));
    let (frame, _) = check.check(&white_par(11), 20);
    for channel in 1..=4 {
        assert_eq!(
            frame.get(channel),
            Some(0),
            "channel {channel} has no fixture"
        );
    }
}

/// FR-020 across a venue change: a fixture with the same profile and address keeps its held
/// values; only the dark and program-off values change (owner, 2026-12-17). A second PAR joins
/// the venue at channel 11; the first PAR keeps red, green and blue at 255, dimmer dark.
#[test]
fn safety_venue_change_during_normal_blackout_keeps_unchanged_fixture_held() {
    let lamp = par("par");
    let first = placed("lamp", &lamp, 1, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    let second = placed("other", &lamp, 11, (-2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    let mut check = SafetyCheck::new(&par_at(1));
    check.check(&white_par(1), 0);
    check.blackout(Stage::Normal, Trigger::Operator, 10);
    check.update_venue(&venue(vec![lamp], vec![first, second], Vec::new()));
    let (frame, _) = check.check(&white_par(1), 20);
    assert_eq!(frame.get(1), Some(0), "dimmer dark");
    for channel in 2..=4 {
        assert_eq!(frame.get(channel), Some(255), "channel {channel} held");
    }
    for channel in 11..=14 {
        assert_eq!(frame.get(channel), Some(0), "new PAR channel {channel}");
    }
}

/// White PAR at channel 1 in a normal blackout, then the venue changes to `after`; the frame of
/// the PAR's four slots.
fn par_frame_after(after: &Venue) -> [u8; 4] {
    par_frame_across(&par_at(1), after)
}

/// White PAR at channel 1 of `before` in a normal blackout, then the venue changes to `after`;
/// the frame of the PAR's four slots.
fn par_frame_across(before: &Venue, after: &Venue) -> [u8; 4] {
    let mut check = SafetyCheck::new(before);
    check.check(&white_par(1), 0);
    check.blackout(Stage::Normal, Trigger::Operator, 10);
    check.update_venue(after);
    let (frame, _) = check.check(&white_par(1), 20);
    [1, 2, 3, 4].map(|channel| frame.get(channel).unwrap_or(0))
}

/// FR-020: a fixture that loses its output in the new venue keeps nothing held. A mounting value
/// that is not a finite number switches the PAR off; profile and address stay the same.
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_without_output() {
    let lamp = par("par");
    let mut fixture = placed("lamp", &lamp, 1, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    fixture.position.x = f64::NAN;
    let after = venue(vec![lamp], vec![fixture.clone()], Vec::new());
    assert!(!after.has_output(&fixture.id));
    assert_eq!(par_frame_after(&after), [0, 0, 0, 0]);
}

/// FR-020: the same profile identifier with other content counts as another profile (owner,
/// 2026-12-18). Red and green swap places, so no held value stays.
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_with_changed_profile() {
    let mut lamp = par("par");
    let red = lamp.channels[1].function;
    lamp.channels[1].function = lamp.channels[2].function;
    lamp.channels[2].function = red;
    let fixture = placed("lamp", &lamp, 1, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    let after = venue(vec![lamp], vec![fixture], Vec::new());
    assert_eq!(par_frame_after(&after), [0, 0, 0, 0]);
}

/// FR-002 with FR-020: an unchanged fixture keeps its held values within the limits of the new
/// venue. A fixture limit of 0 to 100 on red brings the held 255 down to 100.
#[test]
fn safety_venue_change_during_normal_blackout_keeps_held_values_within_new_limits() {
    let lamp = par("par");
    let mut fixture = placed("lamp", &lamp, 1, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    fixture.limits = vec![FixtureLimit {
        channel: 2,
        min: 0,
        max: 100,
    }];
    let after = venue(vec![lamp], vec![fixture.clone()], Vec::new());
    assert!(after.has_output(&fixture.id));
    assert_eq!(par_frame_after(&after), [0, 100, 255, 255]);
}

/// The PAR at channel 1, mounted at `position`, with `zones` and the venue's zone protection.
fn par_venue(position: (f64, f64, f64), zones: Vec<venue::Zone>, protection: bool) -> Venue {
    let lamp = par("par");
    let fixture = placed("lamp", &lamp, 1, position, (0.0, 180.0, 0.0));
    let safety = SafetySettings {
        zone_protection: protection,
        ..SafetySettings::default()
    };
    venue_with(vec![lamp], vec![fixture], zones, safety)
}

/// FR-020: a fixture mounted elsewhere in the new venue keeps nothing held; its held values
/// could aim the beam somewhere else (owner, 2026-12-19). The PAR moves from (2, 0, 3) to
/// (-2, 0, 3); profile and address stay the same.
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_moved_fixture() {
    let before = par_venue((2.0, 0.0, 3.0), Vec::new(), true);
    let after = par_venue((-2.0, 0.0, 3.0), Vec::new(), true);
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// FR-020: a fixture with a zone rule the old venue did not have keeps nothing held (owner,
/// 2026-12-19). The new venue adds a keep-out zone.
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_with_new_zone() {
    let before = par_venue((2.0, 0.0, 3.0), Vec::new(), true);
    let after = par_venue((2.0, 0.0, 3.0), vec![aside("wall", Rule::KeepOut)], true);
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// FR-020: a zone with the same id and rule but another shape counts as a changed zone rule
/// (owner, 2026-12-19).
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_with_moved_zone() {
    let zone = |min, max| vec![box_zone("wall", min, max, Rule::KeepOut)];
    let before = par_venue(
        (2.0, 0.0, 3.0),
        zone((4.0, -0.5, 0.0), (5.0, 0.5, 1.0)),
        true,
    );
    let after = par_venue(
        (2.0, 0.0, 3.0),
        zone((1.5, -0.5, 0.0), (2.5, 0.5, 1.0)),
        true,
    );
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// FR-020 with FR-017: zone protection switched on by the new venue makes zone rules apply that
/// did not apply before, so the fixture keeps nothing held (owner, 2026-12-19).
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_when_protection_comes_on() {
    let zones = || vec![aside("wall", Rule::KeepOut)];
    let before = par_venue((2.0, 0.0, 3.0), zones(), false);
    let after = par_venue((2.0, 0.0, 3.0), zones(), true);
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// FR-020: a zone with the same id and shape but another rule counts as a changed zone rule
/// (owner, 2026-12-19). The wall turns from keep out into dark.
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_with_changed_zone_rule() {
    let before = par_venue((2.0, 0.0, 3.0), vec![aside("wall", Rule::KeepOut)], true);
    let after = par_venue((2.0, 0.0, 3.0), vec![aside("wall", Rule::Dark)], true);
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// FR-020 with FR-017: zone protection switched off by the new venue changes the zone rules that
/// act on the fixture too, so it keeps nothing held: every change of those rules counts, in either
/// direction (owner, 2026-12-19).
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_when_protection_goes_off() {
    let zones = || vec![aside("wall", Rule::KeepOut)];
    let before = par_venue((2.0, 0.0, 3.0), zones(), true);
    let after = par_venue((2.0, 0.0, 3.0), zones(), false);
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// The PAR venue of `par_venue` with the fixture's own zone protection set, venue protection on
/// and a keep-out wall.
fn par_venue_fixture_protection(protection: bool) -> Venue {
    let lamp = par("par");
    let mut fixture = placed("lamp", &lamp, 1, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    fixture.zone_protection = protection;
    venue(
        vec![lamp],
        vec![fixture],
        vec![aside("wall", Rule::KeepOut)],
    )
}

/// FR-020 with FR-017: the fixture's own zone protection switched on by the new venue makes zone
/// rules apply that did not apply before, so it keeps nothing held (owner, 2026-12-19).
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_when_its_protection_comes_on() {
    let before = par_venue_fixture_protection(false);
    let after = par_venue_fixture_protection(true);
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// FR-020 with FR-017: the fixture's own zone protection switched off by the new venue changes the
/// zone rules that act on it, so it keeps nothing held (owner, 2026-12-19).
#[test]
fn safety_venue_change_during_normal_blackout_zeroes_fixture_when_its_protection_goes_off() {
    let before = par_venue_fixture_protection(true);
    let after = par_venue_fixture_protection(false);
    assert_eq!(par_frame_across(&before, &after), [0, 0, 0, 0]);
}

/// FR-020 with FR-017: the comparison takes the zone protection in force, not the stored one. The
/// host switches venue protection off during the blackout; the reloaded venue, the same as
/// before, stores it on, so zone rules apply again and the PAR keeps nothing held.
#[test]
fn safety_venue_change_during_normal_blackout_compares_protection_switched_at_the_host() {
    let zones = || vec![aside("wall", Rule::KeepOut)];
    let before = par_venue((2.0, 0.0, 3.0), zones(), true);
    let mut check = SafetyCheck::new(&before);
    check.check(&white_par(1), 0);
    check.blackout(Stage::Normal, Trigger::Operator, 10);
    check
        .set_zone_protection(Scope::Venue, false, Origin::Host)
        .unwrap();
    check.update_venue(&par_venue((2.0, 0.0, 3.0), zones(), true));
    let (frame, _) = check.check(&white_par(1), 20);
    let slots = [1, 2, 3, 4].map(|channel| frame.get(channel).unwrap_or(0));
    assert_eq!(slots, [0, 0, 0, 0]);
}

/// FR-020: the same zones, rules, mounting and protection keep the held values; the comparison
/// does not throw away a blackout for nothing.
#[test]
fn safety_venue_change_during_normal_blackout_keeps_fixture_with_same_zones() {
    let zones = || vec![aside("wall", Rule::KeepOut)];
    let before = par_venue((2.0, 0.0, 3.0), zones(), true);
    let after = par_venue((2.0, 0.0, 3.0), zones(), true);
    assert_eq!(par_frame_across(&before, &after), [0, 255, 255, 255]);
}

/// FR-002 with FR-020 and FR-012: a dark value outside its channel limit still goes out; a
/// blackout and a dark light come before a limit (owner, 2026-12-18). A PAR whose dimmer is
/// limited to 20 to 255 sends 0 in a normal blackout; a head whose dimmer is dark at 255 and
/// limited to 0 to 200 sends 255 at start-up, while its position is unknown and a zone protects
/// it.
#[test]
fn safety_dark_value_outside_its_limit_goes_out() {
    let mut lamp = par("par");
    lamp.channels[0].limit = Some(Limit { min: 20, max: 255 });
    let mut head = inverted_dimmer_head("head");
    head.channels[4].limit = Some(Limit { min: 0, max: 200 });
    let fixtures = vec![
        placed("lamp", &lamp, 1, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0)),
        hanging("head", &head, 11),
    ];
    let zones = vec![aside("aside", Rule::Dark)];
    let mut check = SafetyCheck::new(&venue(vec![lamp, head], fixtures, zones));
    let mut request = white_par(1);
    aim_request(&mut request, 11, 30_000, 20_000, 100);
    let (frame, _) = check.check(&request, 0);
    assert_eq!(frame.get(1), Some(255), "PAR dimmer lit within its limit");
    assert_eq!(frame.get(15), Some(255), "head dark at start-up");
    let frame = *check.blackout(Stage::Normal, Trigger::Operator, 10).slots();
    assert_eq!(frame[0], 0, "PAR dimmer dark in normal blackout");
}
