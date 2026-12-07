//! 50 heads and 50 zones: an aim and a zone test for every pair under 1 ms, as the median of 11
//! passes after a warm-up (SC-005). Run in
//! release mode: `cargo test -p aim --release --locked -- --ignored aim_timing --nocapture`.
#![cfg(test)]

mod common;

use std::time::Instant;

use aim::{Head, ZoneHit, beam_hits_zone};
use common::{fixture, moving_head, pt, v};
use venue::{Point2, Point3, Shape};

/// A fixed sequence of numbers in 0..1, so every run times the same work.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

#[test]
#[ignore = "timing: run in release mode on the venue laptop"]
fn aim_timing() {
    let mut n = Numbers(13);
    let profile = moving_head(true);
    let heads: Vec<Head> = (0..50)
        .map(|_| {
            let at = (n.within(-9.0, 9.0), n.within(-9.0, 9.0), n.within(2.0, 4.0));
            let ypr = (n.within(-180.0, 180.0), 180.0, 0.0);
            Head::new(&fixture(&profile, at, ypr), &profile).unwrap()
        })
        .collect();
    let zones: Vec<(Shape, aim::Vec3)> = (0..50)
        .map(|i| {
            let (x, y, z) = (n.within(-9.0, 8.0), n.within(-9.0, 8.0), n.within(0.0, 1.5));
            let centre = v(x + 0.5, y + 0.5, z + 0.5);
            let shape = if i % 2 == 0 {
                Shape::Box {
                    min: Point3 { x, y, z },
                    max: Point3 {
                        x: x + 1.0,
                        y: y + 1.0,
                        z: z + 1.0,
                    },
                }
            } else {
                Shape::Prism {
                    floor: vec![
                        Point2 { x, y },
                        Point2 { x: x + 1.0, y },
                        Point2 {
                            x: x + 0.5,
                            y: y + 0.4,
                        },
                        Point2 {
                            x: x + 1.0,
                            y: y + 1.0,
                        },
                        Point2 { x, y: y + 1.0 },
                    ],
                    z_min: z,
                    z_max: z + 1.0,
                }
            };
            (shape, centre)
        })
        .collect();
    // Every head aims at every zone, and its current beam (aimed at a floor point) meets every
    // zone: the work of one frame of the safety check and more.
    let beams: Vec<aim::Beam> = heads
        .iter()
        .map(|head| {
            let floor = v(n.within(-9.0, 9.0), n.within(-9.0, 9.0), 0.0);
            let aim = head.aim_at(floor, pt(0.0, 0.0)).unwrap();
            head.beam(aim.pan_tilt).unwrap()
        })
        .collect();
    // One pass: every head aims at every zone, every current beam meets every zone.
    let pass = || {
        let (mut aimed, mut hits) = (0, 0);
        let start = Instant::now();
        for (head, beam) in heads.iter().zip(&beams) {
            for (shape, centre) in &zones {
                if std::hint::black_box(head.aim_at(*centre, pt(0.0, 0.0))).is_ok() {
                    aimed += 1;
                }
                if std::hint::black_box(beam_hits_zone(beam, shape)) == ZoneHit::Hit {
                    hits += 1;
                }
            }
        }
        (start.elapsed(), aimed, hits)
    };
    // A warm-up pass, then the median of 11.
    pass();
    let mut times: Vec<_> = (0..11).map(|_| pass()).collect();
    times.sort_by_key(|t| t.0);
    let (median, aimed, hits) = times[5];
    println!(
        "aim_timing: 50 heads x 50 zones, median of 11 passes {median:?} (fastest {:?}, slowest {:?}): {aimed} aims, {hits} zone hits",
        times[0].0, times[10].0
    );
    assert_eq!(aimed, 2500, "every zone centre is in reach");
    assert!(median.as_micros() < 1000, "{median:?}");
}
