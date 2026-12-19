//! What the check needs of a venue, built once per venue so a frame does not allocate
//! (research R-8, R-12).

use std::ops::Range;

use aim::Head;
use venue::{Fixture, Id, Profile, ProgramKind, Shape, Venue};

use crate::blackout::Stage;
use crate::frame::SLOTS;
use crate::report::Cause;

/// The universe a check covers: the one the output drives. Fixtures patched on another universe
/// are not part of this check's frame; the venue warns about them.
pub(crate) const UNIVERSE: u16 = venue::DRIVEN_UNIVERSE;

/// What a zone asks of one fixture (research R-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Rule {
    /// The beam may never enter, lit or dark.
    pub keep_out: bool,
    /// The light is off whenever the beam can be inside.
    pub dark: bool,
}

/// Whether a fixture may have output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Use {
    /// It may.
    On,
    /// The venue switched it off.
    Off,
    /// It counts as unsafe.
    Unsafe(Cause),
}

/// The slots of a pan or tilt axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AxisSlots {
    pub coarse: usize,
    pub fine: Option<usize>,
    /// The channel limits of the coarse and the fine slot (FR-002); 0 to 255 without a limit or
    /// a fine channel.
    pub limits: [(u8, u8); 2],
}

impl AxisSlots {
    /// The axis value in a frame: 16 bit with a fine channel, 8 bit without.
    pub fn read(self, slots: &[u8; SLOTS]) -> u16 {
        match self.fine {
            Some(fine) => u16::from_be_bytes([slots[self.coarse], slots[fine]]),
            None => u16::from(slots[self.coarse]),
        }
    }

    /// Writes an axis value; without a fine channel the value is at most 255 (aim's `to_dmx`).
    pub fn write(self, slots: &mut [u8; SLOTS], value: u16) {
        match self.fine {
            Some(fine) => {
                let [coarse, low] = value.to_be_bytes();
                slots[self.coarse] = coarse;
                slots[fine] = low;
            }
            None => slots[self.coarse] = u8::try_from(value).unwrap_or(u8::MAX),
        }
    }

    /// The lowest and highest axis value within the channel limits.
    pub fn range(self) -> (u16, u16) {
        let [(coarse_min, coarse_max), (fine_min, fine_max)] = self.limits;
        match self.fine {
            Some(_) => (
                u16::from_be_bytes([coarse_min, fine_min]),
                u16::from_be_bytes([coarse_max, fine_max]),
            ),
            None => (u16::from(coarse_min), u16::from(coarse_max)),
        }
    }

    /// The axis value with each of its channels held to its limit.
    pub fn limit(self, value: u16) -> u16 {
        let clamp = |byte: u8, (min, max): (u8, u8)| byte.clamp(min, max.max(min));
        let [coarse, fine] = self.limits;
        match self.fine {
            Some(_) => {
                let [high, low] = value.to_be_bytes();
                u16::from_be_bytes([clamp(high, coarse), clamp(low, fine)])
            }
            None => u16::from(clamp(u8::try_from(value).unwrap_or(u8::MAX), coarse)),
        }
    }

    /// The slots of the axis.
    pub fn slots(self) -> impl Iterator<Item = usize> {
        std::iter::once(self.coarse).chain(self.fine)
    }
}

/// A channel with program ranges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProgramSlot {
    pub slot: usize,
    /// The value that starts nothing; `None` only on a profile with errors.
    pub off: Option<u8>,
    /// Each range with what it starts.
    pub ranges: Vec<(u16, u16, ProgramKind)>,
}

impl ProgramSlot {
    /// What a value starts, if anything.
    pub fn starts(&self, value: u8) -> Option<ProgramKind> {
        let value = u16::from(value);
        self.ranges
            .iter()
            .find(|(min, max, _)| (*min..=*max).contains(&value))
            .map(|r| r.2)
    }
}

/// One fixture of the universe.
#[derive(Debug, Clone)]
pub(crate) struct FixtureTable {
    pub id: Id,
    pub name: String,
    /// Its profile as the venue holds it, compared by content across a venue change (owner,
    /// 2026-12-18); `None` when the profile is missing.
    pub profile: Option<Profile>,
    /// Its slots; empty when its profile or address is unusable.
    pub slots: Range<usize>,
    pub usage: Use,
    /// The placed head; `Some` exactly when `usage` is `On`.
    pub head: Option<Head>,
    pub pan: Option<AxisSlots>,
    pub tilt: Option<AxisSlots>,
    /// Dark values by slot.
    pub dark: Vec<(usize, u8)>,
    pub programs: Vec<ProgramSlot>,
    /// A dark value sits on a dimmer or shutter channel (FR-013).
    pub can_go_dark: bool,
    /// The fixture's own zone protection, as stored in the venue.
    pub protection: bool,
    /// Pan and tilt speed from the profile, degrees per second.
    pub pan_speed: Option<f64>,
    pub tilt_speed: Option<f64>,
    /// Full travel time when the profile has no speed.
    pub default_wait_ms: u32,
    /// From the dark value to a dark light; 0 when the profile has none.
    pub dimmer_response_ms: u32,
    /// What each zone asks of this fixture, before zone protection.
    pub rules: Vec<Rule>,
}

/// One zone of the venue.
#[derive(Debug, Clone)]
pub(crate) struct ZoneTable {
    pub id: Id,
    pub name: String,
    pub shape: Shape,
}

/// Everything the check needs of one venue.
#[derive(Debug, Clone)]
pub(crate) struct Tables {
    pub fixtures: Vec<FixtureTable>,
    pub zones: Vec<ZoneTable>,
    /// The fixture of each slot.
    pub owner: [Option<usize>; SLOTS],
    /// The lowest and highest value of each slot: the fixture limit, else the profile limit,
    /// else 0 to 255.
    pub limits: [(u8, u8); SLOTS],
    /// The venue's zone protection, as stored.
    pub protection: bool,
    pub fault_stage: Stage,
}

fn byte(value: u16) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl Tables {
    pub fn new(venue: &Venue) -> Self {
        let parts = venue.parts();
        let zones: Vec<ZoneTable> = parts
            .zones
            .iter()
            .flatten()
            .map(|z| ZoneTable {
                id: z.id.clone(),
                name: z.name.clone(),
                shape: z.shape.clone(),
            })
            .collect();
        let zone_rules: Vec<venue::Rule> = parts.zones.iter().flatten().map(|z| z.rule()).collect();
        let mut tables = Self {
            fixtures: Vec::new(),
            zones,
            owner: [None; SLOTS],
            limits: [(0, u8::MAX); SLOTS],
            protection: parts.safety.zone_protection,
            fault_stage: parts.safety.fault_blackout.into(),
        };
        for fixture in &parts.fixtures {
            if fixture.address.universe != UNIVERSE {
                continue;
            }
            let profile = parts.profiles.iter().find(|p| p.id == fixture.profile);
            let table = tables.fixture_table(venue, fixture, profile, &zone_rules);
            tables.fixtures.push(table);
        }
        tables
    }

    /// The table of one fixture; its slots and channel limits go into the frame tables.
    fn fixture_table(
        &mut self,
        venue: &Venue,
        fixture: &Fixture,
        profile: Option<&Profile>,
        zone_rules: &[venue::Rule],
    ) -> FixtureTable {
        let index = self.fixtures.len();
        let start = usize::from(fixture.address.channel).saturating_sub(1);
        let count = profile.map_or(1, |p| usize::from(p.channel_count));
        let slots = if fixture.address.channel >= 1 && count >= 1 && start + count <= SLOTS {
            start..start + count
        } else {
            0..0
        };
        let usage = match profile {
            None => Use::Unsafe(Cause::NoProfile),
            Some(_) if !venue.has_output(&fixture.id) => Use::Off,
            Some(_) => Use::On,
        };
        let head = match (usage, profile) {
            (Use::On, Some(profile)) => Head::new(fixture, profile).ok(),
            _ => None,
        };
        let usage = match (usage, head) {
            (Use::On, None) => Use::Unsafe(Cause::NotANumber),
            (usage, _) => usage,
        };
        for slot in slots.clone() {
            self.owner[slot].get_or_insert(index);
        }
        let mut table = FixtureTable {
            id: fixture.id.clone(),
            name: fixture.name.clone(),
            profile: profile.cloned(),
            slots,
            usage,
            head,
            pan: None,
            tilt: None,
            dark: Vec::new(),
            programs: Vec::new(),
            can_go_dark: false,
            protection: fixture.zone_protection,
            pan_speed: None,
            tilt_speed: None,
            default_wait_ms: fixture.default_wait_ms,
            dimmer_response_ms: 0,
            rules: Vec::new(),
        };
        if let Some(profile) = profile {
            self.apply_limits(&table.slots, fixture, profile);
            Self::apply_dark(&mut table, profile);
            table.programs = program_slots(&table.slots, profile);
            table.pan = axis_slots(&table.slots, profile.pan.as_ref(), &self.limits);
            table.tilt = axis_slots(&table.slots, profile.tilt.as_ref(), &self.limits);
            table.can_go_dark = profile.has_dimmer_or_shutter_dark();
            table.pan_speed = profile.motion.and_then(|m| m.pan_deg_per_s);
            table.tilt_speed = profile.motion.and_then(|m| m.tilt_deg_per_s);
            table.dimmer_response_ms = profile.dimmer_response_ms.unwrap_or(0);
        }
        table.rules = zone_rules
            .iter()
            .map(|rule| effective_rule(*rule, table.can_go_dark))
            .collect();
        table
    }

    /// Channel limits: the profile limit, narrowed by the fixture limit.
    fn apply_limits(&mut self, slots: &Range<usize>, fixture: &Fixture, profile: &Profile) {
        for channel in &profile.channels {
            if let (Some(slot), Some(limit)) = (slot_in(slots, channel.number), channel.limit) {
                self.limits[slot] = (byte(limit.min), byte(limit.max));
            }
        }
        for limit in &fixture.limits {
            if let Some(slot) = slot_in(slots, limit.channel) {
                let (low, high) = self.limits[slot];
                self.limits[slot] = (low.max(byte(limit.min)), high.min(byte(limit.max)));
            }
        }
    }

    /// Dark values of the fixture.
    fn apply_dark(table: &mut FixtureTable, profile: &Profile) {
        for dark in &profile.dark {
            let (Some(slot), Ok(value)) = (
                slot_in(&table.slots, dark.channel),
                u8::try_from(dark.value),
            ) else {
                continue;
            };
            table.dark.push((slot, value));
        }
    }

    /// The index of a fixture by its identifier.
    pub fn index_of(&self, id: &Id) -> Option<usize> {
        self.fixtures.iter().position(|f| &f.id == id)
    }
}

/// The slot of a channel of a fixture, counted from 1, if it lies in the fixture's slots.
fn slot_in(slots: &Range<usize>, channel: u16) -> Option<usize> {
    let offset = usize::from(channel).checked_sub(1)?;
    (offset < slots.len()).then_some(slots.start + offset)
}

/// The program channels of a fixture, each with its off value and program ranges.
fn program_slots(slots: &Range<usize>, profile: &Profile) -> Vec<ProgramSlot> {
    let mut channels: Vec<u16> = profile.program_ranges.iter().map(|r| r.channel).collect();
    channels.sort_unstable();
    channels.dedup();
    channels
        .into_iter()
        .filter_map(|channel| {
            Some(ProgramSlot {
                slot: slot_in(slots, channel)?,
                off: profile.program_off_value(channel),
                ranges: profile
                    .program_ranges
                    .iter()
                    .filter(|r| r.channel == channel)
                    .map(|r| (r.min, r.max, r.kind))
                    .collect(),
            })
        })
        .collect()
}

/// The slots of a pan or tilt axis with their channel limits; none when a channel lies outside
/// the fixture's slots.
fn axis_slots(
    slots: &Range<usize>,
    axis: Option<&venue::Axis>,
    limits: &[(u8, u8); SLOTS],
) -> Option<AxisSlots> {
    let axis = axis?;
    let coarse = slot_in(slots, axis.coarse)?;
    let fine = match axis.fine {
        Some(fine) => Some(slot_in(slots, fine)?),
        None => None,
    };
    Some(AxisSlots {
        coarse,
        fine,
        limits: [
            limits[coarse],
            fine.map_or((0, u8::MAX), |fine| limits[fine]),
        ],
    })
}

/// The rule of a zone for one fixture: `both` keeps out and darkens; a fixture that cannot go
/// dark with a dimmer or shutter turns `dark` into `both` (FR-007, FR-013, research R-5).
pub(crate) fn effective_rule(rule: venue::Rule, can_go_dark: bool) -> Rule {
    match rule {
        venue::Rule::Dark if can_go_dark => Rule {
            keep_out: false,
            dark: true,
        },
        venue::Rule::KeepOut => Rule {
            keep_out: true,
            dark: false,
        },
        venue::Rule::Dark | venue::Rule::Both => Rule {
            keep_out: true,
            dark: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_per_fixture() {
        let dark = effective_rule(venue::Rule::Dark, true);
        assert!(dark.dark && !dark.keep_out);
        let forced = effective_rule(venue::Rule::Dark, false);
        assert!(forced.dark && forced.keep_out);
        let both = effective_rule(venue::Rule::Both, true);
        assert!(both.dark && both.keep_out);
        let keep_out = effective_rule(venue::Rule::KeepOut, true);
        assert!(keep_out.keep_out && !keep_out.dark);
    }
}
