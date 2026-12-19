//! Built-in programs and zone protection per venue and per fixture (FR-013, FR-017, FR-018,
//! FR-019).

#![cfg(test)]

mod common;

use common::*;
use safety::{Millis, Origin, Reason, Refused, Request, SafetyCheck, Scope, Stage, Trigger};
use venue::{Fixture, Limit, Profile, Rule, SafetySettings, Venue, Zone};

/// Protection off for the venue.
fn off() -> SafetySettings {
    SafetySettings {
        zone_protection: false,
        ..SafetySettings::default()
    }
}

fn one_head(zones: Vec<Zone>, safety: SafetySettings) -> (Profile, Fixture, Venue) {
    let profile = fast_head("head", 360.0, 360.0, 0);
    let fixture = hanging("head", &profile, 1);
    let venue = venue_with(vec![profile.clone()], vec![fixture.clone()], zones, safety);
    (profile, fixture, venue)
}

/// The head at `first` lit at pan 0 and tilt 0 (straight down) with a program running.
fn programmed(request: &mut Request, first: u16) {
    aim_request(request, first, dmx(0.0, 540.0), dmx(0.0, 270.0), 255);
    request.set(first + PROGRAM - 1, 50);
}

fn request(first: u16) -> Request {
    let mut request = Request::new();
    programmed(&mut request, first);
    request
}

/// The program value and dimmer sent for the head at `first`, and their reasons.
fn frame_of(
    check: &mut SafetyCheck,
    request: &Request,
    first: u16,
    now: Millis,
) -> ((u8, Option<Reason>), (u8, Option<Reason>)) {
    let (frame, report) = check.check(request, now);
    let at = |offset: u16| {
        let channel = first + offset - 1;
        (
            frame.get(channel).unwrap_or(0),
            report.entry(channel).map(|e| e.reason),
        )
    };
    (at(PROGRAM), at(DIMMER))
}

#[test]
fn safety_program_runs_without_zones() {
    let (_, _, venue) = one_head(Vec::new(), SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    let (program, dimmer) = frame_of(&mut check, &request(1), 1, 0);
    assert_eq!(program, (50, None));
    assert_eq!(dimmer, (255, None));
}

#[test]
fn safety_program_refused_with_zones_and_protection_on() {
    let (_, _, venue) = one_head(vec![aside("aside", Rule::Dark)], SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    for frame in 0..300 {
        let (program, _) = frame_of(&mut check, &request(1), 1, frame * FRAME_MS);
        assert_eq!(program, (0, Some(Reason::ProgramRefused)));
    }
}

#[test]
fn safety_program_runs_with_protection_off() {
    let (_, _, venue) = one_head(vec![under("under", Rule::Both)], off());
    let mut check = SafetyCheck::new(&venue);
    let (program, dimmer) = frame_of(&mut check, &request(1), 1, 0);
    assert_eq!(program, (50, None));
    assert_eq!(dimmer, (255, None), "no zone rule acts");
}

#[test]
fn safety_remote_cannot_switch_protection_off() {
    let (_, _, venue) = one_head(vec![aside("aside", Rule::Dark)], SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    assert_eq!(
        check.set_zone_protection(Scope::Venue, false, Origin::Remote),
        Err(Refused::RemoteSwitchOff)
    );
    assert!(check.zone_protection(None));
    assert_eq!(
        check.set_zone_protection(Scope::Venue, false, Origin::Host),
        Ok(())
    );
    assert!(!check.zone_protection(None));
    assert_eq!(
        check.set_zone_protection(Scope::Venue, true, Origin::Remote),
        Ok(()),
        "switching on is allowed from anywhere"
    );
    assert!(check.zone_protection(None));
}

#[test]
fn safety_protection_on_by_default() {
    assert!(SafetySettings::default().zone_protection);
    let (_, fixture, venue) = one_head(vec![aside("aside", Rule::Dark)], SafetySettings::default());
    assert!(fixture.zone_protection);
    let check = SafetyCheck::new(&venue);
    assert!(check.zone_protection(None));
    assert!(check.zone_protection(Some(&fixture.id)));
}

/// FR-018: with zone protection off, limits and blackout still act.
#[test]
fn safety_limits_and_blackout_stay_active_with_protection_off() {
    let mut profile = fast_head("head", 360.0, 360.0, 0);
    profile.channels[4].limit = Some(Limit { min: 0, max: 200 });
    let mut fixture = hanging("head", &profile, 1);
    fixture.zone_protection = false;
    let venue = venue_with(
        vec![profile],
        vec![fixture],
        vec![under("under", Rule::Both)],
        off(),
    );
    let mut check = SafetyCheck::new(&venue);
    let (_, dimmer) = frame_of(&mut check, &request(1), 1, 0);
    assert_eq!(dimmer, (200, Some(Reason::Limit { min: 0, max: 200 })));
    check.blackout(Stage::Normal, Trigger::Operator, FRAME_MS);
    let (program, dimmer) = frame_of(&mut check, &request(1), 1, 2 * FRAME_MS);
    assert_eq!(program, (0, Some(Reason::Blackout(Stage::Normal))));
    assert_eq!(dimmer, (0, Some(Reason::Blackout(Stage::Normal))));
}

/// Frames from `from` until the dimmer at `first` is lit; every frame before reports the
/// program refused and the dimmer dark for an unknown position.
fn dark_until_certain(check: &mut SafetyCheck, first: u16, from: Millis) -> Millis {
    let mut now = from;
    loop {
        let (program, dimmer) = frame_of(check, &request(first), first, now);
        assert_eq!(program, (0, Some(Reason::ProgramRefused)), "at {now}");
        if dimmer.0 == 255 {
            return now;
        }
        assert_eq!(dimmer, (0, Some(Reason::PositionUnknown)), "at {now}");
        assert!(now < from + 20_000, "still dark after 20 s");
        now += FRAME_MS;
    }
}

/// FR-019: switching protection on stops the program and keeps the light dark until the
/// position is certain.
#[test]
fn safety_protection_on_stops_programs_and_darkens_until_certain() {
    let (_, _, venue) = one_head(vec![aside("aside", Rule::Dark)], off());
    let mut check = SafetyCheck::new(&venue);
    for frame in 0..10 {
        let (program, dimmer) = frame_of(&mut check, &request(1), 1, frame * FRAME_MS);
        assert_eq!((program.0, dimmer.0), (50, 255));
    }
    check
        .set_zone_protection(Scope::Venue, true, Origin::Remote)
        .unwrap();
    let lit_at = dark_until_certain(&mut check, 1, 10 * FRAME_MS);
    assert!(lit_at > 10 * FRAME_MS, "dark for at least one frame");
}

/// FR-019: a zone added to the venue stops the program and keeps the light dark until the
/// position is certain.
#[test]
fn safety_added_zone_stops_programs_and_darkens_until_certain() {
    let (profile, fixture, venue) = one_head(Vec::new(), SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    for frame in 0..10 {
        let (program, dimmer) = frame_of(&mut check, &request(1), 1, frame * FRAME_MS);
        assert_eq!((program.0, dimmer.0), (50, 255));
    }
    let with_zone = venue_with(
        vec![profile],
        vec![fixture],
        vec![aside("aside", Rule::Dark)],
        SafetySettings::default(),
    );
    check.update_venue(&with_zone);
    let lit_at = dark_until_certain(&mut check, 1, 10 * FRAME_MS);
    assert!(lit_at > 10 * FRAME_MS, "dark for at least one frame");
}

/// Two heads at channels 1 and 11, each with a `both` zone straight under it; the first with
/// zone protection off.
fn two_heads(safety: SafetySettings) -> (Fixture, Fixture, Venue) {
    let profile = fast_head("head", 360.0, 360.0, 0);
    let mut free = hanging("free", &profile, 1);
    free.zone_protection = false;
    let guarded = placed("guarded", &profile, 11, (3.0, 0.0, 3.0), (0.0, 180.0, 0.0));
    let zones = vec![
        under("under-free", Rule::Both),
        box_zone(
            "under-guarded",
            (2.5, -0.5, 0.0),
            (3.5, 0.5, 0.5),
            Rule::Both,
        ),
    ];
    let venue = venue_with(
        vec![profile],
        vec![free.clone(), guarded.clone()],
        zones,
        safety,
    );
    (free, guarded, venue)
}

fn both_aimed_down() -> Request {
    let mut request = Request::new();
    programmed(&mut request, 1);
    programmed(&mut request, 11);
    request
}

/// FR-017: a fixture with zone protection off ignores the zones; every other fixture keeps them.
#[test]
fn safety_fixture_protection_off_ignores_zones_for_that_fixture_only() {
    let (free, guarded, venue) = two_heads(SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    assert!(!check.zone_protection(Some(&free.id)));
    assert!(check.zone_protection(Some(&guarded.id)));
    let request = both_aimed_down();
    for frame in 0..400 {
        let now = frame * FRAME_MS;
        let (_, free_dimmer) = frame_of(&mut check, &request, 1, now);
        let (_, guarded_dimmer) = frame_of(&mut check, &request, 11, now);
        assert_eq!(free_dimmer, (255, None), "at {now}");
        // The guarded head is dark until its position is certain, then lit at the zone edge.
        if frame == 0 {
            assert_eq!(guarded_dimmer, (0, Some(Reason::PositionUnknown)));
        }
    }
    let (frame, _) = check.check(&request, 400 * FRAME_MS);
    assert_eq!(axis(frame.slots(), PAN), dmx(0.0, 540.0));
    assert_eq!(axis(frame.slots(), TILT), dmx(0.0, 270.0));
    assert_ne!(axis(frame.slots(), 10 + TILT), dmx(0.0, 270.0), "kept out");
}

#[test]
fn safety_program_runs_on_fixture_with_protection_off() {
    let (_, _, venue) = two_heads(SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    let request = both_aimed_down();
    let (free, _) = frame_of(&mut check, &request, 1, 0);
    let (guarded, _) = frame_of(&mut check, &request, 11, 0);
    assert_eq!(free, (50, None));
    assert_eq!(guarded, (0, Some(Reason::ProgramRefused)));
}

#[test]
fn safety_remote_cannot_switch_fixture_protection_off() {
    let (free, guarded, venue) = two_heads(SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    assert_eq!(
        check.set_zone_protection(Scope::Fixture(guarded.id.clone()), false, Origin::Remote),
        Err(Refused::RemoteSwitchOff)
    );
    assert!(check.zone_protection(Some(&guarded.id)));
    assert_eq!(
        check.set_zone_protection(Scope::Fixture(free.id.clone()), true, Origin::Remote),
        Ok(())
    );
    assert!(check.zone_protection(Some(&free.id)));
    assert_eq!(
        check.set_zone_protection(Scope::Fixture(id("nobody")), true, Origin::Host),
        Err(Refused::UnknownFixture(id("nobody")))
    );
}

/// FR-013, FR-017: a head without dimmer or shutter treats a dark zone as keep-out; with
/// protection off for the venue that rule is gone too.
#[test]
fn safety_venue_protection_off_lifts_keep_out_of_fixture_without_dimmer() {
    let profile = rgb_head("head");
    let fixture = hanging("head", &profile, 1);
    let aimed_down = {
        let mut request = Request::new();
        aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(0.0, 270.0), 255);
        request
    };
    let run = |safety: SafetySettings| {
        let venue = venue_with(
            vec![profile.clone()],
            vec![fixture.clone()],
            vec![under("under", Rule::Dark)],
            safety,
        );
        let mut check = SafetyCheck::new(&venue);
        let mut kept_out = false;
        let mut last = [0u8; 512];
        for frame in 0..400 {
            let (sent, report) = check.check(&aimed_down, frame * FRAME_MS);
            kept_out |= report
                .entries()
                .iter()
                .any(|e| matches!(e.reason, Reason::KeepOut(_) | Reason::NoWayOut(_)));
            last = *sent.slots();
        }
        (kept_out, last)
    };
    let (kept_out, last) = run(SafetySettings::default());
    assert!(kept_out, "protection on: the dark zone is a keep-out zone");
    assert_ne!(axis(&last, TILT), dmx(0.0, 270.0));
    let (kept_out, last) = run(off());
    assert!(!kept_out, "protection off: no zone rule");
    assert_eq!(&last[..5], &aimed_down.slots()[..5]);
}

/// FR-019: switching protection on for one fixture stops its program and darkens it until its
/// position is certain.
#[test]
fn safety_fixture_protection_on_stops_its_program() {
    let (free, _, venue) = two_heads(SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    let request = both_aimed_down();
    let (program, _) = frame_of(&mut check, &request, 1, 0);
    assert_eq!(program, (50, None));
    check
        .set_zone_protection(Scope::Fixture(free.id), true, Origin::Remote)
        .unwrap();
    let (program, dimmer) = frame_of(&mut check, &request, 1, FRAME_MS);
    assert_eq!(program, (0, Some(Reason::ProgramRefused)));
    assert_eq!(dimmer, (0, Some(Reason::PositionUnknown)));
}

/// Pan and tilt sent for the head at channel 1, and its dimmer.
fn aimed(check: &mut SafetyCheck, pan: u16, tilt: u16, now: Millis) -> ((u16, u16), u8) {
    let mut request = Request::new();
    aim_request(&mut request, 1, pan, tilt, 255);
    let (frame, _) = check.check(&request, now);
    let slots = frame.slots();
    (
        (axis(slots, PAN), axis(slots, TILT)),
        slots[usize::from(DIMMER) - 1],
    )
}

/// FR-009, FR-011 with FR-019: switching zone protection on, for `scope`, keeps pan and tilt
/// where the last frame sent them and sends the dark value. With protection off the head followed
/// the request to a second position; the first frame after the switch must not send it back to
/// the position from before protection went off.
fn protection_on_keeps_last_sent_position(off: Scope, on: Scope) {
    let (_, _, venue) = one_head(vec![aside("aside", Rule::Dark)], SafetySettings::default());
    let mut check = SafetyCheck::new(&venue);
    let first = (dmx(0.0, 540.0), dmx(0.0, 270.0));
    let second = (dmx(0.0, 540.0), dmx(20.0, 270.0));
    let mut now = 0;
    // Start-up: the position is unknown and the head needs up to 1.5 s to arrive.
    for _ in 0..100 {
        aimed(&mut check, first.0, first.1, now);
        now += FRAME_MS;
    }
    assert_eq!(
        aimed(&mut check, first.0, first.1, now),
        (first, 255),
        "lit at the first position"
    );
    now += FRAME_MS;

    check.set_zone_protection(off, false, Origin::Host).unwrap();
    let mut last = (first, 255);
    for _ in 0..10 {
        last = aimed(&mut check, second.0, second.1, now);
        now += FRAME_MS;
    }
    assert_eq!(
        last,
        (second, 255),
        "lit at the second position with protection off"
    );

    check.set_zone_protection(on, true, Origin::Host).unwrap();
    assert_eq!(
        aimed(&mut check, second.0, second.1, now),
        (second, 0),
        "pan and tilt stay where the last lit frame put them, and the light goes dark"
    );
}

#[test]
fn safety_protection_on_does_not_move_lit_head_to_old_position() {
    protection_on_keeps_last_sent_position(Scope::Venue, Scope::Venue);
}

#[test]
fn safety_fixture_protection_on_does_not_move_lit_head_to_old_position() {
    protection_on_keeps_last_sent_position(Scope::Fixture(id("head")), Scope::Fixture(id("head")));
}
