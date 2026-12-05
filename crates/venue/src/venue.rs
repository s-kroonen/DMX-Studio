//! The venue: every part, every problem, and which fixtures may have output (research R-4).

use std::collections::{BTreeMap, BTreeSet};

use crate::profile::Kind;
use crate::{Fixture, Group, Id, Item, Problem, Profile, Room, Zone};

/// The parts of a venue before the checks.
#[derive(Debug, Clone, PartialEq)]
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
        if let Some(room) = &parts.room {
            let room_problems = room.check();
            all_off |= !room_problems.is_empty();
            problems.extend(room_problems);
            check_outside_room(room, &parts.fixtures, &mut problems);
        }
        if let Some(zones) = &parts.zones {
            all_off |= check_zones(zones, &mut problems);
        }
        let ids: BTreeSet<Id> = parts.fixtures.iter().map(|f| f.id.clone()).collect();
        let mut groups = Vec::new();
        for group in &parts.groups {
            let (settled, group_problems) = group.settle(|m| ids.contains(m));
            problems.extend(group_problems);
            groups.push(settled);
        }
        parts.groups = groups;
        check_duplicates(&parts, &mut problems, &mut off);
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
        if !found.is_empty() {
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
                let end = u32::from(fixture.address.channel) + u32::from(profile.channel_count) - 1;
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

/// Finds fixtures that share channels in one universe; both get no output (FR-007).
fn check_patch(parts: &VenueParts, problems: &mut Vec<Problem>, off: &mut BTreeSet<Id>) {
    let counts: BTreeMap<&Id, u16> = parts
        .profiles
        .iter()
        .map(|p| (&p.id, p.channel_count))
        .collect();
    let spans: Vec<(&Fixture, u16, u32, u32)> = parts
        .fixtures
        .iter()
        .filter_map(|f| {
            let count = counts.get(&f.profile)?;
            let start = u32::from(f.address.channel);
            Some((f, f.address.universe, start, start + u32::from(*count) - 1))
        })
        .collect();
    for (i, (a, universe_a, start_a, end_a)) in spans.iter().enumerate() {
        for (b, universe_b, start_b, end_b) in &spans[i + 1..] {
            if universe_a == universe_b && start_a <= end_b && start_b <= end_a {
                problems.push(Problem::error(
                    Item::Fixture(a.id.clone()),
                    format!(
                        "shares channels {} to {} of universe {universe_a} with fixture {}",
                        start_a.max(start_b),
                        end_a.min(end_b),
                        b.id
                    ),
                ));
                off.insert(a.id.clone());
                off.insert(b.id.clone());
            }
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

fn check_duplicates(parts: &VenueParts, problems: &mut Vec<Problem>, off: &mut BTreeSet<Id>) {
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
    for id in duplicates(zone_ids) {
        problems.push(Problem::warning(Item::Zone(id), "identifier is used twice"));
    }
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
        let problem = venue.problems().iter().find(|p| p.is_error()).unwrap();
        assert!(problem.reason.contains("channels 10 to 14") && problem.reason.contains("fx-b"));
        assert!(!venue.has_output(&id("fx-a")) && !venue.has_output(&id("fx-b")));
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
        let twice = venue
            .problems()
            .iter()
            .filter(|p| p.reason.contains("used twice"));
        assert_eq!(twice.count(), 4);
        assert!(!venue.has_output(&id("fx-a")));
    }

    #[test]
    fn equality_ignores_order_and_problems() {
        let mut reversed = small_venue();
        reversed.fixtures.reverse();
        assert_eq!(Venue::build(reversed), Venue::build(small_venue()));
    }
}
