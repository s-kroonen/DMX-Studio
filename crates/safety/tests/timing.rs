//! Time per frame of the check (SC-005). Ignored by default: run on the venue laptop with
//! `cargo test -p safety --release --test timing -- --ignored --nocapture`.

#![cfg(test)]

mod common;

use std::time::{Duration, Instant};

use common::*;
use safety::{Request, SafetyCheck};
use venue::Rule;

/// 50 moving heads in a 10 by 5 grid and 50 zones; the heads move every frame.
#[test]
#[ignore = "timing, run by hand on the venue laptop"]
fn check_timing() {
    let profile = fast_head("head", 360.0, 180.0, 50);
    let fixtures: Vec<_> = (0..50u16)
        .map(|i| {
            let x = f64::from(i % 10) - 4.5;
            let y = f64::from(i / 10) * 2.0 - 4.0;
            placed(
                &format!("head-{i:02}"),
                &profile,
                1 + i * 7,
                (x, y, 4.0),
                (0.0, 180.0, 0.0),
            )
        })
        .collect();
    let rules = [Rule::Dark, Rule::KeepOut, Rule::Both];
    let zones: Vec<_> = (0..50u16)
        .map(|i| {
            let x = f64::from(i % 10) * 1.6 - 8.0;
            let y = f64::from(i / 10) * 3.0 - 7.5;
            box_zone(
                &format!("zone-{i:02}"),
                (x, y, 0.0),
                (x + 0.6, y + 0.6, 1.0),
                rules[usize::from(i) % 3],
            )
        })
        .collect();
    let mut check = SafetyCheck::new(&venue(vec![profile], fixtures, zones));
    let mut request = Request::new();
    let frames = 2_000u64;
    // The first 200 frames (4.6 s) hold the start-up, where every position is unknown for about
    // 3 s; the show runs after.
    let start_up = 200u64;
    let mut worst = [Duration::ZERO; 2];
    let mut total = [Duration::ZERO; 2];
    for frame in 0..frames {
        let phase = frame as f64 / 60.0;
        for i in 0..50u16 {
            let pan = 90.0 * (phase + f64::from(i)).sin();
            let tilt = 60.0 * (phase * 0.7 + f64::from(i)).cos();
            aim_request(
                &mut request,
                1 + i * 7,
                dmx(pan, 540.0),
                dmx(tilt, 270.0),
                255,
            );
        }
        let start = Instant::now();
        let _ = check.check(&request, frame * FRAME_MS);
        let spent = start.elapsed();
        let part = usize::from(frame >= start_up);
        worst[part] = worst[part].max(spent);
        total[part] += spent;
    }
    let mean = |part: usize, count: u64| total[part] / u32::try_from(count).unwrap_or(1);
    println!(
        "check_timing: start-up mean {:?}, worst {:?}; show mean {:?}, worst {:?} per frame (limit 5 ms, target 2 to 3 ms)",
        mean(0, start_up),
        worst[0],
        mean(1, frames - start_up),
        worst[1]
    );
}
