//! The inverse function: the pan and tilt that put the beam on a point (research R-4).

use crate::dmx::Aim;
use crate::error::{AimError, Reason, finite};
use crate::head::{AxisSetup, Head, PanTilt};
use crate::vec3::Vec3;

/// A target closer than this to the head has no direction (metres).
const AT_HEAD_M: f64 = 0.001;
/// Within this of straight along the base normal, the azimuth is undefined.
const ON_AXIS: f64 = 1e-9;
/// Tolerance for range ends and ties, in degrees.
const EPS_DEG: f64 = 1e-9;

impl Head {
    /// The pan and tilt whose beam passes through `target`, as angles and DMX values. Of the
    /// reachable pairs, the one nearest `current` wins: the smallest larger move of the two
    /// axes, then the smallest sum, then the pan nearest the middle of its range (FR-003). A
    /// point out of reach is an error with the reason, never a clamped aim (FR-004).
    pub fn aim_at(&self, target: Vec3, current: PanTilt) -> Result<Aim, AimError> {
        let (Some(pan), Some(tilt)) = (self.pan, self.tilt) else {
            return Err(AimError::NoPanTilt);
        };
        let target = Vec3::new(
            finite("target x", target.x)?,
            finite("target y", target.y)?,
            finite("target z", target.z)?,
        );
        let current = PanTilt {
            pan_deg: finite("current pan", current.pan_deg)?,
            tilt_deg: finite("current tilt", current.tilt_deg)?,
        };
        let offset = target - self.position;
        let distance = offset.length();
        if !distance.is_finite() {
            return Err(AimError::Invalid {
                what: "target distance",
                value: distance,
            });
        }
        if distance < AT_HEAD_M {
            return Err(AimError::Unreachable {
                reason: Reason::AtHead,
            });
        }
        let u = self.to_housing.apply(offset * (1.0 / distance));
        let (pan_min, pan_max) = pan.limits_deg();
        let mut chooser = Chooser::new(current, (pan_min + pan_max) / 2.0);
        if u.z.abs() > 1.0 - ON_AXIS {
            // Straight along the base normal: every pan reaches it; keep the current pan.
            let elevation = 90.0_f64.copysign(u.z);
            let pan_deg = current.pan_deg.clamp(pan_min, pan_max);
            chooser.family(pan_deg, None, tilt.untwist(elevation - self.up_deg), tilt);
        } else {
            let elevation = u.z.asin().to_degrees();
            let azimuth = u.y.atan2(u.x).to_degrees();
            for (a, e) in [(azimuth, elevation), (azimuth + 180.0, 180.0 - elevation)] {
                chooser.family(
                    pan.untwist(a - self.front_deg),
                    Some(pan),
                    tilt.untwist(e - self.up_deg),
                    tilt,
                );
            }
        }
        match chooser.best {
            Some((pan_tilt, _)) => self.to_dmx(pan_tilt),
            None if chooser.tilt_found => Err(AimError::Unreachable {
                reason: Reason::OutsidePanRange,
            }),
            None => Err(AimError::Unreachable {
                reason: Reason::OutsideTiltRange,
            }),
        }
    }
}

/// Keeps the best candidate seen so far; no allocation.
struct Chooser {
    current: PanTilt,
    pan_middle: f64,
    best: Option<(PanTilt, [f64; 3])>,
    tilt_found: bool,
}

impl Chooser {
    fn new(current: PanTilt, pan_middle: f64) -> Self {
        Self {
            current,
            pan_middle,
            best: None,
            tilt_found: false,
        }
    }

    /// Every pair `(pan0 + 360 k, tilt0 + 360 j)` within both ranges. Without a pan axis to
    /// repeat over, `pan0` is the only pan.
    fn family(&mut self, pan0: f64, pan: Option<AxisSetup>, tilt0: f64, tilt: AxisSetup) {
        let (tilt_min, tilt_max) = tilt.limits_deg();
        for tilt_deg in turns(tilt0, tilt_min, tilt_max) {
            self.tilt_found = true;
            match pan {
                Some(axis) => {
                    let (pan_min, pan_max) = axis.limits_deg();
                    for pan_deg in turns(pan0, pan_min, pan_max) {
                        self.offer(PanTilt { pan_deg, tilt_deg });
                    }
                }
                None => self.offer(PanTilt {
                    pan_deg: pan0,
                    tilt_deg,
                }),
            }
        }
    }

    fn offer(&mut self, candidate: PanTilt) {
        let dp = (candidate.pan_deg - self.current.pan_deg).abs();
        let dt = (candidate.tilt_deg - self.current.tilt_deg).abs();
        let key = [
            dp.max(dt),
            dp + dt,
            (candidate.pan_deg - self.pan_middle).abs(),
        ];
        let better = match &self.best {
            None => true,
            Some((_, best)) => is_less(key, *best),
        };
        if better {
            self.best = Some((candidate, key));
        }
    }
}

/// Lexicographic order with a tolerance: equal within `EPS_DEG` moves on to the next key.
fn is_less(a: [f64; 3], b: [f64; 3]) -> bool {
    for (x, y) in a.into_iter().zip(b) {
        if x < y - EPS_DEG {
            return true;
        }
        if x > y + EPS_DEG {
            return false;
        }
    }
    false
}

/// The values `start + 360 k` within `min ..= max`, snapped to the ends within `EPS_DEG`.
fn turns(start: f64, min: f64, max: f64) -> impl Iterator<Item = f64> {
    let first = ((min - EPS_DEG - start) / 360.0).ceil();
    let last = ((max + EPS_DEG - start) / 360.0).floor();
    // Both are small whole numbers: the checked ranges and offsets bound the angles.
    #[allow(clippy::cast_possible_truncation)]
    let (first, last) = (first as i64, last as i64);
    (first..=last).map(move |k| (start + 360.0 * k as f64).clamp(min, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_lists_every_whole_turn_in_range() {
        let found: Vec<f64> = turns(10.0, -270.0, 270.0).collect();
        assert_eq!(found, [10.0]);
        let found: Vec<f64> = turns(-100.0, -270.0, 270.0).collect();
        assert_eq!(found, [-100.0, 260.0]);
        assert_eq!(turns(200.0, -135.0, 135.0).count(), 0);
    }

    #[test]
    fn ties_move_on_to_the_next_key() {
        assert!(is_less([1.0, 2.0, 3.0], [1.0, 2.0, 4.0]));
        assert!(!is_less([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]));
        assert!(is_less([1.0, 1.0, 9.0], [1.0 + 1e-12, 2.0, 0.0]));
    }
}
