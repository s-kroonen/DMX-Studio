//! Beams stay out of zones (FR-005 to FR-009, FR-011, FR-013, FR-014, SC-001), on simulated
//! heads with lag.
#![cfg(test)]

mod common;

use common::*;
use proptest::prelude::*;
use safety::{Reason, Request, SafetyCheck};
use venue::{Profile, Rule, Zone};

/// A box zone: lowest corner, highest corner and rule.
type ZoneSpec = ((f64, f64, f64), (f64, f64, f64), Rule);

/// What one random show asks: a head, zones and requests.
#[derive(Debug, Clone)]
struct Show {
    at: (f64, f64, f64),
    ypr: (f64, f64, f64),
    /// Pan and tilt speed of the profile; `None`: no head speed, the default wait applies.
    speeds: Option<(f64, f64)>,
    /// Dimmer response time of the profile; `None`: none stated.
    response_ms: Option<u32>,
    /// The real head is this many times faster than the profile states, at least.
    faster: f64,
    /// The real dimmer takes this share of the stated response time.
    response_share: f64,
    zones: Vec<ZoneSpec>,
    steps: Vec<(u16, u16, u8, u32)>,
}

/// True when the head stands inside a zone or within 5 cm of it: every beam starts there, so
/// no position keeps it out of a keep-out zone, and the check can only keep it dark.
fn head_in_a_zone(show: &Show) -> bool {
    let (x, y, z) = show.at;
    show.zones.iter().any(|(min, max, _)| {
        let near = |v: f64, low: f64, high: f64| v >= low - 0.05 && v <= high + 0.05;
        near(x, min.0, max.0) && near(y, min.1, max.1) && near(z, min.2, max.2)
    })
}

fn show() -> impl Strategy<Value = Show> {
    (
        mounting(),
        prop::option::of((60.0..400.0, 40.0..300.0)),
        prop::option::of(0u32..300),
        1.0..3.0,
        0.0..=1.0,
        prop::collection::vec((zone_box(), rule()), 1..4),
        prop::collection::vec(show_step(), 1..8),
    )
        .prop_map(
            |((at, ypr), speeds, response_ms, faster, response_share, zones, steps)| Show {
                at,
                ypr,
                speeds,
                response_ms,
                faster,
                response_share,
                zones: zones
                    .into_iter()
                    .map(|((min, max), rule)| (min, max, rule))
                    .collect(),
                steps,
            },
        )
}

/// Runs a show and calls `look` at every time it looks at the head, with the zones.
fn run(show: &Show, mut look: impl FnMut(&SimHead, &[Zone])) {
    let mut profile: Profile = moving_head("head");
    if let Some((pan, tilt)) = show.speeds {
        profile.motion = Some(venue::Motion {
            pan_deg_per_s: Some(pan),
            tilt_deg_per_s: Some(tilt),
        });
    }
    profile.dimmer_response_ms = show.response_ms;
    let fixture = placed("fx", &profile, 1, show.at, show.ypr);
    let zones: Vec<Zone> = show
        .zones
        .iter()
        .enumerate()
        .map(|(i, (min, max, rule))| box_zone(&format!("z{i}"), *min, *max, *rule))
        .collect();
    let venue = venue(vec![profile.clone()], vec![fixture.clone()], zones.clone());
    // The real head: at least as fast as the profile states, or a full travel within the
    // default wait; its dimmer at least as fast as stated, or within one update.
    let speeds = match show.speeds {
        Some((pan, tilt)) => (pan * show.faster, tilt * show.faster),
        None => {
            let wait = f64::from(venue::DEFAULT_WAIT_MS) / 1000.0;
            (540.0 / wait * show.faster, 270.0 / wait * show.faster)
        }
    };
    let stated = show.response_ms.map_or(FRAME_MS, u64::from);
    let response = (stated as f64 * show.response_share).floor() as u64;
    let mut run = Run {
        check: SafetyCheck::new(&venue),
        sim: SimHead::new(&fixture, &profile, speeds, response),
        time: 1_000,
        dark_value: 0,
    };
    let mut request = Request::new();
    let mut first = true;
    for &(pan, tilt, dimmer, frames) in &show.steps {
        aim_request(&mut request, 1, pan, tilt, dimmer);
        for _ in 0..frames {
            if first {
                // The position at start-up is unknown; the head is taken to be where the first
                // frame aims it, so every later move is judged.
                run.frame(&request, |_, _| {});
                run.sim.arrive();
                first = false;
                continue;
            }
            run.frame(&request, |sim, _| look(sim, &zones));
        }
    }
}

fn dark_rule(rule: venue::Rule) -> bool {
    matches!(rule.into_effective(), (_, true))
}

trait Effective {
    /// (keep out, dark) for a head with a dimmer.
    fn into_effective(self) -> (bool, bool);
}

impl Effective for venue::Rule {
    fn into_effective(self) -> (bool, bool) {
        match self {
            Rule::Dark => (false, true),
            Rule::KeepOut => (true, false),
            Rule::Both => (true, true),
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// SC-001: no frame lights a beam that can be inside a dark zone.
    #[test]
    fn safety_no_lit_beam_in_dark_zone(show in show()) {
        run(&show, |sim, zones| {
            if sim.lit {
                for zone in zones {
                    if dark_rule(zone.rule()) {
                        assert!(!sim.reaches(zone), "lit beam in dark zone {} at {:?}", zone.id, sim.at);
                    }
                }
            }
        });
    }

    /// SC-001: no frame sends a position that brings a beam inside a keep-out zone, lit or dark.
    #[test]
    fn safety_no_position_in_keep_out_zone(show in show()) {
        prop_assume!(!head_in_a_zone(&show));
        run(&show, |sim, zones| {
            for zone in zones {
                if zone.rule().into_effective().0 {
                    assert!(!sim.reaches(zone), "beam in keep-out zone {} at {:?}", zone.id, sim.at);
                }
            }
        });
    }
}

/// A head hanging at the origin, settled lit at `tilt_deg` (pan 0), with these zones.
fn settled(profile: &Profile, zones: Vec<Zone>, tilt_deg: f64) -> (SafetyCheck, Request, u64) {
    let fixture = hanging("fx", profile, 1);
    let venue = venue(vec![profile.clone()], vec![fixture], zones);
    let mut check = SafetyCheck::new(&venue);
    let mut request = Request::new();
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(tilt_deg, 270.0), 255);
    let mut time = 0;
    // Long enough for a full travel without a head speed.
    while time < 4_000 {
        check.check(&request, time);
        time += FRAME_MS;
    }
    let (frame, _) = check.check(&request, time);
    assert_eq!(frame.get(DIMMER), Some(255), "the head settles lit");
    (check, request, time + FRAME_MS)
}

/// A floor zone where the beam lands at tilt +60 (towards +x) of a head hanging at the origin.
fn plus_side(name: &str, rule: Rule) -> Zone {
    box_zone(name, (4.4, -0.8, 0.0), (6.0, 0.8, 0.5), rule)
}

#[test]
fn safety_move_across_dark_zone_is_dark_for_whole_move() {
    let (mut check, mut request, mut time) = settled(
        &moving_head("head"),
        vec![under("under", Rule::Dark)],
        -60.0,
    );
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let start = time;
    let mut lit_again = None;
    while time < start + 5_000 {
        let (frame, report) = check.check(&request, time);
        let tilt = axis(frame.slots(), TILT);
        if frame.get(DIMMER) == Some(255) {
            assert_eq!(tilt, dmx(60.0, 270.0), "lit only at the target");
            lit_again.get_or_insert(time);
        } else {
            assert!(lit_again.is_none(), "dark again after the light came back");
            let entry = report.entry(DIMMER).unwrap();
            assert!(matches!(entry.reason, Reason::DarkZone(0)), "{entry:?}");
        }
        time += FRAME_MS;
    }
    // 120 of 270 degrees of tilt within the default wait of 3 s, plus one update.
    let lit_after = lit_again.unwrap() - start;
    assert!(lit_after >= 3_000 * 120 / 270, "{lit_after}");
}

#[test]
fn safety_dark_value_goes_out_before_first_pan_or_tilt_change() {
    let (mut check, mut request, time) = settled(
        &moving_head("head"),
        vec![under("under", Rule::Dark)],
        -60.0,
    );
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let (frame, report) = check.check(&request, time);
    assert_eq!(frame.get(DIMMER), Some(0));
    assert_eq!(axis(frame.slots(), TILT), dmx(-60.0, 270.0), "tilt held");
    assert_eq!(report.entry(TILT).unwrap().reason, Reason::Moving);
    let (frame, _) = check.check(&request, time + FRAME_MS);
    assert_eq!(frame.get(DIMMER), Some(0));
    assert_eq!(
        axis(frame.slots(), TILT),
        dmx(60.0, 270.0),
        "moves in the next update"
    );
}

#[test]
fn safety_slow_dimmer_is_off_before_beam_arrives() {
    let profile = fast_head("slow-dimmer", 180.0, 90.0, 200);
    let (mut check, mut request, start) =
        settled(&profile, vec![under("under", Rule::Dark)], -60.0);
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let mut time = start;
    while time < start + 200 {
        let (frame, _) = check.check(&request, time);
        assert_eq!(frame.get(DIMMER), Some(0));
        assert_eq!(
            axis(frame.slots(), TILT),
            dmx(-60.0, 270.0),
            "held at {time}"
        );
        time += FRAME_MS;
    }
    let (frame, _) = check.check(&request, time);
    assert_eq!(axis(frame.slots(), TILT), dmx(60.0, 270.0));
    assert_eq!(frame.get(DIMMER), Some(0));
}

#[test]
fn safety_both_rule_keeps_out_and_darkens() {
    let (mut check, mut request, time) = settled(
        &moving_head("head"),
        vec![plus_side("both", Rule::Both)],
        0.0,
    );
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let (frame, report) = check.check(&request, time);
    let tilt = degrees(axis(frame.slots(), TILT), 270.0);
    assert!(tilt > 0.0 && tilt < 60.0, "stops before the zone: {tilt}");
    assert_eq!(report.entry(TILT).unwrap().reason, Reason::KeepOut(0));
}

#[test]
fn safety_overlapping_zones_apply_every_rule() {
    let zones = vec![
        box_zone("wide-dark", (-1.5, -1.5, 0.0), (1.5, 1.5, 0.5), Rule::Dark),
        plus_side("keep-out", Rule::KeepOut),
    ];
    let (mut check, mut request, mut time) = settled(&moving_head("head"), zones, -60.0);
    let keep_out = check.zone_index(&id("keep-out")).unwrap();
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let mut stop = None;
    for _ in 0..200 {
        let (frame, report) = check.check(&request, time);
        let tilt = degrees(axis(frame.slots(), TILT), 270.0);
        if tilt > -59.0 {
            // Moving across the dark zone toward the keep-out zone.
            assert!(tilt < 60.0, "never inside the keep-out zone: {tilt}");
            if report.entry(TILT).is_some() {
                assert_eq!(
                    report.entry(TILT).unwrap().reason,
                    Reason::KeepOut(keep_out)
                );
            }
            stop = Some(tilt);
        }
        time += FRAME_MS;
    }
    let stop = stop.unwrap();
    assert!(stop > 0.0 && stop < 60.0, "{stop}");
}

#[test]
fn safety_no_dimmer_or_shutter_turns_dark_zone_into_keep_out() {
    let profile = rgb_head("rgb");
    let fixture = hanging("fx", &profile, 1);
    let venue = venue(
        vec![profile.clone()],
        vec![fixture],
        vec![plus_side("dark", Rule::Dark)],
    );
    let mut check = SafetyCheck::new(&venue);
    let mut request = Request::new();
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(0.0, 270.0), 255);
    let mut time = 0;
    while time < 4_000 {
        check.check(&request, time);
        time += FRAME_MS;
    }
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let (frame, report) = check.check(&request, time);
    let tilt = degrees(axis(frame.slots(), TILT), 270.0);
    assert!(tilt < 60.0, "kept out: {tilt}");
    assert_eq!(report.entry(TILT).unwrap().reason, Reason::KeepOut(0));
}

#[test]
fn safety_no_way_out_goes_dark_before_moving() {
    let profile = moving_head("head");
    let fixture = hanging("fx", &profile, 1);
    let without = venue(
        vec![profile.clone()],
        vec![fixture.clone()],
        vec![aside("aside", Rule::Dark)],
    );
    let mut check = SafetyCheck::new(&without);
    let mut request = Request::new();
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(0.0, 270.0), 255);
    let mut time = 0;
    while time < 4_000 {
        check.check(&request, time);
        time += FRAME_MS;
    }
    // A keep-out zone appears under the lit head.
    let with = venue(
        vec![profile],
        vec![fixture],
        vec![under("under", Rule::KeepOut)],
    );
    check.update_venue(&with);
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let (frame, _) = check.check(&request, time);
    assert_eq!(frame.get(DIMMER), Some(0), "dark first");
    assert_eq!(axis(frame.slots(), TILT), dmx(0.0, 270.0), "not moved yet");
    let (frame, _) = check.check(&request, time + FRAME_MS);
    assert_eq!(frame.get(DIMMER), Some(0));
    assert_eq!(
        axis(frame.slots(), TILT),
        dmx(60.0, 270.0),
        "moves out in the dark"
    );
}

#[test]
fn safety_par_with_fixed_beam_in_zone_stays_dark() {
    let profile = par("par");
    let fixture = hanging("par", &profile, 1);
    for (zone, expected) in [
        (under("under", Rule::Dark), 0),
        (aside("aside", Rule::Dark), 255),
    ] {
        let venue = venue(vec![profile.clone()], vec![fixture.clone()], vec![zone]);
        let mut check = SafetyCheck::new(&venue);
        let mut request = Request::new();
        request.set(1, 255);
        for time in [0, 23, 46, 5_000] {
            let (frame, _) = check.check(&request, time);
            assert_eq!(frame.get(1), Some(expected), "at {time}");
        }
    }
}
