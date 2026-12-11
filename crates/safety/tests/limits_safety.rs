//! Limits, fixtures without output, unsafe fixtures and unpatched slots (FR-002, FR-003,
//! FR-004, SC-002).

#![cfg(test)]

mod common;

use common::*;
use proptest::prelude::*;
use safety::{Cause, Millis, Reason, Request, SafetyCheck, Stage, Trigger};
use venue::{FixtureLimit, Limit, Rule, StoredRule};

/// A head at channel 1 with a profile limit on the dimmer (0 to 200) and a fixture limit on pan
/// coarse (50 to 150); a second head at channel 11 with only the profile limit; a PAR at 21 with
/// a profile limit on red (10 to 100) and a fixture limit on green (20 to 30).
fn limited_venue() -> venue::Venue {
    let mut head = moving_head("head");
    head.channels[4].limit = Some(Limit { min: 0, max: 200 });
    let mut lamp = par("par");
    lamp.channels[1].limit = Some(Limit { min: 10, max: 100 });
    let mut first = hanging("first", &head, 1);
    first.limits = vec![FixtureLimit {
        channel: 1,
        min: 50,
        max: 150,
    }];
    let second = placed("second", &head, 11, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    let mut lamp_fixture = placed("lamp", &lamp, 21, (-2.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    lamp_fixture.limits = vec![FixtureLimit {
        channel: 3,
        min: 20,
        max: 30,
    }];
    venue(
        vec![head, lamp],
        vec![first, second, lamp_fixture],
        Vec::new(),
    )
}

/// Channel, lowest and highest value of every limit in [`limited_venue`].
const LIMITS: [(u16, u8, u8); 5] = [
    (1, 50, 150),
    (5, 0, 200),
    (15, 0, 200),
    (22, 10, 100),
    (23, 20, 30),
];

fn request_of(slots: &[u8]) -> Request {
    let mut all = [0u8; 512];
    all.copy_from_slice(slots);
    Request::from_slots(all)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// SC-002: every value sent stays within the fixture limit, else the profile limit, and each
    /// clamped value has a report entry with the limit.
    #[test]
    fn safety_values_stay_within_profile_and_fixture_limits(
        slots in proptest::collection::vec(any::<u8>(), 512),
        time in 0u64..100_000,
    ) {
        let venue = limited_venue();
        let mut check = SafetyCheck::new(&venue);
        let request = request_of(&slots);
        let (frame, report) = check.check(&request, time);
        for (channel, min, max) in LIMITS {
            let sent = frame.get(channel).unwrap();
            let asked = request.get(channel).unwrap();
            prop_assert!((min..=max).contains(&sent), "channel {channel}: {sent}");
            if asked != sent {
                let entry = report.entry(channel).unwrap();
                prop_assert_eq!(
                    entry.reason,
                    Reason::Limit { min, max },
                    "channel {}",
                    channel
                );
                prop_assert_eq!(entry.requested, asked);
                prop_assert_eq!(entry.sent, sent);
            } else {
                prop_assert!(report.entry(channel).is_none());
            }
        }
    }

    /// FR-004: a slot that belongs to no fixture is sent as 0, whatever the request.
    #[test]
    fn safety_slot_without_fixture_stays_zero(
        slots in proptest::collection::vec(any::<u8>(), 512),
    ) {
        let venue = limited_venue();
        let mut check = SafetyCheck::new(&venue);
        let request = request_of(&slots);
        let (frame, report) = check.check(&request, 0);
        // Channels 1 to 7, 11 to 17 and 21 to 24 belong to fixtures.
        let patched = |c: u16| (1..=7).contains(&c) || (11..=17).contains(&c) || (21..=24).contains(&c);
        for channel in (1..=512u16).filter(|&c| !patched(c)) {
            prop_assert_eq!(frame.get(channel), Some(0), "channel {}", channel);
            if request.get(channel) != Some(0) {
                let entry = report.entry(channel).unwrap();
                prop_assert_eq!(entry.reason, Reason::Unpatched);
                prop_assert_eq!(entry.fixture, None);
            }
        }
    }
}

/// Every slot of a fixture is 0 except its dark values, and each changed slot carries `reason`.
fn assert_dark(
    check: &mut SafetyCheck,
    request: &Request,
    first: u16,
    count: u16,
    dark: &[(u16, u8)],
    reason: Reason,
) {
    let (frame, report) = check.check(request, 0);
    for channel in first..first + count {
        let expected = dark
            .iter()
            .find(|(c, _)| *c == channel)
            .map_or(0, |(_, v)| *v);
        assert_eq!(frame.get(channel), Some(expected), "channel {channel}");
        if request.get(channel) != Some(expected) {
            assert_eq!(
                report.entry(channel).map(|e| e.reason),
                Some(reason),
                "channel {channel}"
            );
        }
    }
}

/// A request with every slot at 255.
fn full() -> Request {
    Request::from_slots([255; 512])
}

/// FR-003: a fixture the venue switched off (a fixture limit outside the profile limit) gets its
/// dark values; a dimmer dark at 255 stays 255.
#[test]
fn safety_switched_off_fixture_gets_dark_values() {
    let mut profile = inverted_dimmer_head("head");
    profile.channels[4].limit = Some(Limit { min: 100, max: 255 });
    let mut fixture = hanging("head", &profile, 1);
    fixture.limits = vec![FixtureLimit {
        channel: 5,
        min: 0,
        max: 255,
    }];
    let venue = venue(vec![profile], vec![fixture.clone()], Vec::new());
    assert!(!venue.has_output(&fixture.id));
    let mut check = SafetyCheck::new(&venue);
    let request = Request::from_slots([77; 512]);
    assert_dark(
        &mut check,
        &request,
        1,
        7,
        &[(DIMMER, 255)],
        Reason::FixtureOff,
    );
}

/// FR-003: a fixture whose profile is missing is dark: its one slot is 0.
#[test]
fn safety_missing_profile_is_dark() {
    let profile = moving_head("head");
    let mut fixture = hanging("head", &profile, 10);
    fixture.profile = id("no-such-profile");
    let venue = venue(vec![profile], vec![fixture], Vec::new());
    let mut check = SafetyCheck::new(&venue);
    let (frame, report) = check.check(&full(), 0);
    assert_eq!(frame.get(10), Some(0));
    let entry = report.entry(10).unwrap();
    assert_eq!(entry.reason, Reason::Unsafe(Cause::NoProfile));
    assert_eq!(entry.fixture, Some(0));
}

/// FR-003: a mounting value that is not a finite number makes the fixture dark: the venue
/// switches it off, or the aim maths refuses it.
#[test]
fn safety_mounting_value_not_finite_is_dark() {
    let profile = moving_head("head");
    let mut fixture = hanging("head", &profile, 1);
    fixture.position.x = f64::NAN;
    let venue = venue(vec![profile], vec![fixture], Vec::new());
    let mut check = SafetyCheck::new(&venue);
    let (frame, report) = check.check(&full(), 0);
    for channel in 1..=7u16 {
        assert_eq!(frame.get(channel), Some(0), "channel {channel}");
        let reason = report.entry(channel).unwrap().reason;
        assert!(
            matches!(
                reason,
                Reason::FixtureOff | Reason::Unsafe(Cause::NotANumber)
            ),
            "channel {channel}: {reason:?}"
        );
    }
}

/// A zone whose rule text no version of the format knows acts as `both`: the same requests give
/// the same frames as with a `both` zone, and the beam is kept out of it and dark.
#[test]
fn safety_unknown_zone_rule_acts_as_both() {
    let profile = moving_head("head");
    let fixture = hanging("head", &profile, 1);
    let mut unknown = under("zone", Rule::Both);
    unknown.rule = StoredRule::Unknown("glow".into());
    let known = under("zone", Rule::Both);
    let mut a = SafetyCheck::new(&venue(
        vec![profile.clone()],
        vec![fixture.clone()],
        vec![unknown],
    ));
    let mut b = SafetyCheck::new(&venue(vec![profile], vec![fixture], vec![known]));
    let tilt_clear = dmx(60.0, 270.0);
    let tilt_in_zone = dmx(0.0, 270.0);
    let mut request = Request::new();
    let mut cut = false;
    for (step, tilt) in [(0, tilt_clear), (300, tilt_in_zone)] {
        aim_request(&mut request, 1, dmx(0.0, 540.0), tilt, 255);
        for frame in 0..200u64 {
            let now = (step + frame) * FRAME_MS;
            let (fa, ra) = a.check(&request, now);
            let (fa, ra) = (*fa.slots(), ra.entries().to_vec());
            let (fb, rb) = b.check(&request, now);
            assert_eq!(&fa, fb.slots(), "frame at {now}");
            assert_eq!(ra, rb.entries(), "report at {now}");
            cut |= ra
                .iter()
                .any(|e| e.channel == TILT && matches!(e.reason, Reason::KeepOut(0)));
        }
    }
    assert!(cut, "the move into the zone is never cut at its edge");
}

/// FR-002 with zones: the position a head takes to keep its beam out of a keep-out zone stays
/// within the channel limits. A head whose tilt limit allows only positions inside the zone stays
/// dark there instead of leaving the limit.
#[test]
fn safety_keep_out_never_moves_a_head_past_its_limits() {
    let head = moving_head("head");
    let mut fixture = hanging("head", &head, 1);
    // Tilt coarse 120 to 135: about 4 degrees either side of straight down.
    fixture.limits = vec![FixtureLimit {
        channel: TILT,
        min: 120,
        max: 135,
    }];
    let below = box_zone("below", (-3.0, -3.0, 0.0), (3.0, 3.0, 2.0), Rule::KeepOut);
    let mut check = SafetyCheck::new(&venue(vec![head], vec![fixture], vec![below]));
    let mut request = Request::new();
    for frame in 0..300u64 {
        let pan = (frame as f64 * 7.0) % 360.0 - 180.0;
        aim_request(&mut request, 1, dmx(pan, 540.0), dmx(0.0, 270.0), 255);
        let (sent, report) = check.check(&request, frame * FRAME_MS);
        let tilt = sent.slots()[usize::from(TILT) - 1];
        assert!(
            (120..=135).contains(&tilt),
            "frame {frame}: tilt coarse {tilt} outside 120 to 135: {report:?}"
        );
        assert_eq!(
            sent.get(DIMMER),
            Some(0),
            "frame {frame}: lit inside the zone"
        );
    }
}

/// A head with a tilt limit and a dark zone aside, so the head step runs; tilt is requested at
/// coarse 128, inside the limit of 120 to 135.
fn tilt_limited(min: u8, max: u8) -> venue::Venue {
    let head = moving_head("head");
    let mut fixture = hanging("head", &head, 1);
    fixture.limits = vec![FixtureLimit {
        channel: TILT,
        min: min.into(),
        max: max.into(),
    }];
    venue(vec![head], vec![fixture], vec![aside("aside", Rule::Dark)])
}

/// Every frame keeps tilt coarse within `min` to `max`.
fn assert_tilt_within(check: &mut SafetyCheck, from: Millis, min: u8, max: u8) {
    let mut request = Request::new();
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(0.0, 270.0), 255);
    for frame in 0..100u64 {
        let (sent, report) = check.check(&request, from + frame * FRAME_MS);
        let tilt = sent.slots()[usize::from(TILT) - 1];
        assert!(
            (min..=max).contains(&tilt),
            "frame {frame}: tilt coarse {tilt} outside {min} to {max}: {report:?}"
        );
    }
}

/// FR-002: after a release from hard blackout (0 on every channel) the held pan and tilt come
/// back within the limits before they go out.
#[test]
fn safety_release_from_hard_blackout_keeps_the_limits() {
    let mut check = SafetyCheck::new(&tilt_limited(120, 135));
    assert_tilt_within(&mut check, 0, 120, 135);
    check.blackout(Stage::Hard, Trigger::Operator, 3_000);
    check.release();
    assert_tilt_within(&mut check, 3_000 + FRAME_MS, 120, 135);
}

/// FR-002: a venue change that narrows a limit holds the next frames within the new limit, not
/// at the values held from before.
#[test]
fn safety_venue_change_keeps_the_new_limits() {
    let mut check = SafetyCheck::new(&tilt_limited(120, 135));
    assert_tilt_within(&mut check, 0, 120, 135);
    check.update_venue(&tilt_limited(130, 135));
    assert_tilt_within(&mut check, 3_000, 130, 135);
}
