# Contract: `crates/engine` public API (DMX-15)

Callers: the desktop host (DMX-16), the integration tests, later the API. Types:
[data-model.md](../data-model.md). Names are the planned ones; the signatures are the contract.

```rust
impl Engine {
    /// A new engine for a checked venue, in edit mode, rate 44 Hz, no live values.
    pub fn new(venue: venue::Venue) -> Engine;

    /// FR-001, FR-002 to FR-005, FR-018: set a value on a target; returns the fixtures skipped.
    pub fn set(&mut self, target: &Target, function: Function, value: u16)
        -> Result<Skipped, Refused>;
    /// FR-008: clear the live values of a target; its channels return to FR-007.
    pub fn clear(&mut self, target: &Target) -> Result<(), Refused>;

    pub fn select(&mut self, fixtures: &[venue::Id]) -> Result<(), Refused>;
    pub fn deselect(&mut self, fixtures: &[venue::Id]);
    pub fn clear_selection(&mut self);

    /// FR-009: blackout and release; both work in every mode.
    pub fn blackout(&mut self, stage: venue::BlackoutStage);
    pub fn release(&mut self);

    /// FR-016, FR-017: setup; `Refused::ShowMode` in show mode.
    pub fn update_venue(&mut self, venue: venue::Venue) -> Result<(), Refused>;
    pub fn set_zone_protection(&mut self, scope: Scope, on: bool) -> Result<(), Refused>;
    pub fn set_mode(&mut self, mode: Mode);
    pub fn set_rate(&mut self, hz: u8) -> Result<(), Refused>;

    /// FR-010: the request of the next update at `now`: the slot table, with steps applied.
    pub fn update(&mut self, now: Millis) -> &[u8; 512];
    /// The period in use in microseconds, from the output process (FR-012, R-5).
    pub fn period_in_use(&self) -> u32;
}

/// FR-010: runs `Engine::update` on its own thread at the period in use and sends each request
/// over the link, after the venue at connect (FR-021). Commands reach the engine through the handle.
pub fn spawn(engine: Engine, link: link::Client) -> EngineHandle;
```

Guarantees:

- `update` does not allocate and does not panic, for any state and time (FR-011).
- A time earlier than the last one counts as the last one; a step never grows past one period.
- Every refused call leaves the engine as it was.
- When the link is lost, the handle reports it and the engine keeps its live values.
- The engine depends on `venue` and `link` only; it cannot build a `safety::CheckedFrame`
  (FR-015, `ARCH_CMD`).
