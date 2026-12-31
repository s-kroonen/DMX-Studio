//! Show mode refuses setup; live control works in both modes (FR-016, FR-017).

#![cfg(test)]

mod common;

use common::*;
use engine::{Control, Engine, Function, Mode, Refused, Scope, Target};
use venue::{BlackoutStage, Venue};

fn controls(engine: &mut Engine) -> Vec<Control> {
    std::iter::from_fn(|| engine.take_control()).collect()
}

#[test]
fn show_mode_refuses_every_setup_change() {
    let mut engine = engine();
    assert_eq!(engine.mode(), Mode::Edit);
    engine.set_mode(Mode::Show);
    let mut other = parts();
    other.fixtures.clear();
    let before = engine.venue().parts().clone();
    let period = engine.period_in_use();
    assert_eq!(
        engine.update_venue(Venue::build(other)),
        Err(Refused::ShowMode)
    );
    for scope in [Scope::Venue, Scope::Fixture(id("head"))] {
        let result = engine.set_zone_protection(scope, false);
        assert_eq!(result, Err(Refused::ShowMode));
    }
    assert_eq!(engine.set_rate(10), Err(Refused::ShowMode));
    assert_eq!(engine.venue().parts(), &before);
    assert_eq!(engine.period_in_use(), period);
    assert_eq!(controls(&mut engine), []);
}

#[test]
fn live_control_works_in_both_modes() {
    for mode in [Mode::Edit, Mode::Show] {
        let mut engine = engine();
        engine.set_mode(mode);
        engine.select(&[id("par-1")]).unwrap();
        engine.set(&Target::Selection, Function::Red, 3).unwrap();
        assert_eq!(changed(&mut engine), [(41, 3)]);
        engine.clear(&Target::Selection).unwrap();
        assert_eq!(changed(&mut engine), []);
        engine.blackout(BlackoutStage::Normal);
        engine.release();
        assert_eq!(controls(&mut engine).len(), 2);
    }
}

#[test]
fn a_venue_change_drops_the_values_of_a_removed_fixture_only() {
    let mut engine = engine();
    engine.select(&[id("par-1"), id("par-2")]).unwrap();
    engine.set(&Target::Selection, Function::Dimmer, 8).unwrap();
    engine.set(&group("left"), Function::Dimmer, 9).unwrap();
    let mut changed_parts = parts();
    changed_parts.fixtures.retain(|f| f.id != id("par-1"));
    changed_parts.groups.retain(|g| g.id != id("left"));
    changed_parts.groups[0]
        .fixtures
        .retain(|f| *f != id("par-1"));
    engine.update_venue(Venue::build(changed_parts)).unwrap();
    assert_eq!(controls(&mut engine), [Control::Venue]);
    assert_eq!(changed(&mut engine), [(50, 8)]);
    assert_eq!(engine.selection().collect::<Vec<_>>(), [&id("par-2")]);
    // Back again: the fixture and the group start without values.
    engine.update_venue(Venue::build(parts())).unwrap();
    assert_eq!(changed(&mut engine), [(50, 8)]);
}

/// The next venue message must not switch the protection back.
#[test]
fn safety_zone_protection_switch_survives_in_the_venue_of_the_engine() {
    let mut engine = engine();
    engine.set_zone_protection(Scope::Venue, false).unwrap();
    let head = Scope::Fixture(id("head"));
    engine.set_zone_protection(head.clone(), false).unwrap();
    let parts = engine.venue().parts();
    assert!(!parts.safety.zone_protection);
    for fixture in &parts.fixtures {
        assert_eq!(fixture.zone_protection, fixture.id != id("head"));
    }
    let unknown = Scope::Fixture(id("nobody"));
    assert_eq!(
        engine.set_zone_protection(unknown, false),
        Err(Refused::UnknownFixture(id("nobody")))
    );
    let sent = controls(&mut engine);
    let expected = [Scope::Venue, head].map(|scope| Control::ZoneProtection { scope, on: false });
    assert_eq!(sent, expected);
}
