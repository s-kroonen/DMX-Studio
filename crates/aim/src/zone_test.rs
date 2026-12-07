//! Whether the cone of a beam can reach a zone; a case the test cannot decide is a hit
//! (research R-5, FR-008).

use venue::{Point2, Shape};

use crate::beam::Beam;
use crate::vec3::Vec3;

/// The answer of the zone test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneHit {
    /// The cone reaches the zone, or the test cannot rule it out.
    Hit,
    /// The cone certainly misses the zone.
    Miss,
}

/// Cells split to this depth at most; a cell still undecided there counts as a hit.
const MAX_DEPTH: u8 = 8;
/// A depth-first walk holds at most 7 siblings per level plus the cell in hand.
const STACK: usize = 7 * MAX_DEPTH as usize + 8;
/// Room for rounding in a cosine; it widens the cone for "out" and narrows it for "in".
const COS_SLACK: f64 = 1e-12;

#[derive(Debug, Clone, Copy)]
struct Cell {
    min: Vec3,
    max: Vec3,
    depth: u8,
}

/// Tests the cone of `beam` (apex at the head, half-angle with margin, no end) against a box or
/// prism zone. "Miss" only when every point of the zone is certainly outside the cone; invalid
/// numbers and undecided cases give "Hit". No allocation.
pub fn beam_hits_zone(beam: &Beam, shape: &Shape) -> ZoneHit {
    let h = beam.half_angle_deg;
    let apex = beam.start;
    let Some(axis) = beam.direction.normalised() else {
        return ZoneHit::Hit;
    };
    if !(apex.is_finite() && h.is_finite() && h >= 0.0) || h >= 180.0 {
        return ZoneHit::Hit;
    }
    let (min, max, outline) = match shape {
        Shape::Box { min, max } => (Vec3::from_point(*min), Vec3::from_point(*max), None),
        Shape::Prism {
            floor,
            z_min,
            z_max,
        } => {
            if floor.len() < 3 {
                return ZoneHit::Hit;
            }
            let mut lo = Vec3::new(f64::INFINITY, f64::INFINITY, *z_min);
            let mut hi = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, *z_max);
            for p in floor {
                lo.x = lo.x.min(p.x);
                lo.y = lo.y.min(p.y);
                hi.x = hi.x.max(p.x);
                hi.y = hi.y.max(p.y);
            }
            (lo, hi, Some(floor.as_slice()))
        }
    };
    if !(min.is_finite() && max.is_finite()) || min.x > max.x || min.y > max.y || min.z > max.z {
        return ZoneHit::Hit;
    }
    let apex_in_box = (min.x..=max.x).contains(&apex.x)
        && (min.y..=max.y).contains(&apex.y)
        && (min.z..=max.z).contains(&apex.z);
    if apex_in_box && outline.is_none_or(|o| point_in_polygon(apex.x, apex.y, o)) {
        return ZoneHit::Hit;
    }
    let cone = Cone::new(apex, axis, h);
    let mut stack = [Cell { min, max, depth: 0 }; STACK];
    let mut len = 1;
    while len > 0 {
        len -= 1;
        let cell = stack[len];
        if let Some(o) = outline
            && !rect_touches_polygon(cell.min, cell.max, o)
        {
            continue;
        }
        if cone.surely_misses(cell) {
            continue;
        }
        let mid = (cell.min + cell.max) * 0.5;
        // A zone point inside the cone is a certain hit, for a cone of any width.
        if cone.holds(mid) && outline.is_none_or(|o| point_in_polygon(mid.x, mid.y, o)) {
            return ZoneHit::Hit;
        }
        // Only a cone under 90 degrees is convex; then a cell with every corner inside lies
        // inside, and the zone part in the cell is lit (research R-5).
        if h < 90.0 && cone.holds_corners(cell) {
            return ZoneHit::Hit;
        }
        if cell.depth >= MAX_DEPTH || len + 8 > STACK {
            return ZoneHit::Hit;
        }
        // The child nearest the centre line goes on top, so a hit is found early.
        let first = len;
        for i in 0..8 {
            let pick = |bit: usize, lo: f64, m: f64, hi: f64| {
                if i & bit == 0 { (lo, m) } else { (m, hi) }
            };
            let (x0, x1) = pick(1, cell.min.x, mid.x, cell.max.x);
            let (y0, y1) = pick(2, cell.min.y, mid.y, cell.max.y);
            let (z0, z1) = pick(4, cell.min.z, mid.z, cell.max.z);
            let child = Cell {
                min: Vec3::new(x0, y0, z0),
                max: Vec3::new(x1, y1, z1),
                depth: cell.depth + 1,
            };
            let closeness = cone.closeness(child);
            let mut at = len;
            while at > first && cone.closeness(stack[at - 1]) > closeness {
                stack[at] = stack[at - 1];
                at -= 1;
            }
            stack[at] = child;
            len += 1;
        }
    }
    ZoneHit::Miss
}

/// The cone, with the sine and cosine of its half-angle, so a cell needs no inverse trigonometry.
struct Cone {
    apex: Vec3,
    axis: Vec3,
    cos_h: f64,
    sin_h: f64,
}

impl Cone {
    fn new(apex: Vec3, axis: Vec3, h_deg: f64) -> Self {
        let (sin_h, cos_h) = h_deg.to_radians().sin_cos();
        Self {
            apex,
            axis,
            cos_h,
            sin_h,
        }
    }

    /// True when the sphere around the cell lies wholly outside the cone: the angle to its
    /// centre exceeds the half-angle plus the angular radius `s` of the sphere. A sphere that
    /// holds the apex is never outside.
    fn surely_misses(&self, cell: Cell) -> bool {
        let centre = (cell.min + cell.max) * 0.5;
        let radius = (cell.max - cell.min).length() * 0.5;
        let w = centre - self.apex;
        let distance = w.length();
        if distance <= radius {
            return false;
        }
        let sin_s = radius / distance;
        let cos_s = (1.0 - sin_s * sin_s).sqrt();
        // cos and sin of h + s.
        let cos_sum = self.cos_h * cos_s - self.sin_h * sin_s;
        let sin_sum = self.sin_h * cos_s + self.cos_h * sin_s;
        if sin_sum <= 0.0 && cos_sum < 0.0 {
            // h + s reaches 180 degrees: every direction is within reach.
            return false;
        }
        self.axis.dot(w) < distance * (cos_sum - COS_SLACK)
    }

    /// The cosine of the angle between the centre line and the centre of the cell.
    fn closeness(&self, cell: Cell) -> f64 {
        let w = (cell.min + cell.max) * 0.5 - self.apex;
        let distance = w.length();
        if distance == 0.0 {
            1.0
        } else {
            self.axis.dot(w) / distance
        }
    }

    /// True when the point lies inside the cone, with room for rounding.
    fn holds(&self, point: Vec3) -> bool {
        let w = point - self.apex;
        let distance = w.length();
        distance == 0.0 || self.axis.dot(w) >= distance * (self.cos_h + COS_SLACK)
    }

    /// True when all eight corners of the cell lie inside the cone.
    fn holds_corners(&self, cell: Cell) -> bool {
        (0..8).all(|i| {
            self.holds(Vec3::new(
                if i & 1 == 0 { cell.min.x } else { cell.max.x },
                if i & 2 == 0 { cell.min.y } else { cell.max.y },
                if i & 4 == 0 { cell.min.z } else { cell.max.z },
            ))
        })
    }
}

/// Even-odd test of a point against a closed outline.
fn point_in_polygon(x: f64, y: f64, outline: &[Point2]) -> bool {
    let mut inside = false;
    let mut j = outline.len() - 1;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[j];
        if (a.y > y) != (b.y > y) && x < (b.x - a.x) * (y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// True when the rectangle `min..max` (in `x` and `y`) and the area of the outline share a
/// point: an edge crosses or touches the rectangle, or the rectangle lies inside the outline.
fn rect_touches_polygon(min: Vec3, max: Vec3, outline: &[Point2]) -> bool {
    let mut j = outline.len() - 1;
    for (i, a) in outline.iter().enumerate() {
        if segment_touches_rect(*a, outline[j], min, max) {
            return true;
        }
        j = i;
    }
    point_in_polygon(min.x, min.y, outline)
}

/// Liang–Barsky clip of the segment `a`–`b` against the rectangle.
fn segment_touches_rect(a: Point2, b: Point2, min: Vec3, max: Vec3) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, q) in [
        (-dx, a.x - min.x),
        (dx, max.x - a.x),
        (-dy, a.y - min.y),
        (dy, max.y - a.y),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return false;
                }
                t0 = t0.max(r);
            } else {
                if r < t0 {
                    return false;
                }
                t1 = t1.min(r);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use venue::Point3;

    fn beam(start: Vec3, direction: Vec3, half_angle_deg: f64) -> Beam {
        Beam {
            start,
            direction,
            half_angle_deg,
        }
    }

    fn cube(min: (f64, f64, f64), max: (f64, f64, f64)) -> Shape {
        Shape::Box {
            min: Point3 {
                x: min.0,
                y: min.1,
                z: min.2,
            },
            max: Point3 {
                x: max.0,
                y: max.1,
                z: max.2,
            },
        }
    }

    fn prism(points: &[(f64, f64)], z_min: f64, z_max: f64) -> Shape {
        Shape::Prism {
            floor: points.iter().map(|&(x, y)| Point2 { x, y }).collect(),
            z_min,
            z_max,
        }
    }

    const ORIGIN: Vec3 = Vec3::new(0.0, 0.0, 0.0);
    const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);

    #[test]
    fn safety_margin_reaches_a_zone_the_centre_line_misses() {
        // Nearest point (10, 1.2, 0) is 6.8 degrees off the centre line.
        let zone = cube((9.0, 1.2, -0.5), (10.0, 2.0, 0.5));
        assert_eq!(beam_hits_zone(&beam(ORIGIN, X, 5.0), &zone), ZoneHit::Miss);
        assert_eq!(beam_hits_zone(&beam(ORIGIN, X, 10.0), &zone), ZoneHit::Hit);
    }

    #[test]
    fn safety_a_clear_miss_is_a_miss() {
        let behind = cube((-6.0, -1.0, -1.0), (-4.0, 1.0, 1.0));
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, X, 30.0), &behind),
            ZoneHit::Miss
        );
        let aside = cube((1.0, 5.0, -1.0), (2.0, 6.0, 1.0));
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, X, 30.0), &aside),
            ZoneHit::Miss
        );
    }

    #[test]
    fn safety_a_beam_that_starts_inside_the_zone_is_a_hit() {
        let around = cube((-1.0, -1.0, -1.0), (1.0, 1.0, 1.0));
        assert_eq!(beam_hits_zone(&beam(ORIGIN, X, 1.0), &around), ZoneHit::Hit);
        let square = prism(
            &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
            -1.0,
            1.0,
        );
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, -X, 1.0), &square),
            ZoneHit::Hit
        );
    }

    #[test]
    fn safety_a_beam_entering_a_prism_through_a_side_is_a_hit() {
        let block = prism(
            &[(4.0, -1.0), (6.0, -1.0), (6.0, 1.0), (4.0, 1.0)],
            2.0,
            3.0,
        );
        let towards = Vec3::new(5.0, 0.0, 2.5);
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, towards, 2.0), &block),
            ZoneHit::Hit
        );
    }

    #[test]
    fn safety_a_beam_through_the_notch_of_a_prism_is_a_miss() {
        // A U-shaped outline: the notch x 0..4, y −1..1 is outside the zone.
        let u = prism(
            &[
                (0.0, -3.0),
                (6.0, -3.0),
                (6.0, 3.0),
                (0.0, 3.0),
                (0.0, 1.0),
                (4.0, 1.0),
                (4.0, -1.0),
                (0.0, -1.0),
            ],
            0.0,
            1.0,
        );
        let down = Vec3::new(0.0, 0.0, -1.0);
        let above_notch = Vec3::new(2.0, 0.0, 5.0);
        assert_eq!(
            beam_hits_zone(&beam(above_notch, down, 3.0), &u),
            ZoneHit::Miss
        );
        let above_arm = Vec3::new(2.0, 2.0, 5.0);
        assert_eq!(
            beam_hits_zone(&beam(above_arm, down, 3.0), &u),
            ZoneHit::Hit
        );
    }

    #[test]
    fn safety_a_wide_cone_never_takes_the_inside_shortcut() {
        // Half-angle 100 around +z: only the cone of 80 degrees around −z is dark. The thin
        // cross lies inside that dark cone, though every corner of its bounding box is lit.
        let arm = 4.5;
        let w = 0.1;
        let cross = prism(
            &[
                (-arm, -w),
                (-w, -w),
                (-w, -arm),
                (w, -arm),
                (w, -w),
                (arm, -w),
                (arm, w),
                (w, w),
                (w, arm),
                (-w, arm),
                (-w, w),
                (-arm, w),
            ],
            -1.0,
            -0.9,
        );
        let up = Vec3::new(0.0, 0.0, 1.0);
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, up, 100.0), &cross),
            ZoneHit::Miss
        );
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, up, 103.0), &cross),
            ZoneHit::Hit
        );
        let beside = cube((-1.0, 9.0, -0.5), (1.0, 11.0, 0.5));
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, up, 95.0), &beside),
            ZoneHit::Hit
        );
    }

    #[test]
    fn safety_invalid_numbers_count_as_a_hit() {
        let far = cube((50.0, 50.0, 50.0), (51.0, 51.0, 51.0));
        for b in [
            beam(ORIGIN, Vec3::new(0.0, 0.0, 0.0), 10.0),
            beam(ORIGIN, Vec3::new(f64::NAN, 0.0, 0.0), 10.0),
            beam(Vec3::new(f64::INFINITY, 0.0, 0.0), X, 10.0),
            beam(ORIGIN, X, f64::NAN),
            beam(ORIGIN, X, 180.0),
        ] {
            assert_eq!(beam_hits_zone(&b, &far), ZoneHit::Hit, "{b:?}");
        }
        let broken = prism(&[(0.0, 0.0), (1.0, 1.0)], 0.0, 1.0);
        assert_eq!(
            beam_hits_zone(&beam(ORIGIN, -X, 1.0), &broken),
            ZoneHit::Hit
        );
    }
}
