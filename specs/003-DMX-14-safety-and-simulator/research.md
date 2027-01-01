# Research: Safety check and simulated output (DMX-14)

Inputs: [spec.md](spec.md), the choices in `docs/items/DMX-14.md`, ADR 0003, the aim crate
(DMX-13, `specs/002-DMX-13-aim-maths/contracts/aim-crate.md`) and the venue model (DMX-12).

## R-1: Only the check creates a frame

- **Decision**: `crates/safety` defines `CheckedFrame`, a 512-slot frame with a private field, no
  public constructor, no `Default`, no `Deserialize` and no conversion from bytes. Only methods of
  `SafetyCheck` return one. `crates/output` depends on `crates/safety`, and its `Output` trait
  takes `&CheckedFrame`. Two `compile_fail` doc tests in `crates/output` (a struct literal, and a
  call that does not exist) prove FR-001; `TEST_CMD` already runs `cargo test --doc`.
- **Rationale**: the type system gives ASR-3 at compile time inside one process (ADR 0003, option C:
  the check and the port live in the output process later). `Clone` stays: a copy of a checked
  frame is still checked.
- **Alternatives considered**: a runtime token in the frame (checked at run time only, so a bug
  can still send); a sealed trait (more code for the same guarantee).

## R-2: Time comes from the caller

- **Decision**: every call that depends on time takes `now: Millis`, a monotonic count of
  milliseconds the caller supplies. `crates/safety` and `crates/output` never read a clock. Tests
  drive a fake clock; the output loop of a later item reads `Instant`.
- **Rationale**: travel times, dimmer response and fault timeouts become deterministic in tests
  (research C-2 weighs "testability of timing"); SC-003 measures on the simulator clock.
- **Alternatives considered**: a clock trait object (an indirection per call, same effect).

## R-3: Where a head can be

- **Decision**: per head, the check keeps a **possible region**: a box in pan and tilt degrees
  that holds every position the head can have at that moment, and the time `settled_at` after which the head
  is surely at its target. A new target widens the region to the box spanning the old region and
  the target. Between the target and `settled_at` the region shrinks toward the target at the
  speeds of the travel time (owner, 2026-12-09): an edge beyond both the old and the new target
  moves inward at once, every edge moves toward the new target from one update on, and at
  `settled_at` the region is the target alone. Without this, a head that gets a new target in
  every update never settles, and its region grows over the whole effect. A head at start-up, after a reset
  program or after a venue change has the full pan and tilt range as its region (position
  unknown, FR-012).
- **Travel time**: `settled_at = now + max(Δpan / pan_speed, Δtilt / tilt_speed)` over the extent
  of the region, plus one update. The profile speed is the **slowest** speed of the head, at any
  value of a speed channel, so the time is an upper bound. Without a profile speed, the fixture's
  default wait (3 s unless set) stands for a full travel on each axis, scaled by the fraction of
  the range moved.
- **Rationale**: pan and tilt run at different, unknown speeds and a head can get a new target
  mid-move; a box over both axes holds every path the head can take, with no motion model. It
  treats "unknown position" and "moving" with the same code.
- **Alternatives considered**: a straight line between start and target (wrong when the axes run
  at different speeds); a timed motion model (needs acceleration data no profile has).

## R-4: A region against a zone

- **Decision**: adaptive subdivision tests a region. For a cell of the pan and tilt box, the check
  takes the beam at the cell centre (`aim::Head::beam`), widens it by half the cell's pan extent
  plus half its tilt extent, and tests it with `aim::beam_hits_zone`. A miss clears the cell; a hit on a cell
  smaller than 0.5 degree on both axes, a widened half-angle of 90 degrees or more, or the depth
  limit counts as a hit; otherwise the cell splits in four. A fixed-size stack, as in
  `crates/aim/src/zone_test.rs`, keeps it free of allocation.
- **Why the widening is safe**: pan turns the centre line about the base axis, which moves the
  direction by at most the pan change (less away from the horizon); tilt moves it by exactly the
  tilt change; by the triangle inequality every direction in the cell lies within the sum of the
  two half extents of the centre direction. Rotations of the placement and calibration keep
  angles.
- **Rationale**: one zone test (FR-026); the answer is never a false miss, because every
  undecided case is a hit (DMX-13, FR-008).
- **Alternatives considered**: sampling positions on the path (can miss a zone between samples).

## R-5: Rules per zone and per fixture

- **Decision**: for each fixture the check computes the effective rule of each zone: `keep_out`
  and `both` keep out; `dark` keeps the light off; `both` adds dark. A fixture whose profile has
  no dark value on a `dimmer` or `shutter` channel turns every `dark` zone into `both` (FR-013);
  no fixture or zone setting changes that, because it follows from the profile. Zone protection off
  for the venue or for a fixture sets every rule of that fixture to none, keep out included
  (FR-017). Overlapping zones apply every rule that touches the region (FR-007).
- **Rationale**: the owner's choices of 2026-12-01, 2026-12-08 and 2026-12-09 in
  `docs/items/DMX-14.md`: the operator decides, the studio sets the safest default and warns.

## R-6: A target in or across a keep-out zone

- **Decision**: the check moves the head along the straight line in pan and tilt from its current
  region to the requested target, as far as the box from the current region to that point misses
  every keep-out zone. A binary search of 8 steps finds that point, at most 1/256 of the move short
  of the edge (owner, 2026-12-09: 16 steps cost too much for a head parked at an edge); the region boxes grow with the
  distance, so the search is sound. The head stops there, at the edge of the zone it would cross,
  and the report names the zone (FR-010). A target inside a zone gives the edge on the way to it.
- **Owner note**: the owner chose "stop at the closest allowed edge". Without a route (DMX-18) the
  check can only reach the edge on the direct path; the closest edge overall can need a path
  around the zone. DMX-18 adds that route, and the check still tests it (FR-015).
- **Alternatives considered**: hold the current position (safe, but the operator gets no nearer
  result); search the closest safe position anywhere (needs a route to get there safely).

## R-7: Dark before the beam arrives

- **Decision**: when a move needs the light dark (its region can reach a dark zone, or the
  position is unknown), the check sends the dark values first and holds pan and tilt at their last
  values until `dark_since + update + dimmer_response` has passed: the dark frame reaches the head
  up to one update late, as in R-3, while the move frame can arrive on time. Without a dimmer
  response time in the profile, the light is dark within one update of the dark frame's arrival,
  so the move starts two updates after the first dark frame (owner, 2026-12-10; the zone property
  with late frames found the gap). The light comes back only
  when `now >= settled_at` and the settled region misses every dark zone (FR-005, FR-009,
  FR-011).
- **No way out**: when the region of a head already reaches a keep-out zone (a zone added under
  it, a venue loaded with the head inside), the light goes dark first. A move away is allowed in
  the dark when its target misses every keep-out zone; the light returns after it has settled
  outside (FR-014).
- **A light without pan and tilt** (a PAR) has a one-point region; when its fixed beam reaches a
  keep-out or dark zone it stays dark.

## R-8: Channel limits

- **Decision**: a profile channel may carry `limit: {min, max}`. A fixture may carry `limits`, a
  list of `{channel, min, max}` that must lie inside the profile limit (or inside 0 to 255 when the
  profile has none); a wider fixture limit is an error in the fixture, so `Venue::has_output` is
  false for it (FR-002). The check clamps each requested value to the fixture limit before the zone
  rules, so the zone test sees the value that goes out.
- **Rationale**: the owner's choice of 2026-12-08 (profile plus a narrower fixture override).

## R-9: Built-in programs and zone protection

- **Decision**: a requested value inside a `program_ranges` entry of kind `program` or `movement`
  starts a program; with zones in the venue and zone protection on for the venue and the fixture,
  the check replaces it with the channel's off value and reports the refusal (FR-018). A value in
  a `reset` range marks the position unknown (R-3). Switching protection on, or a venue update
  that adds a zone, sets the program channels it concerns to their off values and those heads'
  regions to unknown (FR-019).
- **Off value of a program channel**: the channel default when it lies outside every program
  range; otherwise the lowest value outside every range of that channel; when none exists the
  profile check reports an error and the fixture has no output.
- **Who switches protection**: `set_zone_protection(scope, on, origin)` with `Scope::Venue` or
  `Scope::Fixture(id)`, and `Origin::Host` or `Origin::Remote`; switching off from `Remote` is
  refused. The venue check warns about the venue and every fixture with protection off. The API (later item) passes `Remote`
  for every network client (FR-017).

## R-10: Blackout stages and faults

- **Decision**: `SafetyCheck::blackout(stage, trigger)` latches a blackout until `release()`; the
  trigger (`Operator`, `OutputFault`, `SourceStopped`) stays with the latch. Normal: dark
  values and program off values on every patched fixture, positions held. Hard: all 512 slots 0,
  dimmer and shutter channels included (owner, 2026-12-10: the same as the supervisor); the
  output loop sends the device blackout command after the frame (FR-020, FR-021). The supervisor
  holds no profiles and sends 0 on every slot with the command (owner, 2026-12-08).
  `crates/output` gets an `OutputLoop` that owns the check and an `Output`: a send error, a
  disconnect, or no request for 250 ms (the ADR 0003 heartbeat start value) sets blackout at the
  venue's fault stage, and each later update retries until a frame goes out (FR-022). Blackout wins
  over every request (FR-023).
- **Release** (owner, 2026-12-08): a normal blackout caused by a stopped source lifts by itself
  once requests come back (`source_returned()`, called by the output loop); a hard blackout, and a blackout after a send error or a disconnect, wait
  for the operator. After a hard blackout every head's position is unknown, because 0 on pan and
  tilt moved it.
- **Profile warning**: a dimmer or shutter channel whose dark value is not 0 gets a warning, because
  hard blackout, from the output process and the supervisor, sends 0 on it.

## R-11: Venue settings in the format

- **Decision**: `venue.json` gains an optional `safety` object, `{zone_protection: bool,
  fault_blackout: "hard" | "normal"}`, written only when it differs from the default (protection on,
  hard). Profiles gain the optional `limit` per channel, `motion: {pan_deg_per_s,
  tilt_deg_per_s}` and `dimmer_response_ms`; fixtures gain `limits`, `default_wait_ms` and
  `zone_protection`. All are
  `#[serde(default)]` and skipped when default, so the folders saved by DMX-12 and DMX-13 stay byte
  for byte the same and the format version stays 1 (as DMX-13 R-6). An older build refuses a file
  with the new fields (`deny_unknown_fields`), which is the safe failure.
- **Alternatives considered**: a new `safety.json` file kind (changes the master's "one each" rule
  and every saved folder); settings in `zones.json` (a list today, so a format change).

## R-12: Speed and allocation

- **Decision**: the check builds its tables once per venue (heads, limits per slot, dark and off
  values, effective rules) and does not allocate per frame: the frame is a `[u8; 512]`, the
  report a vector with capacity 512 that is cleared each frame, the subdivision stack fixed. The
  zone test for a head runs only when its region changed; a settled head keeps its answer. SC-005:
  under 5 ms for 50 heads and 50 zones, target 2 to 3 ms, measured by an ignored timing test in
  release mode.

## R-13: The architecture rule

- **Decision**: the line for the owner in `project.config`:

  ```bash
  ARCH_CMD='d() { cargo tree --workspace --locked -e normal -i "$1" --depth 1 --prefix none 2>/dev/null | sed 1d | sed "s/ .*//" | sort -u; }; test -n "$(cargo tree --workspace --locked -i safety --depth 0 2>/dev/null)" && test -z "$(d serial2 | grep -vx output)" && test -z "$(d safety | grep -vx output)" && test -z "$(d output)"'
  ```

  It fails when any crate other than `output` depends on `serial2` or on `safety`, when any crate
  depends on `output`, or when the `safety` package is missing (so a renamed crate cannot pass
  silently). The item that adds `apps/output` and `apps/supervisor` adds their package names to
  the allowed dependents of `output` and `safety`. The command is run against the new crates
  during the build before the owner applies it.
- **Rationale**: ADR 0003 and AGENTS.md section 7; the engine and the UI (DMX-15, DMX-16) must
  never link `output` or `safety`.

## Dependencies

One new dev-dependency: `allocation-counter` 0.8.1 for the no-allocation test (plan.md, New
dependencies; owner, 2026-12-09). `thiserror` 2.0.21 and, for tests, `proptest` 1.12.0 are in `Cargo.lock` through
`crates/venue` and `crates/aim`; the new crates use the same versions, so the lock file gains only
the two workspace packages.
