//! What a live value applies to: a fixture, the selection or a group (FR-001).

use std::collections::BTreeSet;

use venue::{Id, Venue};

use crate::mode::Refused;

/// The target of a live value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// One fixture.
    Fixture(Id),
    /// The fixtures selected in the engine.
    Selection,
    /// The members of a group of the venue, at the time of each update (FR-005).
    Group(Id),
}

/// What a set did (FR-003).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Skipped {
    /// The fixtures of the target that stay as they are: without the function, or on a universe
    /// that is not driven.
    pub fixtures: Vec<Id>,
    /// How many fixtures took the value; 0 with no fixture skipped means an empty target.
    pub set: usize,
}

/// The fixtures the operator picked; not saved.
#[derive(Debug, Clone, Default)]
pub(crate) struct Selection(BTreeSet<Id>);

impl Selection {
    /// Adds fixtures; an unknown one refuses all of them.
    pub fn add(&mut self, fixtures: &[Id], venue: &Venue) -> Result<(), Refused> {
        for id in fixtures {
            fixture(venue, id).ok_or_else(|| Refused::UnknownFixture(id.clone()))?;
        }
        self.0.extend(fixtures.iter().cloned());
        Ok(())
    }

    pub fn remove(&mut self, fixtures: &[Id]) {
        for id in fixtures {
            self.0.remove(id);
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Drops the fixtures that are not in the venue.
    pub fn keep_known(&mut self, venue: &Venue) {
        self.0.retain(|id| fixture(venue, id).is_some());
    }

    pub fn iter(&self) -> impl Iterator<Item = &Id> {
        self.0.iter()
    }
}

/// The fixture with this identifier; `Venue::build` sorts them.
pub(crate) fn fixture<'a>(venue: &'a Venue, id: &Id) -> Option<&'a venue::Fixture> {
    let fixtures = &venue.parts().fixtures;
    let index = fixtures.binary_search_by(|f| f.id.cmp(id)).ok()?;
    fixtures.get(index)
}

/// The profile with this identifier.
pub(crate) fn profile<'a>(venue: &'a Venue, id: &Id) -> Option<&'a venue::Profile> {
    let profiles = &venue.parts().profiles;
    let index = profiles.binary_search_by(|p| p.id.cmp(id)).ok()?;
    profiles.get(index)
}

/// The group with this identifier.
pub(crate) fn group<'a>(venue: &'a Venue, id: &Id) -> Option<&'a venue::Group> {
    let groups = &venue.parts().groups;
    let index = groups.binary_search_by(|g| g.id.cmp(id)).ok()?;
    groups.get(index)
}
