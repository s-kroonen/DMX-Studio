//! The zone test never misses a hit that a dense sample of rays through the cone finds
//! (SC-003, FR-008; spec US3 scenario 3).
#![cfg(test)]

mod common;

use aim::{Beam, Vec3, ZoneHit, beam_hits_zone};
use common::{dir, v};
use proptest::prelude::*;
use venue::{Point2, Point3, Shape};

/// Rays reach this far; every zone lies within the 20 m room.
const FAR_M: f64 = 1000.0;

fn beam() -> impl Strategy<Value = Beam> {
    (common::position(), -180.0..180.0, -90.0..=90.0, 0.0..=135.0).prop_map(
        |((x, y, z), a, e, h): (_, f64, f64, f64)| Beam {
            start: v(x, y, z),
            direction: dir(a, e),
            half_angle_deg: h,
        },
    )
}

fn zone() -> impl Strategy<Value = Shape> {
    let corner = (common::position(), (0.05..5.0, 0.05..5.0, 0.05..5.0));
    let boxes = corner.prop_map(|((x, y, z), (w, d, h))| Shape::Box {
        min: Point3 { x, y, z },
        max: Point3 {
            x: x + w,
            y: y + d,
            z: z + h,
        },
    });
    // A star-shaped outline: a simple polygon, often not convex.
    let prisms = (
        common::position(),
        prop::collection::vec((0.0..1.0, 0.2..3.0), 3..9),
        0.05..5.0,
    )
        .prop_map(
            |((x, y, z), mut spokes, height): (_, Vec<(f64, f64)>, f64)| {
                spokes.sort_by(|a, b| a.0.total_cmp(&b.0));
                let floor = spokes
                    .iter()
                    .enumerate()
                    .map(|(i, &(_, r))| {
                        // Spread the spokes over the full turn so the outline never folds over.
                        let angle = std::f64::consts::TAU * (i as f64 + 0.5) / spokes.len() as f64;
                        Point2 {
                            x: x + r * angle.cos(),
                            y: y + r * angle.sin(),
                        }
                    })
                    .collect();
                Shape::Prism {
                    floor,
                    z_min: z,
                    z_max: z + height,
                }
            },
        );
    prop_oneof![boxes, prisms]
}

/// Rays through the cone: the centre line and rings out to the edge.
fn rays(beam: &Beam) -> impl Iterator<Item = Vec3> + '_ {
    let axis = beam.direction;
    let helper = if axis.x.abs() < 0.9 {
        v(1.0, 0.0, 0.0)
    } else {
        v(0.0, 1.0, 0.0)
    };
    let u = axis.cross(helper).normalised().unwrap();
    let w = axis.cross(u);
    let rings = 12;
    let spokes = 48;
    (0..=rings).flat_map(move |i| {
        let theta = (beam.half_angle_deg * f64::from(i) / f64::from(rings)).to_radians();
        (0..spokes).map(move |j| {
            let phi = std::f64::consts::TAU * f64::from(j) / f64::from(spokes);
            axis * theta.cos() + (u * phi.cos() + w * phi.sin()) * theta.sin()
        })
    })
}

/// The part `t0..t1` of the ray within the slab `lo..hi` along one axis, or `None`.
fn slab(origin: f64, d: f64, lo: f64, hi: f64, (t0, t1): (f64, f64)) -> Option<(f64, f64)> {
    if d == 0.0 {
        return (lo..=hi).contains(&origin).then_some((t0, t1));
    }
    let (a, b) = ((lo - origin) / d, (hi - origin) / d);
    let (a, b) = (a.min(b), a.max(b));
    let (t0, t1) = (t0.max(a), t1.min(b));
    (t0 <= t1).then_some((t0, t1))
}

fn inside(p: Point2, outline: &[Point2]) -> bool {
    let mut inside = false;
    let mut j = outline.len() - 1;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[j];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn crosses(p: Point2, q: Point2, a: Point2, b: Point2) -> bool {
    let side =
        |o: Point2, s: Point2, t: Point2| (s.x - o.x) * (t.y - o.y) - (s.y - o.y) * (t.x - o.x);
    let (d1, d2) = (side(a, b, p), side(a, b, q));
    let (d3, d4) = (side(p, q, a), side(p, q, b));
    d1 * d2 <= 0.0 && d3 * d4 <= 0.0
}

fn ray_enters(start: Vec3, d: Vec3, shape: &Shape) -> bool {
    match shape {
        Shape::Box { min, max } => slab(start.x, d.x, min.x, max.x, (0.0, FAR_M))
            .and_then(|t| slab(start.y, d.y, min.y, max.y, t))
            .and_then(|t| slab(start.z, d.z, min.z, max.z, t))
            .is_some(),
        Shape::Prism {
            floor,
            z_min,
            z_max,
        } => {
            let Some((t0, t1)) = slab(start.z, d.z, *z_min, *z_max, (0.0, FAR_M)) else {
                return false;
            };
            let at = |t: f64| Point2 {
                x: start.x + d.x * t,
                y: start.y + d.y * t,
            };
            let (p, q) = (at(t0), at(t1));
            if inside(p, floor) || inside(q, floor) {
                return true;
            }
            let mut j = floor.len() - 1;
            for (i, a) in floor.iter().enumerate() {
                if crosses(p, q, *a, floor[j]) {
                    return true;
                }
                j = i;
            }
            false
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn safety_no_missed_hit_against_ray_sample(beam in beam(), zone in zone()) {
        let sampled_hit = rays(&beam).any(|d| ray_enters(beam.start, d, &zone));
        if sampled_hit {
            prop_assert_eq!(beam_hits_zone(&beam, &zone), ZoneHit::Hit);
        }
    }
}

#[test]
fn safety_the_ray_sample_finds_hits_and_misses() {
    // The sample itself must be able to tell both apart, or the property above proves nothing.
    let b = Beam {
        start: v(0.0, 0.0, 0.0),
        direction: v(1.0, 0.0, 0.0),
        half_angle_deg: 10.0,
    };
    let ahead = Shape::Box {
        min: Point3 {
            x: 5.0,
            y: -0.5,
            z: -0.5,
        },
        max: Point3 {
            x: 6.0,
            y: 0.5,
            z: 0.5,
        },
    };
    let behind = Shape::Box {
        min: Point3 {
            x: -6.0,
            y: -0.5,
            z: -0.5,
        },
        max: Point3 {
            x: -5.0,
            y: 0.5,
            z: 0.5,
        },
    };
    assert!(rays(&b).any(|d| ray_enters(b.start, d, &ahead)));
    assert!(!rays(&b).any(|d| ray_enters(b.start, d, &behind)));
    assert_eq!(beam_hits_zone(&b, &behind), ZoneHit::Miss);
}
