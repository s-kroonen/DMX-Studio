//! `Head::new` refuses fixtures and profiles with errors; no input makes a function panic
//! (FR-010, contracts/aim-crate.md guarantees).
#![cfg(test)]

mod common;

use aim::{AimError, Head, PanTilt, Vec3};
use common::{fixture, moving_head, pt, v};
use proptest::prelude::*;

#[test]
fn safety_head_refuses_fixture_with_errors() {
    let profile = moving_head(true);
    let mut broken = fixture(&profile, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    broken.orientation.pitch_deg = 400.0;
    assert!(matches!(
        Head::new(&broken, &profile),
        Err(AimError::Invalid {
            what: "fixture with errors",
            ..
        })
    ));
    let mut broken = fixture(&profile, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    broken.position.x = f64::NAN;
    assert!(Head::new(&broken, &profile).is_err());
}

#[test]
fn safety_head_refuses_profile_with_a_calibration_error() {
    let good = fixture(&moving_head(true), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    let cases: [fn(&mut venue::Profile); 5] = [
        |p| p.calibration.front_deg = f64::NAN,
        |p| p.calibration.up_deg = 400.0,
        |p| {
            p.pan.as_mut().unwrap().fine = None;
            p.calibration.pan_reference = Some(256);
        },
        |p| p.pan.as_mut().unwrap().range_deg = 0.0,
        |p| p.beam.angle_deg.max = 181.0,
    ];
    for (i, change) in cases.into_iter().enumerate() {
        let mut profile = moving_head(true);
        change(&mut profile);
        assert!(
            matches!(
                Head::new(&good, &profile),
                Err(AimError::Invalid {
                    what: "profile with errors",
                    ..
                })
            ),
            "case {i}"
        );
    }
}

/// Any `f64`, the awkward ones often.
fn any_number() -> impl Strategy<Value = f64> {
    prop_oneof![
        Just(f64::NAN),
        Just(f64::INFINITY),
        Just(f64::NEG_INFINITY),
        Just(f64::MAX),
        Just(f64::MIN),
        Just(f64::MIN_POSITIVE),
        Just(0.0),
        Just(-0.0),
        -1e3..1e3,
        prop::num::f64::ANY,
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn no_input_makes_a_function_panic(
        numbers in prop::collection::vec(any_number(), 16),
        dmx in (any::<u16>(), any::<u16>()),
        fine in any::<bool>(),
    ) {
        let mut profile = moving_head(fine);
        profile.pan.as_mut().unwrap().range_deg = numbers[0];
        profile.tilt.as_mut().unwrap().range_deg = numbers[1];
        profile.calibration.front_deg = numbers[2];
        profile.calibration.up_deg = numbers[3];
        let mut f = fixture(&profile, (numbers[4], numbers[5], numbers[6]), (numbers[7], numbers[8], numbers[9]));
        f.pan_offset_deg = numbers[10];
        f.tilt_offset_deg = numbers[11];
        // Either a head or an error; both are fine, a panic is not.
        let head = match Head::new(&f, &profile) {
            Ok(head) => head,
            Err(_) => common::standing(&moving_head(fine)),
        };
        let at = PanTilt { pan_deg: numbers[12], tilt_deg: numbers[13] };
        let _ = head.beam(at);
        let _ = head.to_dmx(at);
        let _ = head.to_degrees(dmx.0, dmx.1);
        let target = Vec3::new(numbers[14], numbers[15], numbers[12]);
        let _ = head.aim_at(target, at);
        let _ = head.aim_at(target, pt(0.0, 0.0));
        let _ = head.aim_at(v(1.0, 2.0, 3.0), at);
    }
}
