//! Beams stay out of zones (FR-005 to FR-009, FR-011, FR-013, FR-014, SC-001), on simulated
//! heads with lag.
#![cfg(test)]

mod common;

use aim::PanTilt;
use common::*;
use proptest::prelude::*;
use safety::{Millis, Reason, Request, SafetyCheck};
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
    /// Where the head stands at start-up, as a share of each axis range; the check does not know
    /// it.
    start: (f64, f64),
    /// How late each frame reaches the head, in turn: 0 to one update.
    late: Vec<Millis>,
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
        (0.0..=1.0, 0.0..=1.0),
        prop::collection::vec(0..=FRAME_MS, 1..16),
    )
        .prop_map(
            |(
                (at, ypr),
                speeds,
                response_ms,
                faster,
                response_share,
                zones,
                steps,
                start,
                late,
            )| Show {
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
                start,
                late,
            },
        )
}

/// Runs a show from start-up and calls `look` at every time it looks at the head, with the
/// zones and whether the head's path is known to the check.
///
/// The head starts at a position the check does not know, and every frame is judged. Until the
/// head first stands at a position a frame sent, its path is unknown, so it must be dark
/// (FR-012); from there on every move is known and judged against keep-out zones too.
fn run(show: &Show, mut look: impl FnMut(&SimHead, &[Zone], bool)) {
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
    let share = |limits: Option<(f64, f64)>, share: f64| {
        limits.map_or(0.0, |(low, high)| low + (high - low) * share)
    };
    let head = &run.sim.head;
    let start = PanTilt {
        pan_deg: share(head.pan_limits_deg(), show.start.0),
        tilt_deg: share(head.tilt_limits_deg(), show.start.1),
    };
    run.sim.place(start);
    let mut request = Request::new();
    let mut known = false;
    let mut late = show.late.iter().copied().cycle();
    for &(pan, tilt, dimmer, frames) in &show.steps {
        aim_request(&mut request, 1, pan, tilt, dimmer);
        for _ in 0..frames {
            let late = late.next().unwrap_or(0);
            run.frame(&request, late, |sim, time| {
                if !known {
                    known = sim.received > 0 && !sim.moving();
                    assert!(
                        known || !sim.lit,
                        "lit at {time} ms before the head reached a sent position"
                    );
                }
                look(sim, &zones, known);
            });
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
        run(&show, |sim, zones, _| {
            if sim.lit {
                for zone in zones {
                    if dark_rule(zone.rule()) {
                        assert!(!sim.reaches(zone), "lit beam in dark zone {} at {:?}", zone.id, sim.at);
                    }
                }
            }
        });
    }

    /// SC-001: no frame sends a position that brings a beam inside a keep-out zone, lit or dark,
    /// from the moment the head's path is known; until then the head is dark (see `run`).
    #[test]
    fn safety_no_position_in_keep_out_zone(show in show()) {
        prop_assume!(!head_in_a_zone(&show));
        run(&show, |sim, zones, known| {
            if !known {
                return;
            }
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
    // The dark frame can reach the head one update late, and without a dimmer response time the
    // light is dark within one more update.
    let (frame, _) = check.check(&request, time + FRAME_MS);
    assert_eq!(frame.get(DIMMER), Some(0));
    assert_eq!(
        axis(frame.slots(), TILT),
        dmx(-60.0, 270.0),
        "held for the late dark frame"
    );
    let (frame, _) = check.check(&request, time + 2 * FRAME_MS);
    assert_eq!(frame.get(DIMMER), Some(0));
    assert_eq!(
        axis(frame.slots(), TILT),
        dmx(60.0, 270.0),
        "moves after two updates"
    );
}

#[test]
fn safety_slow_dimmer_is_off_before_beam_arrives() {
    let profile = fast_head("slow-dimmer", 180.0, 90.0, 200);
    let (mut check, mut request, start) =
        settled(&profile, vec![under("under", Rule::Dark)], -60.0);
    aim_request(&mut request, 1, dmx(0.0, 540.0), dmx(60.0, 270.0), 255);
    let mut time = start;
    // The response time of 200 ms counts from the dark frame's latest arrival, one update late.
    while time < start + FRAME_MS + 200 {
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
        dmx(0.0, 270.0),
        "held for the late dark frame"
    );
    let (frame, _) = check.check(&request, time + 2 * FRAME_MS);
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

/// The case the dark-zone property found (owner, 2026-12-10): the dark frame before a move across
/// a dark zone reaches the head 11 ms late, the move frame on time; the light is off before the
/// beam can reach the zone.
#[test]
fn safety_late_dark_frame_keeps_beam_out_of_dark_zone() {
    let show = Show {
        at: (1.189_188_755_547, 0.503_026_922_208, 3.229_359_345_646),
        ypr: (54.686_969_979_648, 37.167_580_206_037, -2.340_223_992_12),
        speeds: None,
        response_ms: None,
        faster: 2.334_864_131_877,
        response_share: 0.765_772_343_899,
        zones: vec![
            (
                (0.0, 0.0, 0.0),
                (0.3, 0.423_894_611_818, 1.807_201_069_765),
                Rule::KeepOut,
            ),
            (
                (2.083_569_885_202, 4.477_265_685_186, 1.818_042_149_674),
                (3.924_856_468_893, 4.777_265_685_186, 2.118_042_149_674),
                Rule::Dark,
            ),
        ],
        steps: vec![
            (11272, 8658, 255, 32),
            (0, 0, 255, 42),
            (0, 0, 255, 41),
            (28355, 25741, 255, 52),
            (52934, 49014, 255, 51),
            (52928, 0, 255, 2),
        ],
        start: (0.0, 0.0),
        late: vec![0, 11, 0, 0, 0, 0, 0],
    };
    run(&show, |sim, zones, _| {
        if sim.lit {
            for zone in zones.iter().filter(|zone| dark_rule(zone.rule())) {
                assert!(
                    !sim.reaches(zone),
                    "lit beam in dark zone at {} ms",
                    sim.time
                );
            }
        }
    });
}
