# Contract: `crates/safety` and `crates/output` public API (DMX-14)

Callers: the output process and the supervisor (later item, ADR 0003) and the tests. The engine
(DMX-15) and the UI (DMX-16) never link these crates; they send a `Request` to the output process.
Types: [data-model.md](../data-model.md). Names are the planned ones; the signatures are the
contract.

## `crates/safety`

```rust
impl SafetyCheck {
    /// Tables from a checked venue: heads (`aim::Head`), limits per slot, dark and off values,
    /// effective zone rules. Every head starts with its position unknown.
    pub fn new(venue: &venue::Venue) -> SafetyCheck;

    /// A changed venue: rebuilds the tables; every head's position becomes unknown; with zones
    /// and protection on, running programs stop (FR-019).
    pub fn update_venue(&mut self, venue: &venue::Venue);

    /// FR-002 to FR-016, FR-018, FR-023: the frame for a request at `now`, and its report.
    pub fn check(&mut self, request: &Request, now: Millis) -> (&CheckedFrame, &Report);

    /// FR-020, FR-021: latch blackout at a stage until `release`; the trigger decides the
    /// release (FR-023).
    pub fn blackout(&mut self, stage: Stage, trigger: Trigger, now: Millis) -> &CheckedFrame;
    /// The operator releases any blackout.
    pub fn release(&mut self);
    /// Requests are back: lifts a normal blackout with `Trigger::SourceStopped`, nothing else.
    pub fn source_returned(&mut self);
    pub fn blackout_stage(&self) -> Option<Stage>;

    /// FR-017: protection of the venue or one fixture; `false` from `Origin::Remote` is
    /// refused. Switching on stops the programs it concerns (FR-019).
    pub fn set_zone_protection(&mut self, scope: Scope, on: bool, origin: Origin)
        -> Result<(), Refused>;

    /// The venue's stage for faults (FR-022).
    pub fn fault_stage(&self) -> Stage;

    /// SC-004: readable text for an entry, with the fixture and zone names.
    pub fn describe(&self, entry: &Entry) -> String;
}

impl CheckedFrame {
    pub fn slots(&self) -> &[u8; 512];
}
```

Guarantees:

- No public way exists to build a `CheckedFrame` outside `SafetyCheck` (FR-001, compile-fail
  tests).
- `check`, `blackout` and `release` do not allocate and do not panic, for any request and time.
- A time earlier than the last one counts as the last one (a clock that steps back never shortens
  a wait).

## `crates/output`

```rust
pub trait Output {
    fn send(&mut self, frame: &safety::CheckedFrame, now: Millis) -> Result<(), OutputError>;
    fn device_blackout(&mut self, now: Millis) -> Result<(), OutputError>;
}

impl Simulator {
    pub fn new() -> Simulator;
    pub fn set_mode(&mut self, mode: Mode);
    pub fn records(&self) -> &[Record];
}

impl<O: Output> OutputLoop<O> {
    pub fn new(check: safety::SafetyCheck, output: O) -> OutputLoop<O>;
    /// The latest request of a source; the next tick checks and sends it.
    pub fn request(&mut self, request: &safety::Request, now: Millis);
    /// One update: check the latest request, send, and the fault rules of FR-022.
    pub fn tick(&mut self, now: Millis) -> Result<(), OutputError>;
    pub fn check(&mut self) -> &mut safety::SafetyCheck;
    pub fn output(&self) -> &O;
}
```

Guarantees:

- `OutputLoop` reaches blackout at the venue's fault stage within 1 s of a send error, a
  disconnect, or 250 ms without a request; it retries every tick until a frame goes out (FR-022).
- In `Hard`, `device_blackout` follows the hard blackout frame.
- A normal blackout from a stopped source lifts at the first request after it
  (`source_returned`); every other blackout waits for `release` (FR-023).
- `crates/output` has no serial code in this item; the DMX4ALL driver implements `Output` later.
