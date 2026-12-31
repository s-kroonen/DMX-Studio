//! Priority layers and the slot table (FR-006, FR-007, research R-6).
//!
//! A layer keeps each value once, on a fixture or on a group, with a change number. The table is
//! rebuilt when a value, a clear or the venue changes: the layers from low to high, and within a
//! layer the values in the order of their change, so per slot the highest layer wins and in it
//! the last change.

use std::collections::BTreeMap;

use venue::{DRIVEN_UNIVERSE, Id, Venue};

use crate::SLOTS;
use crate::target::{fixture, group, profile};
use crate::value::Key;

/// The layer of live control.
pub(crate) const LIVE: usize = 0;

/// A second layer above live control, for the tests of FR-006.
#[cfg(feature = "test-layer")]
pub(crate) const TEST: usize = 1;

const COUNT: usize = if cfg!(feature = "test-layer") { 2 } else { 1 };

/// Where a value is stored. A selection stores one value per fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Place {
    Fixture(Id),
    Group(Id),
}

#[derive(Debug, Clone)]
struct Value {
    place: Place,
    key: Key,
    value: u16,
    change: u64,
}

#[derive(Debug, Clone, Default)]
struct Layer {
    values: Vec<Value>,
    /// Fixtures cleared while a group still holds a value: older values no longer reach them.
    cleared: BTreeMap<Id, u64>,
}

/// The layers of every source.
#[derive(Debug, Clone, Default)]
pub(crate) struct Layers {
    layers: [Layer; COUNT],
    changes: u64,
}

impl Layers {
    fn next_change(&mut self) -> u64 {
        self.changes += 1;
        self.changes
    }

    /// Stores a value; it replaces the earlier one of the same place and function.
    pub fn set(&mut self, layer: usize, place: Place, key: Key, value: u16) {
        let change = self.next_change();
        let values = &mut self.layers[layer].values;
        values.retain(|v| v.place != place || v.key != key);
        values.push(Value {
            place,
            key,
            value,
            change,
        });
    }

    /// Takes the values of the live layer away from these fixtures.
    pub fn clear_fixtures(&mut self, fixtures: &[Id]) {
        let change = self.next_change();
        let live = &mut self.layers[LIVE];
        live.values
            .retain(|v| !matches!(&v.place, Place::Fixture(id) if fixtures.contains(id)));
        live.cleared
            .extend(fixtures.iter().map(|id| (id.clone(), change)));
        live.forget_old_clears();
    }

    /// Takes the values of a group out of the live layer.
    pub fn clear_group(&mut self, id: &Id) {
        let live = &mut self.layers[LIVE];
        live.values.retain(|v| v.place != Place::Group(id.clone()));
        live.forget_old_clears();
    }

    /// Drops the values of fixtures and groups the venue no longer has (FR-017).
    pub fn keep_known(&mut self, venue: &Venue) {
        for layer in &mut self.layers {
            layer.values.retain(|v| match &v.place {
                Place::Fixture(id) => fixture(venue, id).is_some(),
                Place::Group(id) => group(venue, id).is_some(),
            });
            layer.cleared.retain(|id, _| fixture(venue, id).is_some());
            layer.forget_old_clears();
        }
    }

    /// The slot table for this venue: slot 0 is channel 1. A channel no layer sets holds its
    /// profile default (FR-007); a slot of no fixture is 0.
    pub fn table(&self, venue: &Venue) -> [u8; SLOTS] {
        let mut slots = [0; SLOTS];
        for fixture in &venue.parts().fixtures {
            let Some(profile) = profile(venue, &fixture.profile) else {
                continue;
            };
            for channel in &profile.channels {
                let default = u8::try_from(channel.default).unwrap_or(0);
                put(&mut slots, fixture, channel.number, default);
            }
        }
        for layer in &self.layers {
            // In the order of their change: `set` always adds at the end.
            for value in &layer.values {
                match &value.place {
                    Place::Fixture(id) => layer.apply(value, id, venue, &mut slots),
                    Place::Group(id) => {
                        let members = group(venue, id).map(|g| g.fixtures.as_slice());
                        for id in members.unwrap_or_default() {
                            layer.apply(value, id, venue, &mut slots);
                        }
                    }
                }
            }
        }
        slots
    }
}

impl Layer {
    /// A clear matters only for the values of groups that are older than it.
    fn forget_old_clears(&mut self) {
        let oldest = self
            .values
            .iter()
            .filter(|v| matches!(v.place, Place::Group(_)))
            .map(|v| v.change)
            .min();
        self.cleared
            .retain(|_, change| oldest.is_some_and(|oldest| oldest < *change));
    }

    fn apply(&self, value: &Value, id: &Id, venue: &Venue, slots: &mut [u8; SLOTS]) {
        if self.cleared.get(id).is_some_and(|c| *c > value.change) {
            return;
        }
        let Some(fixture) = fixture(venue, id) else {
            return;
        };
        if let Some(profile) = profile(venue, &fixture.profile) {
            value.key.channels(profile, value.value, |channel, value| {
                put(slots, fixture, channel, value);
            });
        }
    }
}

/// The slot of a profile channel; `None` outside the driven universe.
pub(crate) fn slot(fixture: &venue::Fixture, channel: u16) -> Option<usize> {
    if fixture.address.universe != DRIVEN_UNIVERSE {
        return None;
    }
    let first = usize::from(fixture.address.channel).checked_sub(1)?;
    let slot = first + usize::from(channel).checked_sub(1)?;
    (slot < SLOTS).then_some(slot)
}

fn put(slots: &mut [u8; SLOTS], fixture: &venue::Fixture, channel: u16, value: u8) {
    if let Some(slot) = slot(fixture, channel) {
        slots[slot] = value;
    }
}
