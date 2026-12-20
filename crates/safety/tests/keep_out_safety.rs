//! A move toward or across a keep-out zone stops at its edge (FR-010, FR-015).

#![cfg(test)]

mod common;

use aim::{PanTilt, ZoneHit, beam_hits_zone};
use common::*;
use safety::{Reason, Request, SafetyCheck};
use venue::{Profile, Rule, Zone};

/// Degrees per second of the test head on both axes; no dimmer response time.
const SPEED: f64 = 360.0;

fn head_profile() -> Profile {
    fast_head("head", SPEED, SPEED, 0)
}

/// A check with one hanging head at channel 1 and these zones, settled and lit at `start`.
fn settled_at(zones: Vec<Zone>, start: (f64, f64)) -> (SafetyCheck, Millis) {
    let profile = head_profile();
    let fixture = hanging("head", &profile, 1);
    let mut check = SafetyCheck::new(&venue(vec![profile], vec![fixture], zones));
    let mut request = Request::new();
    aim_request(
        &mut request,
        1,
        dmx(start.0, 540.0),
        dmx(start.1, 270.0),
        255,
    );
    let mut now = 0;
    for _ in 0..400 {
        check.check(&request, now);
        now += FRAME_MS;
    }
    let (frame, report) = check.check(&request, now);
    assert_eq!(frame.get(DIMMER), Some(255), "not settled: {report:?}");
    (check, now + FRAME_MS)
}

type Millis = safety::Millis;

/// The pan and tilt a frame sends for the head at channel 1.
fn sent(check: &mut SafetyCheck, pan: f64, tilt: f64, now: Millis) -> (PanTilt, Vec<Reason>) {
    let mut request = Request::new();
    aim_request(&mut request, 1, dmx(pan, 540.0), dmx(tilt, 270.0), 255);
    let (frame, report) = check.check(&request, now);
    let at = PanTilt {
        pan_deg: degrees(axis(frame.slots(), PAN), 540.0),
        tilt_deg: degrees(axis(frame.slots(), TILT), 270.0),
    };
    let reasons = [PAN, TILT]
        .iter()
        .filter_map(|&c| report.entry(c).map(|e| e.reason))
        .collect();
    (at, reasons)
}

/// True when the beam of the test head at this position reaches the zone.
fn reaches(zone: &Zone, at: PanTilt) -> bool {
    let profile = head_profile();
    let fixture = hanging("head", &profile, 1);
    let head = aim::Head::new(&fixture, &profile).unwrap();
    beam_hits_zone(&head.beam(at).unwrap(), &zone.shape) == ZoneHit::Hit
}

fn lerp(a: PanTilt, b: PanTilt, t: f64) -> PanTilt {
    PanTilt {
        pan_deg: a.pan_deg + (b.pan_deg - a.pan_deg) * t,
        tilt_deg: a.tilt_deg + (b.tilt_deg - a.tilt_deg) * t,
    }
}

/// Every beam on the line from `a` to `b`, sampled every 0.05 degree, misses the zone.
fn line_misses(zone: &Zone, a: PanTilt, b: PanTilt) -> bool {
    let length = (b.pan_deg - a.pan_deg).hypot(b.tilt_deg - a.tilt_deg);
    let samples = (length / 0.05).ceil().max(1.0) as u32;
    (0..=samples).all(|i| !reaches(zone, lerp(a, b, f64::from(i) / f64::from(samples))))
}

/// The angle along the line from `a` past `b` at which a beam first reaches the zone, sampled
/// every 0.05 degree up to `limit` degrees past `b`.
fn first_reach_past(zone: &Zone, a: PanTilt, b: PanTilt, limit: f64) -> Option<f64> {
    let length = (b.pan_deg - a.pan_deg).hypot(b.tilt_deg - a.tilt_deg);
    let unit = (
        (b.pan_deg - a.pan_deg) / length,
        (b.tilt_deg - a.tilt_deg) / length,
    );
    (1..=(limit / 0.05) as u32)
        .map(|i| f64::from(i) * 0.05)
        .find(|d| {
            reaches(
                zone,
                PanTilt {
                    pan_deg: b.pan_deg + unit.0 * d,
                    tilt_deg: b.tilt_deg + unit.1 * d,
                },
            )
        })
}

/// FR-010: a target inside a keep-out zone stops at its edge on the direct pan and tilt path:
/// every beam from the start to the stop point misses the zone, a beam a little further on
/// reaches it, and the report names the zone.
#[test]
fn safety_target_in_keep_out_stops_at_edge_on_direct_path() {
    let zone = under("keep-out", Rule::KeepOut);
    let start = (0.0, 60.0);
    let (mut check, now) = settled_at(vec![zone.clone()], start);
    let (stop, reasons) = sent(&mut check, 0.0, 0.0, now);
    let start = PanTilt {
        pan_deg: start.0,
        tilt_deg: start.1,
    };
    assert!(reasons.contains(&Reason::KeepOut(0)), "{reasons:?}");
    assert!(stop.tilt_deg < start.tilt_deg, "no move toward the zone");
    assert!(line_misses(&zone, start, stop));
    let gap = first_reach_past(&zone, start, stop, 5.0);
    assert!(
        gap.is_some_and(|g| g <= EDGE_GAP_DEG),
        "edge gap {gap:?} degrees"
    );
}

/// The furthest a stop point lies before the first beam that reaches the zone.
const EDGE_GAP_DEG: f64 = 0.5;

/// FR-010: a target behind a keep-out zone stops at the near edge: the move does not pass the
/// zone.
#[test]
fn safety_target_behind_keep_out_stops_at_edge() {
    let zone = under("keep-out", Rule::KeepOut);
    let start = PanTilt {
        pan_deg: 0.0,
        tilt_deg: -60.0,
    };
    let (mut check, now) = settled_at(vec![zone.clone()], (start.pan_deg, start.tilt_deg));
    let (stop, reasons) = sent(&mut check, 0.0, 60.0, now);
    assert!(reasons.contains(&Reason::KeepOut(0)), "{reasons:?}");
    assert!(
        stop.tilt_deg > start.tilt_deg && stop.tilt_deg < 0.0,
        "{stop:?}"
    );
    assert!(line_misses(&zone, start, stop));
    let gap = first_reach_past(&zone, start, stop, 5.0);
    assert!(
        gap.is_some_and(|g| g <= EDGE_GAP_DEG),
        "edge gap {gap:?} degrees"
    );
}

/// FR-015: a planted show whose direct moves cross a keep-out zone; the simulated head that
/// follows each frame at its own speed never reaches the zone.
#[test]
fn safety_wrong_route_is_stopped_or_dark() {
    let zone = under("keep-out", Rule::KeepOut);
    let profile = head_profile();
    let fixture = hanging("head", &profile, 1);
    let mut check = SafetyCheck::new(&venue(
        vec![profile.clone()],
        vec![fixture.clone()],
        vec![zone.clone()],
    ));
    let mut sim = SimHead::new(&fixture, &profile, (SPEED, SPEED), 0);
    // Each step crosses straight under the head or ends in the zone.
    let steps = [
        (0.0, -60.0),
        (0.0, 60.0),
        (90.0, 60.0),
        (-90.0, -60.0),
        (0.0, 0.0),
        (180.0, 45.0),
        (0.0, -45.0),
        (45.0, 2.0),
    ];
    let mut request = Request::new();
    let mut time = 0;
    let mut stopped = 0;
    for (pan, tilt) in steps {
        aim_request(&mut request, 1, dmx(pan, 540.0), dmx(tilt, 270.0), 255);
        for _ in 0..200 {
            let (frame, report) = check.check(&request, time);
            stopped += usize::from(
                report
                    .entries()
                    .iter()
                    .any(|e| matches!(e.reason, Reason::KeepOut(0))),
            );
            let slots = *frame.slots();
            sim.receive(&slots, time, 0);
            if time == 0 {
                sim.arrive();
            }
            for part in [0, FRAME_MS / 2, FRAME_MS] {
                sim.advance(time + part);
                assert!(
                    !sim.reaches(&zone),
                    "beam in the zone at {} ms: {:?}",
                    time + part,
                    sim.at
                );
            }
            time += FRAME_MS;
        }
    }
    assert!(stopped > 0, "no move was cut at the zone");
}

/// FR-014: a head that hangs inside a keep-out zone has no position that keeps its beam out; it
/// stays dark with the zone named, whatever it is asked (owner, 2026-12-09).
#[test]
fn safety_head_inside_keep_out_zone_stays_dark() {
    let profile = head_profile();
    let fixture = hanging("head", &profile, 1);
    let around = box_zone("around", (-0.5, -0.5, 2.5), (0.5, 0.5, 3.5), Rule::KeepOut);
    let mut check = SafetyCheck::new(&venue(vec![profile], vec![fixture], vec![around]));
    let mut request = Request::new();
    for frame in 0..400u64 {
        let pan = (frame as f64 * 3.0) % 360.0 - 180.0;
        let tilt = (frame as f64 * 2.0) % 240.0 - 120.0;
        aim_request(&mut request, 1, dmx(pan, 540.0), dmx(tilt, 270.0), 255);
        let (frame_out, report) = check.check(&request, frame * FRAME_MS);
        assert_eq!(frame_out.get(DIMMER), Some(0), "frame {frame}");
        let reason = report.entry(DIMMER).map(|e| e.reason);
        assert!(
            matches!(reason, Some(Reason::NoWayOut(0) | Reason::PositionUnknown)),
            "frame {frame}: {reason:?}"
        );
    }
}
