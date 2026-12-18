//! Where a head can be: a box in pan and tilt, the time to cross it, and whether any beam in
//! it can reach a zone (research R-3, R-4).

use aim::{Beam, Head, PanTilt, ZoneHit, beam_hits_zone};
use venue::Shape;

use crate::frame::Millis;
use crate::tables::FixtureTable;

/// One update at 44 Hz, rounded up: added to every travel time (research R-3).
pub(crate) const UPDATE_MS: Millis = 23;

/// A cell narrower than this on both axes, still not clear of a zone, counts as a hit.
const MIN_CELL_DEG: f64 = 0.5;
/// The deepest split; 540 degrees halved 11 times is below 0.5 degree.
const MAX_DEPTH: u8 = 12;
/// Each split replaces one cell by at most four, so the stack holds 3 cells per level plus one.
const STACK: usize = 3 * MAX_DEPTH as usize + 4;

/// A box in pan and tilt degrees that holds every position a head can have.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PanTiltBox {
    pub pan: (f64, f64),
    pub tilt: (f64, f64),
}

impl PanTiltBox {
    /// The part of this box inside `other`; `None` when they do not overlap.
    pub fn intersect(self, other: Self) -> Option<Self> {
        let pan = (self.pan.0.max(other.pan.0), self.pan.1.min(other.pan.1));
        let tilt = (self.tilt.0.max(other.tilt.0), self.tilt.1.min(other.tilt.1));
        (pan.0 <= pan.1 && tilt.0 <= tilt.1).then_some(Self { pan, tilt })
    }

    /// The box of one position.
    pub fn point(at: PanTilt) -> Self {
        Self {
            pan: (at.pan_deg, at.pan_deg),
            tilt: (at.tilt_deg, at.tilt_deg),
        }
    }

    /// Every position of a head: its whole pan and tilt range; one point for an axis it lacks.
    pub fn full(head: &Head) -> Self {
        Self {
            pan: head.pan_limits_deg().unwrap_or((0.0, 0.0)),
            tilt: head.tilt_limits_deg().unwrap_or((0.0, 0.0)),
        }
    }

    /// The smallest box that holds this box and a position.
    pub fn with(self, at: PanTilt) -> Self {
        Self {
            pan: (self.pan.0.min(at.pan_deg), self.pan.1.max(at.pan_deg)),
            tilt: (self.tilt.0.min(at.tilt_deg), self.tilt.1.max(at.tilt_deg)),
        }
    }

    pub fn centre(self) -> PanTilt {
        PanTilt {
            pan_deg: (self.pan.0 + self.pan.1) / 2.0,
            tilt_deg: (self.tilt.0 + self.tilt.1) / 2.0,
        }
    }

    pub fn pan_extent(self) -> f64 {
        self.pan.1 - self.pan.0
    }

    pub fn tilt_extent(self) -> f64 {
        self.tilt.1 - self.tilt.0
    }

    /// True when the position lies inside the box.
    #[cfg(test)]
    pub fn contains(self, at: PanTilt) -> bool {
        (self.pan.0..=self.pan.1).contains(&at.pan_deg)
            && (self.tilt.0..=self.tilt.1).contains(&at.tilt_deg)
    }

    /// The box split in two along each axis wider than the smallest cell; one to four boxes.
    fn split(self) -> ([Self; 4], usize) {
        let pans = halves(self.pan);
        let tilts = halves(self.tilt);
        let mut out = [self; 4];
        let mut count = 0;
        for pan in pans.0.iter().take(pans.1) {
            for tilt in tilts.0.iter().take(tilts.1) {
                out[count] = Self {
                    pan: *pan,
                    tilt: *tilt,
                };
                count += 1;
            }
        }
        (out, count)
    }
}

fn halves(range: (f64, f64)) -> ([(f64, f64); 2], usize) {
    if range.1 - range.0 <= MIN_CELL_DEG {
        return ([range, range], 1);
    }
    let middle = (range.0 + range.1) / 2.0;
    ([(range.0, middle), (middle, range.1)], 2)
}

/// The time a head needs to reach any position of a box from any other: the box extent over
/// the profile speed per axis, or the fixture's default wait scaled by the share of the axis
/// range, the slower axis, plus one update (research R-3).
pub(crate) fn travel_ms(table: &FixtureTable, head: &Head, region: PanTiltBox) -> Millis {
    let axis_ms = |extent: f64, speed: Option<f64>, limits: Option<(f64, f64)>| -> f64 {
        let Some((low, high)) = limits else {
            return 0.0;
        };
        match speed {
            Some(speed) if speed > 0.0 => extent / speed * 1000.0,
            _ => {
                let range = (high - low).abs();
                if range > 0.0 {
                    f64::from(table.default_wait_ms) * (extent / range).min(1.0)
                } else {
                    0.0
                }
            }
        }
    };
    let pan = axis_ms(region.pan_extent(), table.pan_speed, head.pan_limits_deg());
    let tilt = axis_ms(
        region.tilt_extent(),
        table.tilt_speed,
        head.tilt_limits_deg(),
    );
    let longest = pan.max(tilt);
    // A finite, non-negative time in milliseconds; anything else waits as long as possible.
    let ms = if longest.is_finite() && longest >= 0.0 {
        longest.ceil() as Millis
    } else {
        Millis::MAX / 2
    };
    ms.saturating_add(UPDATE_MS)
}

/// Degrees per millisecond an axis surely covers: the profile speed, else the axis range over
/// the fixture's default wait; 0 for an axis the head lacks or a speed that is not usable. The
/// same speeds as [`travel_ms`].
fn axis_speed(table: &FixtureTable, speed: Option<f64>, limits: Option<(f64, f64)>) -> f64 {
    let Some((low, high)) = limits else {
        return 0.0;
    };
    let per_ms = match speed {
        Some(speed) if speed > 0.0 => speed / 1000.0,
        _ if table.default_wait_ms > 0 => (high - low).abs() / f64::from(table.default_wait_ms),
        _ => 0.0,
    };
    if per_ms.is_finite() && per_ms > 0.0 {
        per_ms
    } else {
        0.0
    }
}

/// The box a head can be in `elapsed` milliseconds after `goal` was sent, when it could be
/// anywhere in `from` at that time and was moving toward `previous` (both targets lie in
/// `from`). The frame reaches the head up to one update later: until then it moves toward
/// `previous`, after that toward `goal`, at least at the axis speed. So an edge beyond both
/// targets moves inward from the start, and after one update every edge moves toward `goal`.
/// Without a previous target the head may move anywhere in `from` until the frame arrives. The
/// speeds are those of [`travel_ms`], so the box is `goal` alone when the travel time has passed.
pub(crate) fn shrink(
    table: &FixtureTable,
    head: &Head,
    from: PanTiltBox,
    previous: Option<PanTilt>,
    goal: PanTilt,
    elapsed: Millis,
) -> PanTiltBox {
    let all = elapsed as f64;
    let late = elapsed.saturating_sub(UPDATE_MS) as f64;
    let toward = |(low, high): (f64, f64), before: Option<f64>, at: f64, per_ms: f64| {
        let after = (
            (low + per_ms * late).min(at),
            (high - per_ms * late).max(at),
        );
        let Some(before) = before else {
            return after;
        };
        let early = (
            (low + per_ms * all).min(before.min(at)),
            (high - per_ms * all).max(before.max(at)),
        );
        (after.0.max(early.0), after.1.min(early.1))
    };
    PanTiltBox {
        pan: toward(
            from.pan,
            previous.map(|p| p.pan_deg),
            goal.pan_deg,
            axis_speed(table, table.pan_speed, head.pan_limits_deg()),
        ),
        tilt: toward(
            from.tilt,
            previous.map(|p| p.tilt_deg),
            goal.tilt_deg,
            axis_speed(table, table.tilt_speed, head.tilt_limits_deg()),
        ),
    }
}

/// True when a beam of the head at any position of the region can reach the zone; a case the
/// test cannot decide counts as a hit (research R-4). Only `aim::beam_hits_zone` decides a cell
/// (FR-026). No allocation.
///
/// A cell's beam is the beam at its centre, widened by half its pan extent plus half its tilt
/// extent: pan moves the centre line by at most the pan change, tilt by exactly the tilt change,
/// so every beam of the cell lies inside the widened cone. A cone of 90 degrees or more gives no
/// miss; the cell splits instead.
pub(crate) fn hits(head: &Head, region: PanTiltBox, shape: &Shape) -> bool {
    let mut stack = [(region, 0u8); STACK];
    let mut len = 1;
    while len > 0 {
        len -= 1;
        let (cell, depth) = stack[len];
        let Ok(beam) = head.beam(cell.centre()) else {
            return true;
        };
        let widened = Beam {
            half_angle_deg: beam.half_angle_deg
                + cell.pan_extent() / 2.0
                + cell.tilt_extent() / 2.0,
            ..beam
        };
        if widened.half_angle_deg < 90.0 && beam_hits_zone(&widened, shape) == ZoneHit::Miss {
            continue;
        }
        let small = cell.pan_extent() <= MIN_CELL_DEG && cell.tilt_extent() <= MIN_CELL_DEG;
        if small || depth >= MAX_DEPTH {
            return true;
        }
        let (children, count) = cell.split();
        for child in children.iter().take(count) {
            if len >= STACK {
                return true;
            }
            stack[len] = (*child, depth + 1);
            len += 1;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tables::{FixtureTable, Use};
    use aim::Head;
    use venue::{Id, Point3};

    fn head() -> (Head, FixtureTable) {
        let profile = crate::test_venue::moving_head();
        let fixture = crate::test_venue::hanging(&profile);
        let head = Head::new(&fixture, &profile).unwrap();
        let table = FixtureTable {
            id: Id::new("fx").unwrap(),
            name: "fx".into(),
            profile: Id::new("profile").unwrap(),
            slots: 0..5,
            usage: Use::On,
            head: Some(head),
            pan: None,
            tilt: None,
            dark: Vec::new(),
            programs: Vec::new(),
            can_go_dark: true,
            protection: true,
            pan_speed: None,
            tilt_speed: None,
            default_wait_ms: 3_000,
            dimmer_response_ms: 0,
            rules: Vec::new(),
        };
        (head, table)
    }

    fn pt(pan_deg: f64, tilt_deg: f64) -> PanTilt {
        PanTilt { pan_deg, tilt_deg }
    }

    #[test]
    fn widened_cell_cone_holds_every_direction_of_the_cell() {
        let (head, _) = head();
        for (pan, tilt, size) in [(0.0, 0.0, 40.0), (100.0, 60.0, 10.0), (-200.0, -120.0, 4.0)] {
            let cell = PanTiltBox {
                pan: (pan, pan + size),
                tilt: (tilt, tilt + size / 2.0),
            };
            let centre = head.beam(cell.centre()).unwrap();
            let widening = cell.pan_extent() / 2.0 + cell.tilt_extent() / 2.0;
            for i in 0..=20 {
                for j in 0..=20 {
                    let at = pt(
                        cell.pan.0 + cell.pan_extent() * f64::from(i) / 20.0,
                        cell.tilt.0 + cell.tilt_extent() * f64::from(j) / 20.0,
                    );
                    let beam = head.beam(at).unwrap();
                    let angle = beam.direction.angle_deg(centre.direction);
                    assert!(angle <= widening + 1e-9, "{at:?}: {angle} > {widening}");
                }
            }
        }
    }

    /// A region holds every position of its box: when the beam at a position of the box reaches
    /// a zone, the region does too (a case found by the zone property test).
    #[test]
    fn region_reaches_every_zone_a_beam_inside_it_reaches() {
        let profile = crate::test_venue::moving_head();
        let mut fixture = crate::test_venue::hanging(&profile);
        fixture.position = Point3 {
            x: 2.8831008232014472,
            y: -1.2650406688490499,
            z: 2.0,
        };
        fixture.orientation.yaw_deg = 128.36379415666966;
        let head = Head::new(&fixture, &profile).unwrap();
        let zone = Shape::Box {
            min: Point3 {
                x: 2.5818501733201185,
                y: -2.9049931140563268,
                z: 0.0,
            },
            max: Point3 {
                x: 4.280918420641603,
                y: -1.5140135805178994,
                z: 0.3,
            },
        };
        let at = pt(-244.84779125658045, 16.792858777752347);
        let beam = head.beam(at).unwrap();
        assert_eq!(beam_hits_zone(&beam, &zone), ZoneHit::Hit);
        assert!(hits(&head, PanTiltBox::point(at), &zone));
        assert!(hits(&head, PanTiltBox::full(&head), &zone));
        let requested = head.to_degrees(2207, 30568).unwrap();
        let beam = head.beam(requested).unwrap();
        assert_eq!(beam_hits_zone(&beam, &zone), ZoneHit::Hit, "{requested:?}");
        assert!(hits(&head, PanTiltBox::point(requested), &zone));
    }

    #[test]
    fn box_of_a_box_and_a_point() {
        let region = PanTiltBox::point(pt(10.0, 5.0)).with(pt(-20.0, 40.0));
        assert_eq!(region.pan, (-20.0, 10.0));
        assert_eq!(region.tilt, (5.0, 40.0));
        assert!(region.contains(pt(0.0, 20.0)) && !region.contains(pt(11.0, 20.0)));
    }

    #[test]
    fn travel_time_with_and_without_motion() {
        let (head, mut table) = head();
        let region = PanTiltBox {
            pan: (0.0, 270.0),
            tilt: (0.0, 27.0),
        };
        // Without motion: half the pan range is half the default wait.
        assert_eq!(travel_ms(&table, &head, region), 1_500 + UPDATE_MS);
        table.pan_speed = Some(90.0);
        table.tilt_speed = Some(9.0);
        // 270 / 90 = 3 s; 27 / 9 = 3 s.
        assert_eq!(travel_ms(&table, &head, region), 3_000 + UPDATE_MS);
        table.tilt_speed = Some(3.0);
        assert_eq!(travel_ms(&table, &head, region), 9_000 + UPDATE_MS);
    }

    #[test]
    fn unknown_position_is_the_full_range() {
        let (head, table) = head();
        let full = PanTiltBox::full(&head);
        assert_eq!(full.pan_extent(), 540.0);
        assert_eq!(full.tilt_extent(), 270.0);
        assert_eq!(travel_ms(&table, &head, full), 3_000 + UPDATE_MS);
    }

    #[test]
    fn region_hits_a_zone_its_beams_reach_and_misses_one_they_do_not() {
        let (head, _) = head();
        // The head hangs at 3 m and points straight down at pan 0, tilt 0 (test_venue::hanging).
        let below = Shape::Box {
            min: Point3 {
                x: -0.5,
                y: -0.5,
                z: 0.0,
            },
            max: Point3 {
                x: 0.5,
                y: 0.5,
                z: 0.5,
            },
        };
        assert!(hits(&head, PanTiltBox::point(pt(0.0, 0.0)), &below));
        let beam = head.beam(pt(0.0, 0.0)).unwrap();
        assert!(beam.direction.z < -0.99, "{:?}", beam.direction);
        let far = Shape::Box {
            min: Point3 {
                x: 20.0,
                y: 20.0,
                z: 5.0,
            },
            max: Point3 {
                x: 21.0,
                y: 21.0,
                z: 6.0,
            },
        };
        assert!(!hits(&head, PanTiltBox::point(pt(0.0, 0.0)), &far));
        assert!(hits(&head, PanTiltBox::full(&head), &far));
    }
}
