//! The room: size and floor shape, and the geometry checks the venue needs.

use serde::{Deserialize, Serialize};

use crate::{Item, Point3, Problem};

/// The room the venue describes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Room {
    /// Name for the operator.
    pub name: String,
    /// Outer size in metres.
    pub size: Size,
    /// Floor outline, 3 or more points.
    pub floor: Vec<Point2>,
}

/// Width, depth and height in metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    /// Across.
    pub width: f64,
    /// Along.
    pub depth: f64,
    /// Up.
    pub height: f64,
}

/// A point on the floor, in metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point2 {
    /// Across the width.
    pub x: f64,
    /// Along the depth.
    pub y: f64,
}

impl Room {
    /// Every problem with the room; each one is an error.
    pub fn check(&self) -> Vec<Problem> {
        let mut reasons = Vec::new();
        let Size {
            width,
            depth,
            height,
        } = self.size;
        if ![width, depth, height]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
        {
            reasons.push("size must be above 0 in every direction".to_owned());
        }
        reasons.extend(check_outline(&self.floor).map(|r| format!("floor: {r}")));
        reasons
            .into_iter()
            .map(|r| Problem::error(Item::Room, r))
            .collect()
    }

    /// True when the point lies inside the floor outline and between floor and ceiling.
    pub fn contains(&self, point: Point3) -> bool {
        (0.0..=self.size.height).contains(&point.z)
            && inside(
                &self.floor,
                Point2 {
                    x: point.x,
                    y: point.y,
                },
            )
    }
}

/// The most points a floor or zone outline may have; the crossing check takes time that grows
/// with the square of the count.
pub const MAX_OUTLINE_POINTS: usize = 1024;

/// The smallest area an outline may enclose, in square metres (1 cm²).
const MIN_AREA: f64 = 1e-4;

/// The reason an outline is not a simple polygon, if it is not.
pub(crate) fn check_outline(points: &[Point2]) -> Option<String> {
    if points.len() < 3 {
        return Some(format!("{} points; 3 or more needed", points.len()));
    }
    if points.len() > MAX_OUTLINE_POINTS {
        return Some(format!(
            "{} points; at most {MAX_OUTLINE_POINTS} allowed",
            points.len()
        ));
    }
    if !points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        return Some("a point is not a finite number".to_owned());
    }
    let edges: Vec<(Point2, Point2)> = (0..points.len())
        .map(|i| (points[i], points[(i + 1) % points.len()]))
        .collect();
    if edges.iter().any(|(a, b)| a == b) {
        return Some("an edge has zero length".to_owned());
    }
    let n = edges.len();
    for i in 0..n {
        for j in i + 1..n {
            let neighbours = j == i + 1 || (i == 0 && j == n - 1);
            if !neighbours && crosses(edges[i], edges[j]) {
                return Some(format!("edges {} and {} cross", i + 1, j + 1));
            }
        }
    }
    // Shoelace area: points on one line enclose no area, and the crossing check above does not
    // catch three of them (every pair of edges is neighbours).
    let twice_area: f64 = edges.iter().map(|(a, b)| a.x * b.y - b.x * a.y).sum();
    if twice_area.is_nan() || twice_area.abs() / 2.0 < MIN_AREA {
        return Some(format!(
            "the outline encloses no area (less than {MIN_AREA} m²)"
        ));
    }
    None
}

fn cross(o: Point2, a: Point2, b: Point2) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

fn on_segment(a: Point2, b: Point2, p: Point2) -> bool {
    p.x >= a.x.min(b.x) && p.x <= a.x.max(b.x) && p.y >= a.y.min(b.y) && p.y <= a.y.max(b.y)
}

fn crosses((a, b): (Point2, Point2), (c, d): (Point2, Point2)) -> bool {
    let d1 = cross(c, d, a);
    let d2 = cross(c, d, b);
    let d3 = cross(a, b, c);
    let d4 = cross(a, b, d);
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
    {
        return true;
    }
    (d1 == 0.0 && on_segment(c, d, a))
        || (d2 == 0.0 && on_segment(c, d, b))
        || (d3 == 0.0 && on_segment(a, b, c))
        || (d4 == 0.0 && on_segment(a, b, d))
}

/// Even-odd test: true when the point lies inside the outline.
pub(crate) fn inside(points: &[Point2], p: Point2) -> bool {
    let mut result = false;
    let mut j = points.len().wrapping_sub(1);
    for (i, a) in points.iter().enumerate() {
        let b = points[j];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            result = !result;
        }
        j = i;
    }
    result
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// What a case expects in the reason, and the change that causes it.
    type Case = (&'static str, Box<dyn Fn(&mut Room)>);

    fn p(x: f64, y: f64) -> Point2 {
        Point2 { x, y }
    }

    /// The L-shaped room of the v1 file.
    pub(crate) fn v1_room() -> Room {
        Room {
            name: "Papa kamer".into(),
            size: Size {
                width: 2.6,
                depth: 3.5,
                height: 2.0,
            },
            floor: vec![
                p(-1.3, 1.75),
                p(-1.3, -1.0),
                p(0.3, -1.0),
                p(0.3, -1.75),
                p(1.3, -1.75),
                p(1.3, 1.75),
            ],
        }
    }

    #[test]
    fn v1_room_has_no_problems() {
        assert!(v1_room().check().is_empty());
    }

    #[test]
    fn point_in_room_follows_the_l_shape() {
        let room = v1_room();
        assert!(room.contains(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0
        }));
        assert!(room.contains(Point3 {
            x: 1.0,
            y: -1.5,
            z: 1.0
        }));
        assert!(
            !room.contains(Point3 {
                x: -1.0,
                y: -1.5,
                z: 1.0
            }),
            "cut-out corner"
        );
        assert!(
            !room.contains(Point3 {
                x: 0.0,
                y: 0.0,
                z: 2.5
            }),
            "above the ceiling"
        );
        assert!(!room.contains(Point3 {
            x: 5.0,
            y: 0.0,
            z: 1.0
        }));
    }

    #[test]
    fn an_outline_above_the_limit_is_an_error_without_the_slow_check() {
        let n = 200_000;
        let floor: Vec<Point2> = (0..n)
            .map(|i| {
                let a = std::f64::consts::TAU * f64::from(i) / f64::from(n);
                p(a.cos(), a.sin())
            })
            .collect();
        let start = std::time::Instant::now();
        let reason = check_outline(&floor).unwrap_or_default();
        assert!(reason.contains("1024"), "{reason}");
        assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
        let at_limit: Vec<Point2> = (0..MAX_OUTLINE_POINTS)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / MAX_OUTLINE_POINTS as f64;
                p(a.cos(), a.sin())
            })
            .collect();
        assert_eq!(check_outline(&at_limit), None);
    }

    #[test]
    fn safety_an_outline_on_one_line_is_an_error() {
        for floor in [
            vec![p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0)],
            vec![p(0.0, 0.0), p(2.0, 0.0), p(1.0, 0.0)],
        ] {
            let reason = check_outline(&floor).unwrap_or_default();
            assert!(reason.contains("no area"), "{floor:?}: {reason}");
        }
        let four = [p(0.0, 0.0), p(1.0, 1.0), p(2.0, 2.0), p(3.0, 3.0)];
        assert!(check_outline(&four).is_some(), "four points on one line");
        let mut room = v1_room();
        room.floor = vec![p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0)];
        assert!(room.check().iter().any(Problem::is_error));
    }

    #[test]
    fn faulty_rooms_are_errors() {
        let cases: Vec<Case> = vec![
            ("3 or more", Box::new(|r| r.floor.truncate(2))),
            ("zero length", Box::new(|r| r.floor[1] = r.floor[0])),
            ("cross", Box::new(|r| r.floor.swap(1, 4))),
            ("size", Box::new(|r| r.size.height = 0.0)),
            ("finite", Box::new(|r| r.floor[0].x = f64::NAN)),
        ];
        for (expected, change) in cases {
            let mut room = v1_room();
            change(&mut room);
            let problems = room.check();
            assert!(problems.iter().all(Problem::is_error));
            assert!(
                problems.iter().any(|p| p.reason.contains(expected)),
                "{expected}: {problems:?}"
            );
        }
    }
}
