//! A move toward or across a keep-out zone stops at its edge (FR-010, FR-015, research R-6).

use aim::{Head, PanTilt};

use crate::region::{PanTiltBox, hits};
use crate::tables::{Rule, ZoneTable};

/// Points on the line of the start-up escape: sixteenths of the way.
const STEPS: u32 = 16;

/// Steps of the binary search of the keep-out cut (owner, 2026-12-09): the stop point lies at
/// most 1/256 of the move short of the edge, always on the safe side; it runs again on every
/// frame in which a parked head is asked past the zone.
const CUT_STEPS: u32 = 8;

/// The first keep-out zone a beam of any position in the region can reach.
pub(crate) fn blocking_zone(
    head: &Head,
    region: PanTiltBox,
    zones: &[ZoneTable],
    rules: &[Rule],
) -> Option<usize> {
    zones
        .iter()
        .zip(rules)
        .position(|(zone, rule)| rule.keep_out && hits(head, region, &zone.shape))
}

fn lerp(from: PanTilt, to: PanTilt, t: f64) -> PanTilt {
    PanTilt {
        pan_deg: from.pan_deg + (to.pan_deg - from.pan_deg) * t,
        tilt_deg: from.tilt_deg + (to.tilt_deg - from.tilt_deg) * t,
    }
}

/// The furthest point on the straight pan and tilt line from `from` toward `to` whose box with
/// the region misses every keep-out zone, and the zone that stops the move. `from` lies in the
/// region, and the region misses every keep-out zone, so the search starts from a safe point;
/// the box grows along the line, so the search is sound.
pub(crate) fn cut(
    head: &Head,
    region: PanTiltBox,
    from: PanTilt,
    to: PanTilt,
    zones: &[ZoneTable],
    rules: &[Rule],
) -> (PanTilt, Option<usize>) {
    let Some(zone) = blocking_zone(head, region.with(to), zones, rules) else {
        return (to, None);
    };
    let (mut safe, mut blocked) = (0.0, 1.0);
    for _ in 0..CUT_STEPS {
        let middle = (safe + blocked) / 2.0;
        if blocking_zone(head, region.with(lerp(from, to, middle)), zones, rules).is_some() {
            blocked = middle;
        } else {
            safe = middle;
        }
    }
    (lerp(from, to, safe), Some(zone))
}

/// Grid step of the search over the whole range, in degrees.
const GRID_DEG: f64 = 10.0;

/// A position whose beam misses every keep-out zone at the DMX values that aim at it: the first
/// one from `from` toward the middle of `range`, in sixteenths of the way, else the first of a
/// 10 degree grid over the range. Used when nothing was sent yet and the target lies in a
/// keep-out zone; `None` only when no position of the grid is free.
pub(crate) fn escape(
    head: &Head,
    from: PanTilt,
    range: PanTiltBox,
    zones: &[ZoneTable],
    rules: &[Rule],
) -> Option<PanTilt> {
    let free = |p: &PanTilt| blocking_zone(head, PanTiltBox::point(*p), zones, rules).is_none();
    let toward = range.centre();
    let on_line = (0..=STEPS)
        .filter_map(|i| rounded(head, lerp(from, toward, f64::from(i) / f64::from(STEPS))))
        .find(free);
    if on_line.is_some() {
        return on_line;
    }
    let steps = |extent: f64| (extent / GRID_DEG).ceil() as u32;
    let (pans, tilts) = (steps(range.pan_extent()), steps(range.tilt_extent()));
    (0..=pans)
        .flat_map(|i| (0..=tilts).map(move |j| (i, j)))
        .filter_map(|(i, j)| {
            let at = PanTilt {
                pan_deg: (range.pan.0 + f64::from(i) * GRID_DEG).min(range.pan.1),
                tilt_deg: (range.tilt.0 + f64::from(j) * GRID_DEG).min(range.tilt.1),
            };
            rounded(head, at)
        })
        .find(free)
}

/// The position the DMX values nearest to a point really aim at.
fn rounded(head: &Head, at: PanTilt) -> Option<PanTilt> {
    let aim = head.to_dmx(at).ok()?;
    head.to_degrees(aim.dmx.pan.unwrap_or(0), aim.dmx.tilt.unwrap_or(0))
        .ok()
}
