//! The check allocates nothing per frame (AGENTS.md section 7, timing; research R-12). The
//! counting allocator of `allocation-counter` replaces the global allocator in this test binary
//! only.

#![cfg(test)]

mod common;

use common::*;
use safety::{Origin, Request, SafetyCheck, Scope, Stage, Trigger};
use venue::Rule;

#[test]
fn check_blackout_release_and_protection_switch_allocate_nothing() {
    let head = fast_head("head", 180.0, 90.0, 40);
    let slow = moving_head("slow");
    let lamp = par("lamp");
    let fixtures = vec![
        hanging("a", &head, 1),
        placed("b", &head, 11, (2.0, 0.0, 3.0), (0.0, 180.0, 0.0)),
        placed("c", &slow, 21, (-2.0, 1.0, 3.5), (30.0, 180.0, 0.0)),
        placed("d", &lamp, 31, (0.0, 2.0, 3.0), (0.0, 180.0, 0.0)),
    ];
    let zones = vec![
        under("under", Rule::Dark),
        aside("aside", Rule::KeepOut),
        box_zone("back", (-3.0, 2.0, 0.0), (-1.0, 4.0, 1.0), Rule::Both),
    ];
    let mut check = SafetyCheck::new(&venue(vec![head, slow, lamp], fixtures, zones));
    let mut request = Request::new();
    let info = allocation_counter::measure(|| {
        for frame in 0..1_000u64 {
            let phase = frame as f64 / 40.0;
            for (i, first) in [1u16, 11, 21].into_iter().enumerate() {
                let offset = i as f64;
                let pan = 120.0 * (phase + offset).sin();
                let tilt = 80.0 * (phase * 0.6 + offset).cos();
                aim_request(&mut request, first, dmx(pan, 540.0), dmx(tilt, 270.0), 255);
                request.set(first + PROGRAM - 1, (frame % 60) as u8);
                request.set(first + RESET - 1, if frame % 300 == 7 { 220 } else { 0 });
            }
            request.set(31, 255);
            let now = frame * FRAME_MS;
            let _ = check.check(&request, now);
            if frame % 200 == 100 {
                let stage = if frame % 400 == 100 {
                    Stage::Normal
                } else {
                    Stage::Hard
                };
                let _ = check.blackout(stage, Trigger::Operator, now);
            }
            if frame % 200 == 150 {
                check.release();
            }
            if frame % 250 == 50 {
                let switched = check.set_zone_protection(Scope::Venue, false, Origin::Host);
                assert!(switched.is_ok(), "protection off refused");
            }
            if frame % 250 == 80 {
                let switched = check.set_zone_protection(Scope::Venue, true, Origin::Host);
                assert!(switched.is_ok(), "protection on refused");
            }
        }
    });
    assert_eq!(info.count_total, 0, "{info:?}");
}
