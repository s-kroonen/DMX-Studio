//! The engine: live values on fixtures, selections and groups become one request of 512 slots
//! per update (DMX-15). It reaches the hardware only through the link to the output process and
//! depends on neither the safety check nor an output (FR-015, ASR-3, ADR 0003).
//!
//! [`Engine`] holds the state and never waits; [`spawn`] runs it on its own thread and sends its
//! requests over the link.

mod layers;
mod mode;
mod steps;
mod target;
mod update_loop;
mod value;

use std::collections::VecDeque;

use venue::{BlackoutStage, DRIVEN_UNIVERSE, Id, Venue};

pub use mode::{Mode, Refused};
pub use target::{Skipped, Target};
pub use update_loop::{EngineHandle, Lateness, LinkState, Pace, spawn};
pub use value::Function;

use layers::{LIVE, Layers, Place};
use steps::Steps;
use target::Selection;

/// The slots of one universe.
pub const SLOTS: usize = link::SLOTS;

/// Milliseconds of a monotonic clock the caller reads.
pub type Millis = u64;

/// The highest rate, and the one of a new engine.
pub const MAX_RATE_HZ: u8 = 44;

/// Which zone protection a switch concerns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// The venue.
    Venue,
    /// One fixture.
    Fixture(Id),
}

/// What the output process has to hear besides the requests, in this order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Control {
    /// The venue changed; [`Engine::venue`] holds it.
    Venue,
    /// Blackout at a stage.
    Blackout(BlackoutStage),
    /// The operator released blackout.
    Release,
    /// Zone protection switched.
    ZoneProtection {
        /// The venue or a fixture.
        scope: Scope,
        /// On.
        on: bool,
    },
}

/// The live values of a venue and the state around them.
#[derive(Debug, Clone)]
pub struct Engine {
    venue: Venue,
    mode: Mode,
    layers: Layers,
    selection: Selection,
    /// The request without steps; rebuilt when a value or the venue changes.
    table: [u8; SLOTS],
    steps: Steps,
    /// The request of the last update: the table with steps applied.
    request: [u8; SLOTS],
    blackout: Option<BlackoutStage>,
    /// The output process is dark, also for a reason of its own.
    output_dark: bool,
    rate_hz: u8,
    output_period_us: u32,
    control: VecDeque<Control>,
}

impl Engine {
    /// A new engine for a checked venue, in edit mode, rate 44 Hz, no live values.
    pub fn new(venue: Venue) -> Self {
        let layers = Layers::default();
        let table = layers.table(&venue);
        Self {
            table,
            steps: Steps::new(&venue, &table),
            request: table,
            output_dark: false,
            venue,
            mode: Mode::default(),
            layers,
            selection: Selection::default(),
            blackout: None,
            rate_hz: MAX_RATE_HZ,
            output_period_us: 0,
            control: VecDeque::new(),
        }
    }

    /// Sets a value on a target and names the fixtures it skipped (FR-001 to FR-005, FR-018).
    pub fn set(
        &mut self,
        target: &Target,
        function: Function,
        value: u16,
    ) -> Result<Skipped, Refused> {
        self.set_in(LIVE, target, &function, value)
    }

    /// Like [`Engine::set`], in a layer above live control: the test source of FR-006.
    #[cfg(feature = "test-layer")]
    pub fn set_in_test_layer(
        &mut self,
        target: &Target,
        function: Function,
        value: u16,
    ) -> Result<Skipped, Refused> {
        self.set_in(layers::TEST, target, &function, value)
    }

    fn set_in(
        &mut self,
        layer: usize,
        target: &Target,
        function: &Function,
        value: u16,
    ) -> Result<Skipped, Refused> {
        let key = function.key()?;
        if value > function.max() {
            return Err(Refused::OutOfRange {
                function: function.clone(),
                value,
            });
        }
        let mut skipped = Skipped::default();
        let mut takers = Vec::new();
        for id in self.fixtures_of(target)? {
            let takes = target::fixture(&self.venue, &id)
                .filter(|fixture| fixture.address.universe == DRIVEN_UNIVERSE)
                .and_then(|fixture| target::profile(&self.venue, &fixture.profile))
                .is_some_and(|profile| key.channels(profile, value, |_, _| {}));
            if takes {
                takers.push(id);
            } else {
                skipped.fixtures.push(id);
            }
        }
        skipped.set = takers.len();
        match target {
            _ if takers.is_empty() => {}
            Target::Group(id) => self.layers.set(layer, Place::Group(id.clone()), key, value),
            Target::Fixture(_) | Target::Selection => {
                for id in takers {
                    self.layers
                        .set(layer, Place::Fixture(id), key.clone(), value);
                }
            }
        }
        self.table = self.layers.table(&self.venue);
        Ok(skipped)
    }

    /// Clears the live values of a target; its channels return to the profile defaults
    /// (FR-008).
    pub fn clear(&mut self, target: &Target) -> Result<(), Refused> {
        let fixtures = self.fixtures_of(target)?;
        if let Target::Group(id) = target {
            self.layers.clear_group(id);
        }
        self.layers.clear_fixtures(&fixtures);
        self.table = self.layers.table(&self.venue);
        Ok(())
    }

    fn fixtures_of(&self, target: &Target) -> Result<Vec<Id>, Refused> {
        match target {
            Target::Fixture(id) => target::fixture(&self.venue, id)
                .map(|fixture| vec![fixture.id.clone()])
                .ok_or_else(|| Refused::UnknownFixture(id.clone())),
            Target::Selection => Ok(self.selection.iter().cloned().collect()),
            Target::Group(id) => target::group(&self.venue, id)
                .map(|group| group.fixtures.clone())
                .ok_or_else(|| Refused::UnknownGroup(id.clone())),
        }
    }

    /// Adds fixtures to the selection; an unknown one refuses the call.
    pub fn select(&mut self, fixtures: &[Id]) -> Result<(), Refused> {
        self.selection.add(fixtures, &self.venue)
    }

    /// Takes fixtures out of the selection; their values stay.
    pub fn deselect(&mut self, fixtures: &[Id]) {
        self.selection.remove(fixtures);
    }

    /// Empties the selection; the values stay.
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// The selected fixtures.
    pub fn selection(&self) -> impl Iterator<Item = &Id> {
        self.selection.iter()
    }

    /// Asks for blackout, in every mode. The output process holds it; live values stay and can
    /// change (FR-009). A second call never weakens the stage.
    pub fn blackout(&mut self, stage: BlackoutStage) {
        self.blackout = match (self.blackout, stage) {
            (Some(BlackoutStage::Hard), _) => Some(BlackoutStage::Hard),
            _ => Some(stage),
        };
        self.control.push_back(Control::Blackout(stage));
    }

    /// Releases blackout, in every mode, also one that a fault caused in the output process.
    pub fn release(&mut self) {
        self.blackout = None;
        self.control.push_back(Control::Release);
    }

    /// The blackout this engine asked for.
    pub fn blackout_stage(&self) -> Option<BlackoutStage> {
        self.blackout
    }

    /// Edit or show mode.
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// The mode.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    fn setup_allowed(&self) -> Result<(), Refused> {
        match self.mode {
            Mode::Edit => Ok(()),
            Mode::Show => Err(Refused::ShowMode),
        }
    }

    /// Replaces the venue: every change of fixtures, patch, profiles, groups, zones, limits and
    /// settings goes through here. Live values of removed fixtures and groups go, the others
    /// stay (FR-017).
    pub fn update_venue(&mut self, venue: Venue) -> Result<(), Refused> {
        self.setup_allowed()?;
        let before = std::mem::replace(&mut self.venue, venue);
        self.selection.keep_known(&self.venue);
        self.layers.keep_known(&self.venue);
        self.table = self.layers.table(&self.venue);
        self.steps.change_venue(&before, &self.venue, &self.table);
        // One is enough: it stands for the venue at the time it is sent.
        if !self.control.contains(&Control::Venue) {
            self.control.push_back(Control::Venue);
        }
        Ok(())
    }

    /// Switches zone protection in the output process and in this engine's venue, so that a
    /// later venue change does not switch it back.
    pub fn set_zone_protection(&mut self, scope: Scope, on: bool) -> Result<(), Refused> {
        self.setup_allowed()?;
        let mut parts = self.venue.parts().clone();
        match &scope {
            Scope::Venue => parts.safety.zone_protection = on,
            Scope::Fixture(id) => {
                parts
                    .fixtures
                    .iter_mut()
                    .find(|fixture| &fixture.id == id)
                    .ok_or_else(|| Refused::UnknownFixture(id.clone()))?
                    .zone_protection = on;
            }
        }
        self.venue = Venue::build(parts);
        self.control
            .push_back(Control::ZoneProtection { scope, on });
        Ok(())
    }

    /// The updates per second, 1 to 44.
    pub fn set_rate(&mut self, hz: u8) -> Result<(), Refused> {
        self.setup_allowed()?;
        if !(1..=MAX_RATE_HZ).contains(&hz) {
            return Err(Refused::Rate(hz));
        }
        self.rate_hz = hz;
        Ok(())
    }

    /// What the output process reports: the period it keeps up with, and its blackout, during
    /// which steps hold.
    pub fn set_output_status(&mut self, status: link::Status) {
        self.output_period_us = status.period_us;
        self.output_dark = status.blackout.is_some();
    }

    /// The period in use in microseconds: the one of the rate, or the longer one the output
    /// process keeps up with (FR-012).
    pub fn period_in_use(&self) -> u32 {
        (1_000_000 / u32::from(self.rate_hz)).max(self.output_period_us)
    }

    /// The request of the update at a time; slot 0 is channel 1. With steps on in the venue, pan
    /// and tilt are one step nearer to their targets (FR-013); during blackout they stay. A time
    /// before the last one counts as the last one. It allocates nothing (FR-011).
    pub fn update(&mut self, now: Millis) -> &[u8; SLOTS] {
        let now = now.saturating_mul(1_000);
        self.request = self.table;
        if self.venue.parts().safety.steps {
            let hold = self.blackout.is_some() || self.output_dark;
            let period = self.period_in_use();
            self.steps.apply(now, period, hold, &mut self.request);
        } else {
            self.steps.follow(now, &self.request);
        }
        &self.request
    }

    /// The venue in use.
    pub fn venue(&self) -> &Venue {
        &self.venue
    }

    /// The next thing the output process has to hear, once.
    pub fn take_control(&mut self) -> Option<Control> {
        self.control.pop_front()
    }

    /// What a new connection has to hear first, in place of everything that waited: the venue,
    /// and the blackout this engine still asks for. A release never carries over to it.
    fn start_over(&mut self) {
        self.output_dark = false;
        self.steps.restart_clock();
        self.control.clear();
        self.control.push_back(Control::Venue);
        if let Some(stage) = self.blackout {
            self.control.push_back(Control::Blackout(stage));
        }
    }
}
