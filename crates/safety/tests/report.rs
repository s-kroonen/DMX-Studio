//! Every reason in a report reads as text with the fixture, the zone and the limit where they
//! apply (FR-016, SC-004).

#![cfg(test)]

mod common;

use common::*;
use safety::{Cause, Entry, Reason, SafetyCheck, Stage};
use venue::Rule;

fn entry(fixture: Option<usize>, reason: Reason) -> Entry {
    Entry {
        fixture,
        channel: 5,
        requested: 255,
        sent: 0,
        reason,
    }
}

#[test]
fn every_reason_names_fixture_zone_and_limit() {
    let profile = moving_head("head");
    let mut fixture = hanging("spot-left", &profile, 1);
    fixture.name = "Spot left".into();
    let mut zone = under("stage", Rule::Both);
    zone.name = "Stage edge".into();
    let check = SafetyCheck::new(&venue(
        vec![profile],
        vec![fixture.clone()],
        vec![zone.clone()],
    ));
    let head = check.fixture_index(&fixture.id);
    let z = check.zone_index(&zone.id).unwrap();
    let cases = [
        (
            Reason::Limit { min: 10, max: 200 },
            vec!["Spot left", "10", "200"],
        ),
        (Reason::FixtureOff, vec!["Spot left"]),
        (
            Reason::Unsafe(Cause::NotANumber),
            vec!["Spot left", "finite"],
        ),
        (
            Reason::Unsafe(Cause::NoProfile),
            vec!["Spot left", "profile"],
        ),
        (
            Reason::Unsafe(Cause::OutsideRange),
            vec!["Spot left", "axis"],
        ),
        (Reason::DarkZone(z), vec!["Spot left", "Stage edge"]),
        (Reason::KeepOut(z), vec!["Spot left", "Stage edge"]),
        (Reason::Moving, vec!["Spot left"]),
        (Reason::PositionUnknown, vec!["Spot left"]),
        (Reason::ProgramRefused, vec!["Spot left", "channel 5"]),
        (Reason::NoWayOut(z), vec!["Spot left", "Stage edge"]),
        (Reason::Blackout(Stage::Normal), vec!["Spot left", "normal"]),
        (Reason::Blackout(Stage::Hard), vec!["Spot left", "hard"]),
    ];
    for (reason, words) in cases {
        let text = check.describe(&entry(head, reason));
        for word in words {
            assert!(text.contains(word), "{reason:?}: {text:?} lacks {word:?}");
        }
    }
    let text = check.describe(&entry(None, Reason::Unpatched));
    assert!(text.contains("channel 5"), "{text:?}");
}

/// A real frame's entries describe the fixture by name.
#[test]
fn report_of_a_frame_describes_each_entry() {
    let profile = par("lamp");
    let mut fixture = hanging("lamp", &profile, 1);
    fixture.name = "Front wash".into();
    let mut check = SafetyCheck::new(&venue(vec![profile], vec![fixture], Vec::new()));
    let request = safety::Request::from_slots([9; 512]);
    let entries = check.check(&request, 0).1.entries().to_vec();
    assert!(!entries.is_empty());
    for entry in &entries {
        let text = check.describe(entry);
        assert!(!text.is_empty());
        if entry.fixture.is_some() {
            assert!(text.contains("Front wash"), "{text:?}");
        }
    }
}
