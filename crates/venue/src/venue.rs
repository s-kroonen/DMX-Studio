//! The venue: every part, every problem, and which fixtures may have output (research R-4).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::profile::Kind;
use crate::{Fixture, Group, Id, Item, Problem, Profile, Room, Zone};

/// The parts of a venue before the checks. As JSON they are the `Venue` message of the link to the
/// output process (DMX-15 R-3); [`Venue::build`] checks them again there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VenueParts {
    /// Identifier; also the name of the venue folder.
    pub id: Id,
    /// Name for the operator.
    pub name: String,
    /// The venue's copies of its profiles.
    pub profiles: Vec<Profile>,
    /// The fixtures.
    pub fixtures: Vec<Fixture>,
    /// The groups.
    pub groups: Vec<Group>,
    /// The room; `None` when its file is missing or broken: every fixture then has no output.
    pub room: Option<Room>,
    /// The zones; `None` when their file is missing or broken: every fixture then has no output.
    pub zones: Option<Vec<Zone>>,
    /// Zone protection and the blackout stage for faults (DMX-14).
    pub safety: SafetySettings,
}

/// The safety settings of a venue, kept in `venue.json` (DMX-14 FR-017, FR-022).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SafetySettings {
    /// Zone rules act; off only by a person on the host. Off, no zone rule acts on any fixture.
    #[serde(default = "protection_on")]
    pub zone_protection: bool,
    /// The blackout stage a fault uses.
    #[serde(default)]
    pub fault_blackout: BlackoutStage,
    /// Pan and tilt move in steps the head keeps up with (DMX-15 FR-013); off by default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub steps: bool,
}

/// A blackout stage (DMX-14 FR-020, FR-021).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlackoutStage {
    /// Dimmer, shutter and program channels to their off values; the rest held.
    Normal,
    /// Every channel to 0 and the device blackout command.
    #[default]
    Hard,
}

fn protection_on() -> bool {
    true
}

impl Default for SafetySettings {
    fn default() -> Self {
        Self {
            zone_protection: true,
            fault_blackout: BlackoutStage::Hard,
            steps: false,
        }
    }
}

impl SafetySettings {
    /// True for the settings of a new venue: protection on, hard blackout on a fault, no steps.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// A checked venue. It always exists, with its problems listed; fixtures that an error
/// concerns have no output.
#[derive(Debug, Clone)]
pub struct Venue {
    parts: VenueParts,
    problems: Vec<Problem>,
    off: BTreeSet<Id>,
    all_off: bool,
}

impl PartialEq for Venue {
    /// Two venues are equal when their parts are; problems describe how a venue was loaded.
    fn eq(&self, other: &Self) -> bool {
        self.parts == other.parts
    }
}

impl Venue {
    /// Checks every part and lists every problem (FR-011).
    pub fn build(parts: VenueParts) -> Self {
        Self::build_with(parts, Vec::new())
    }

    /// Like [`Venue::build`], with problems already found while loading files.
    pub(crate) fn build_with(mut parts: VenueParts, mut problems: Vec<Problem>) -> Self {
        let mut off = BTreeSet::new();
        let mut all_off = parts.room.is_none() || parts.zones.is_none();
        sort_parts(&mut parts);

        let faulty_profiles = check_profiles(&parts.profiles, &mut problems);
        check_fixtures(&parts, &faulty_profiles, &mut problems, &mut off);
        check_patch(&parts, &mut problems, &mut off);
        check_driven_universe(&parts.fixtures, &mut problems);
        if let Some(room) = &parts.room {
            let room_problems = room.check();
            all_off |= !room_problems.is_empty();
            if room_problems.is_empty() {
                // Only a valid room has an inside; a broken one already switches all off.
                check_outside_room(room, &parts.fixtures, &mut problems);
            }
            problems.extend(room_problems);
        }
        if let Some(zones) = &parts.zones {
            let zone_error = check_zones(zones, &mut problems);
            all_off |= zone_error;
            if !zone_error {
                check_inside_keep_out(&parts, zones, &mut problems);
            }
        }
        if !parts.safety.zone_protection {
            problems.push(Problem::warning(
                Item::Venue,
                "zone protection is off: no zone rule acts on any fixture",
            ));
        }
        let ids: BTreeSet<Id> = parts.fixtures.iter().map(|f| f.id.clone()).collect();
        let mut groups = Vec::new();
        for group in &parts.groups {
            let (settled, group_problems) = group.settle(|m| ids.contains(m));
            problems.extend(group_problems);
            groups.push(settled);
        }
        parts.groups = groups;
        all_off |= check_duplicates(&parts, &mut problems, &mut off);
        Self {
            parts,
            problems,
            off,
            all_off,
        }
    }

    /// The checked parts.
    pub fn parts(&self) -> &VenueParts {
        &self.parts
    }

    /// Every problem found, errors and warnings.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// True when the fixture may receive output. False for an unknown fixture, a fixture an
    /// error concerns, a fixture with a laser profile, and for every fixture while the room or
    /// the zones are missing or faulty. Groups never change it.
    pub fn has_output(&self, fixture: &Id) -> bool {
        if self.all_off || self.off.contains(fixture) {
            return false;
        }
        let Some(found) = self.parts.fixtures.iter().find(|f| &f.id == fixture) else {
            return false;
        };
        self.parts
            .profiles
            .iter()
            .find(|p| p.id == found.profile)
            .is_some_and(|p| p.kind != Kind::Laser)
    }
}

fn sort_parts(parts: &mut VenueParts) {
    parts.profiles.sort_by(|a, b| a.id.cmp(&b.id));
    parts.fixtures.sort_by(|a, b| a.id.cmp(&b.id));
    parts.groups.sort_by(|a, b| a.id.cmp(&b.id));
    if let Some(zones) = &mut parts.zones {
        zones.sort_by(|a, b| a.id.cmp(&b.id));
    }
}

fn check_profiles(profiles: &[Profile], problems: &mut Vec<Problem>) -> BTreeSet<Id> {
    let mut faulty = BTreeSet::new();
    for profile in profiles {
        let found = profile.check();
        if found.iter().any(Problem::is_error) {
            faulty.insert(profile.id.clone());
        }
        problems.extend(found);
    }
    faulty
}

fn check_fixtures(
    parts: &VenueParts,
    faulty_profiles: &BTreeSet<Id>,
    problems: &mut Vec<Problem>,
    off: &mut BTreeSet<Id>,
) {
    for fixture in &parts.fixtures {
        let item = || Item::Fixture(fixture.id.clone());
        let mut found = fixture.check();
        match parts.profiles.iter().find(|p| p.id == fixture.profile) {
            None => found.push(Problem::error(
                item(),
                format!("profile {} does not exist", fixture.profile),
            )),
            Some(_) if faulty_profiles.contains(&fixture.profile) => found.push(Problem::error(
                item(),
                format!("profile {} has errors", fixture.profile),
            )),
            Some(profile) => {
                found.extend(fixture.check_limits(profile));
                let end = span(fixture.address.channel, profile.channel_count).map_or(0, |s| s.1);
                if end > 512 {
                    found.push(Problem::error(
                        item(),
                        format!(
                            "{} channels from channel {} end at channel {end}, past 512",
                            profile.channel_count, fixture.address.channel
                        ),
                    ));
                }
            }
        }
        if found.iter().any(Problem::is_error) {
            off.insert(fixture.id.clone());
        }
        problems.extend(found);
    }
}

/// First and last channel a fixture takes; `None` when its profile has no channels. Never
/// overflows: both values are at most `u16::MAX`.
fn span(start: u16, count: u16) -> Option<(u32, u32)> {
    let last = u32::from(count).checked_sub(1)?;
    Some((u32::from(start), u32::from(start) + last))
}

/// Finds fixtures that share channels in one universe; both get no output (FR-007).
fn check_patch(parts: &VenueParts, problems: &mut Vec<Problem>, off: &mut BTreeSet<Id>) {
    let counts: BTreeMap<&Id, u16> = parts
        .profiles
        .iter()
        .map(|p| (&p.id, p.channel_count))
        .collect();
    let mut spans: Vec<(u16, u32, u32, &Fixture)> = parts
        .fixtures
        .iter()
        .filter_map(|f| {
            let (start, end) = span(f.address.channel, *counts.get(&f.profile)?)?;
            Some((f.address.universe, start, end, f))
        })
        .collect();
    spans.sort_by(|a, b| (a.0, a.1, &a.3.id).cmp(&(b.0, b.1, &b.3.id)));
    // Sweep in channel order: the fixture reaching furthest so far is the one a later fixture
    // overlaps first. Each overlapping fixture gets one problem; every fixture involved is off.
    let mut reach: Option<(u16, u32, &Fixture)> = None;
    for &(universe, start, end, fixture) in &spans {
        match reach {
            Some((u, last, holder)) if u == universe && start <= last => {
                problems.push(Problem::error(
                    Item::Fixture(fixture.id.clone()),
                    format!(
                        "shares channels {start} to {} of universe {universe} with fixture {}",
                        end.min(last),
                        holder.id
                    ),
                ));
                off.insert(fixture.id.clone());
                off.insert(holder.id.clone());
                if end > last {
                    reach = Some((universe, end, fixture));
                }
            }
            _ => reach = Some((universe, end, fixture)),
        }
    }
}

fn check_outside_room(room: &Room, fixtures: &[Fixture], problems: &mut Vec<Problem>) {
    for fixture in fixtures {
        if !room.contains(fixture.position) {
            problems.push(Problem::warning(
                Item::Fixture(fixture.id.clone()),
                "position is outside the room",
            ));
        }
    }
}

/// The one universe the output drives: the DMX4ALL interface has one (DMX-14).
pub const DRIVEN_UNIVERSE: u16 = 1;

/// A warning per fixture on a universe the output does not drive: it gets no output at all.
fn check_driven_universe(fixtures: &[Fixture], problems: &mut Vec<Problem>) {
    for fixture in fixtures {
        let universe = fixture.address.universe;
        if universe != DRIVEN_UNIVERSE {
            problems.push(Problem::warning(
                Item::Fixture(fixture.id.clone()),
                format!(
                    "universe {universe} has no output: only universe {DRIVEN_UNIVERSE} is driven"
                ),
            ));
        }
    }
}

/// How close to a keep-out zone a fixture may hang before the venue warns, in metres.
const KEEP_OUT_MARGIN_M: f64 = 0.05;

/// A warning per fixture that hangs inside a keep-out zone or within 5 cm of it: every beam
/// starts in the zone, so the check keeps that light dark (owner, 2026-12-09). A dark zone acts
/// as keep-out for a fixture without a dimmer or shutter dark value.
fn check_inside_keep_out(parts: &VenueParts, zones: &[Zone], problems: &mut Vec<Problem>) {
    for fixture in &parts.fixtures {
        let can_go_dark = parts
            .profiles
            .iter()
            .find(|p| p.id == fixture.profile)
            .is_some_and(Profile::has_dimmer_or_shutter_dark);
        for zone in zones {
            let keeps_out = match zone.rule() {
                crate::Rule::KeepOut | crate::Rule::Both => true,
                crate::Rule::Dark => !can_go_dark,
            };
            if keeps_out && zone.near(fixture.position, KEEP_OUT_MARGIN_M) {
                problems.push(Problem::warning(
                    Item::Fixture(fixture.id.clone()),
                    format!(
                        "hangs inside or within 5 cm of keep-out zone {}: its beam starts in the zone, so the light stays dark",
                        zone.name
                    ),
                ));
            }
        }
    }
}

/// Returns true when a zone has an error: a broken zone cannot protect anything.
fn check_zones(zones: &[Zone], problems: &mut Vec<Problem>) -> bool {
    let mut any_error = false;
    for zone in zones {
        let found = zone.check();
        any_error |= found.iter().any(Problem::is_error);
        problems.extend(found);
    }
    any_error
}

/// Identifiers used twice. Profiles, fixtures and zones give errors; a zone used twice switches
/// every fixture off, like any zone error (returns true then). Groups give a warning, since a
/// group never changes output (FR-009).
fn check_duplicates(
    parts: &VenueParts,
    problems: &mut Vec<Problem>,
    off: &mut BTreeSet<Id>,
) -> bool {
    let duplicates = |ids: Vec<&Id>| -> BTreeSet<Id> {
        let mut seen = BTreeSet::new();
        ids.into_iter()
            .filter(|id| !seen.insert(*id))
            .cloned()
            .collect()
    };
    for id in duplicates(parts.profiles.iter().map(|p| &p.id).collect()) {
        problems.push(Problem::error(
            Item::Profile(id.clone()),
            "identifier is used twice",
        ));
        for fixture in parts.fixtures.iter().filter(|f| f.profile == id) {
            off.insert(fixture.id.clone());
        }
    }
    for id in duplicates(parts.fixtures.iter().map(|f| &f.id).collect()) {
        problems.push(Problem::error(
            Item::Fixture(id.clone()),
            "identifier is used twice",
        ));
        off.insert(id);
    }
    for id in duplicates(parts.groups.iter().map(|g| &g.id).collect()) {
        problems.push(Problem::warning(
            Item::Group(id),
            "identifier is used twice",
        ));
    }
    let zone_ids = parts.zones.iter().flatten().map(|z| &z.id).collect();
    let zones_twice = duplicates(zone_ids);
    for id in &zones_twice {
        problems.push(Problem::error(
            Item::Zone(id.clone()),
            "identifier is used twice",
        ));
    }
    !zones_twice.is_empty()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::fixture::tests::fixture;
    use crate::profile::tests::moving_head_14ch;
    use crate::room::tests::v1_room;
    use crate::zone::tests::box_zone;
    use crate::zone::{Rule, StoredRule};

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    const MH: &str = "generic-rgbw-moving-head-14ch";

    /// The three-fixture venue of the v1 file, by hand (two moving heads at 1 and 15).
    pub(crate) fn small_venue() -> VenueParts {
        let mut a = fixture("fx-a", MH, 1);
        a.position.x = 0.9;
        let b = fixture("fx-b", MH, 15);
        VenueParts {
            id: id("papa-kamer"),
            name: "Papa kamer".into(),
            profiles: vec![moving_head_14ch()],
            fixtures: vec![a, b],
            groups: vec![Group {
                id: id("all"),
                name: "All lights".into(),
                color: "#ff0000".into(),
                fixtures: vec![id("fx-a"), id("fx-b")],
            }],
            room: Some(v1_room()),
            zones: Some(vec![box_zone("door", StoredRule::Known(Rule::KeepOut))]),
            safety: SafetySettings::default(),
        }
    }

    fn errors(venue: &Venue) -> usize {
        venue.problems().iter().filter(|p| p.is_error()).count()
    }

    #[test]
    fn small_venue_has_no_problems_and_output() {
        let venue = Venue::build(small_venue());
        assert_eq!(venue.problems(), []);
        assert!(venue.has_output(&id("fx-a")) && venue.has_output(&id("fx-b")));
        assert!(!venue.has_output(&id("unknown")));
    }

    #[test]
    fn three_faults_are_all_listed_and_the_venue_still_builds() {
        let mut parts = small_venue();
        parts.fixtures[0].orientation.yaw_deg = 999.0;
        parts.fixtures[1].profile = id("missing");
        parts.zones = Some(vec![box_zone("z", StoredRule::Missing)]);
        let venue = Venue::build(parts);
        assert_eq!(errors(&venue), 2);
        assert_eq!(venue.problems().len(), 3);
        assert_eq!(venue.parts().fixtures.len(), 2);
    }

    #[test]
    fn safety_patch_overlap_switches_both_fixtures_off() {
        let mut parts = small_venue();
        parts.fixtures[1].address.channel = 10;
        let venue = Venue::build(parts);
        let errors: Vec<&Problem> = venue.problems().iter().filter(|p| p.is_error()).collect();
        assert_eq!(errors.len(), 1, "{errors:?}");
        let text = errors[0].to_string();
        assert!(
            text.contains("channels 10 to 14") && text.contains("fx-a") && text.contains("fx-b"),
            "{text}"
        );
        assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_every_overlapping_fixture_is_off_and_listed_once() {
        let mut parts = small_venue();
        // A at 1-14, C at 2-100 (a wider profile), B at 10-23, D at 200-213: A, B, C overlap.
        let mut wide = moving_head_14ch();
        wide.id = id("wide");
        wide.channel_count = 99;
        parts.profiles.push(wide);
        let mut c = fixture("fx-c", "wide", 2);
        c.address.channel = 2;
        parts.fixtures.push(c);
        parts.fixtures[1].address.channel = 10;
        parts.fixtures.push(fixture("fx-d", MH, 200));
        let venue = Venue::build(parts);
        for f in ["fx-a", "fx-b", "fx-c"] {
            assert!(!venue.has_output(&id(f)), "{f}");
        }
        assert!(venue.has_output(&id("fx-d")));
        let overlaps = venue
            .problems()
            .iter()
            .filter(|p| p.reason.contains("shares channels"))
            .count();
        assert_eq!(overlaps, 2, "{:?}", venue.problems());
    }

    #[test]
    fn many_fixtures_on_one_channel_give_one_problem_each_quickly() {
        let mut parts = small_venue();
        parts.fixtures = (0..20_000)
            .map(|i| fixture(&format!("fx-{i}"), MH, 1))
            .collect();
        parts.groups.clear();
        let start = std::time::Instant::now();
        let venue = Venue::build(parts);
        assert!(
            venue.problems().len() <= 20_000,
            "{}",
            venue.problems().len()
        );
        assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
    }

    #[test]
    fn safety_patch_past_512_switches_fixture_off() {
        let mut parts = small_venue();
        parts.fixtures[1].address.channel = 500;
        let venue = Venue::build(parts);
        assert!(venue.problems().iter().any(|p| p.reason.contains("513")));
        assert!(!venue.has_output(&id("fx-b")) && venue.has_output(&id("fx-a")));
    }

    #[test]
    fn safety_zero_channels_at_channel_0_is_an_error_not_a_panic() {
        let mut parts = small_venue();
        parts.profiles[0].channel_count = 0;
        parts.fixtures[0].address.channel = 0;
        let venue = Venue::build(parts);
        assert!(errors(&venue) >= 2, "{:?}", venue.problems());
        assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
    }

    #[test]
    fn patch_same_channel_other_universe_is_fine() {
        let mut parts = small_venue();
        parts.fixtures[1].address = crate::RawAddress {
            universe: 2,
            channel: 1,
        };
        let venue = Venue::build(parts);
        assert_eq!(errors(&venue), 0);
        assert!(venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_fixture_with_missing_profile_has_no_output() {
        let mut parts = small_venue();
        parts.fixtures[0].profile = id("missing");
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-a")) && venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_faulty_profile_switches_its_fixtures_off() {
        let mut parts = small_venue();
        parts.profiles[0].dark.clear();
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_faulty_fixture_value_switches_it_off() {
        let mut parts = small_venue();
        parts.fixtures[0].position.z = f64::NAN;
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-a")) && venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_broken_room_switches_all_off() {
        let mut parts = small_venue();
        if let Some(room) = &mut parts.room {
            room.floor.truncate(2);
        }
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_missing_room_or_zones_switches_all_off() {
        for change in [
            |p: &mut VenueParts| p.room = None,
            |p: &mut VenueParts| p.zones = None,
        ] {
            let mut parts = small_venue();
            change(&mut parts);
            let venue = Venue::build(parts);
            assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
        }
    }

    #[test]
    fn safety_zero_volume_zone_switches_all_off() {
        let mut parts = small_venue();
        let mut zone = box_zone("z", StoredRule::Known(Rule::Dark));
        zone.shape = crate::Shape::Prism {
            floor: Vec::new(),
            z_min: 0.0,
            z_max: 1.0,
        };
        parts.zones = Some(vec![zone]);
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-a")));
    }

    #[test]
    fn safety_zone_on_one_line_switches_all_off() {
        let mut parts = small_venue();
        let mut zone = box_zone("z", StoredRule::Known(Rule::Dark));
        let pt = |x: f64| crate::Point2 { x, y: 0.0 };
        zone.shape = crate::Shape::Prism {
            floor: vec![pt(0.0), pt(1.0), pt(2.0)],
            z_min: 0.0,
            z_max: 1.0,
        };
        parts.zones = Some(vec![zone]);
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_laser_fixture_has_no_output() {
        let mut parts = small_venue();
        let mut laser = moving_head_14ch();
        laser.id = id("generic-laser-8ch");
        laser.kind = Kind::Laser;
        parts.profiles.push(laser);
        parts.fixtures[1].profile = id("generic-laser-8ch");
        let venue = Venue::build(parts);
        assert_eq!(errors(&venue), 0);
        assert!(!venue.has_output(&id("fx-b")) && venue.has_output(&id("fx-a")));
    }

    #[test]
    fn group_problems_never_change_output() {
        let mut parts = small_venue();
        parts.groups[0].fixtures.push(id("gone"));
        parts.groups[0].color = "red".into();
        let venue = Venue::build(parts);
        assert_eq!(errors(&venue), 0);
        assert_eq!(venue.parts().groups[0].fixtures, [id("fx-a"), id("fx-b")]);
        assert!(venue.has_output(&id("fx-a")) && venue.has_output(&id("fx-b")));
    }

    #[test]
    fn fixture_outside_the_room_is_a_warning_and_keeps_output() {
        let mut parts = small_venue();
        parts.fixtures[0].position.x = 9.0;
        let venue = Venue::build(parts);
        let problem = &venue.problems()[0];
        assert!(!problem.is_error() && problem.item == Item::Fixture(id("fx-a")));
        assert!(venue.has_output(&id("fx-a")));
    }

    #[test]
    fn safety_duplicate_identifiers_are_reported() {
        let mut parts = small_venue();
        parts.fixtures[1].id = id("fx-a");
        parts.fixtures[1].address.universe = 2;
        parts.profiles.push(moving_head_14ch());
        parts.groups.push(parts.groups[0].clone());
        let zone = box_zone("door", StoredRule::Known(Rule::Dark));
        if let Some(zones) = &mut parts.zones {
            zones.push(zone);
        }
        let venue = Venue::build(parts);
        let twice: Vec<&Problem> = venue
            .problems()
            .iter()
            .filter(|p| p.reason.contains("used twice"))
            .collect();
        assert_eq!(twice.len(), 4);
        for p in &twice {
            let is_group = matches!(p.item, Item::Group(_));
            assert_eq!(p.is_error(), !is_group, "{p}");
        }
        assert!(!venue.has_output(&id("fx-a")));
    }

    #[test]
    fn safety_profile_used_twice_switches_its_fixtures_off() {
        let mut parts = small_venue();
        let mut other = moving_head_14ch();
        other.id = id("other");
        parts.profiles.push(other.clone());
        parts.profiles.push(other);
        parts.fixtures.push(fixture("fx-c", "other", 100));
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-c")));
        assert!(venue.has_output(&id("fx-a")) && venue.has_output(&id("fx-b")));
    }

    #[test]
    fn safety_fixture_used_twice_switches_it_off() {
        let mut parts = small_venue();
        let mut twin = fixture("fx-b", MH, 100);
        twin.address.universe = 2;
        parts.fixtures.push(twin);
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-b")));
        assert!(venue.has_output(&id("fx-a")));
    }

    #[test]
    fn safety_zone_used_twice_switches_all_off() {
        let mut parts = small_venue();
        let zone = box_zone("door", StoredRule::Known(Rule::Dark));
        if let Some(zones) = &mut parts.zones {
            zones.push(zone);
        }
        let venue = Venue::build(parts);
        assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
    }

    #[test]
    fn group_used_twice_keeps_output() {
        let mut parts = small_venue();
        parts.groups.push(parts.groups[0].clone());
        let venue = Venue::build(parts);
        assert_eq!(errors(&venue), 0, "{:?}", venue.problems());
        assert!(venue.has_output(&id("fx-a")) && venue.has_output(&id("fx-b")));
    }

    #[test]
    fn equality_ignores_order_and_problems() {
        let mut reversed = small_venue();
        reversed.fixtures.reverse();
        assert_eq!(Venue::build(reversed), Venue::build(small_venue()));
    }
}
