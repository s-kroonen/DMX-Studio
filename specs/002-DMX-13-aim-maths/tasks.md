---

description: "Task list for the aim maths (DMX-13)"
---

# Tasks: Aim maths

**Input**: Design documents from `specs/002-DMX-13-aim-maths/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/aim-crate.md, quickstart.md

**Tests**: Required. Every FR and SC has a Proof row in the spec (constitution III); test tasks
come before the code they prove and fail first.

**Organization**: Tasks are grouped by user story; US2 and US3 build on the beam of US1.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)

## Path Conventions

Cargo workspace: `crates/aim/` (new), `crates/venue/` (calibration). Paths as in plan.md.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The new crate in the workspace.

- [ ] T001 Create `crates/aim/Cargo.toml` (package `aim`, workspace version, edition, lints; dependencies `venue = { path = "../venue" }` and `thiserror = "2.0.21"`; dev-dependency `proptest = "1.12.0"`) and `crates/aim/src/lib.rs` with the module list of plan.md; confirm `cargo build --workspace --locked` adds no package to `Cargo.lock`
- [ ] T002 [P] Add `crates/aim/tests/common/mod.rs` with helpers: a `Fixture` and `Profile` builder for a head with pan 540 and tilt 270 (fine channels) and for a PAR without pan and tilt, angle comparison within a tolerance, and `proptest` strategies for positions in a 20 m room, orientations in −360..=360 and points at least 0.1 m from the head

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The calibration in the venue, the vector types, the error type and `Head`. Every
story needs them.

### Tests first

- [ ] T003 [P] Add venue tests in `crates/venue/tests/calibration.rs`: a profile without `calibration` loads with the default of data-model.md (Venue: profile calibration, every field); a profile with every `calibration` field round-trips through save and load; out-of-range `Calibration.pan_reference` and `Calibration.tilt_reference` (beyond `v_max` of the axis), non-finite and out-of-range `Calibration.front_deg` and `Calibration.up_deg`, and an unknown `Calibration.pan_direction` or `Calibration.tilt_direction` give a profile error and no output for its fixtures (these tests are named `safety_calibration_…`, e.g. `safety_calibration_error_switches_fixtures_off`, constitution VII); the v1 import gives the default and lists it in `ImportReport.guessed`
- [ ] T004 [P] Add tests in `crates/aim/tests/head.rs`: `Head::new` refuses a profile with a calibration error and a fixture with an error (`safety_head_refuses_fixture_with_errors`); a `proptest` with arbitrary `f64` values (NaN, infinities, extremes) for position, orientation, offsets, ranges and points through `Head::new`, `beam`, `to_dmx` and `aim_at` gives an error or a value, never a panic (FR-010, contract guarantees)
- [ ] T005 [P] Add unit tests in `crates/aim/src/vec3.rs`: dot, cross, length, normalise, `Rotation` from yaw, pitch and roll per research.md R-1 against hand-computed matrices (each angle alone, then combined), transpose is the inverse, `pitch_deg` 180 maps `z` to `−z`

### Implementation

- [ ] T006 Add `Calibration` and `AxisDirection` to `crates/venue/src/profile.rs` per data-model.md (Venue: profile calibration: `pan_reference`, `tilt_reference`, `front_deg`, `up_deg`, `pan_direction`, `tilt_direction`), `Profile.calibration` with `#[serde(default)]`, `impl Default`; check the fields in `Profile::check` (errors name the field); export from `crates/venue/src/lib.rs`; the defaults of `Calibration.pan_reference` and `Calibration.tilt_reference` per data-model.md (127 or 32767)
- [ ] T007 Give every v1 profile the default calibration in `crates/venue/src/import_v1.rs` and add one `ImportReport.guessed` note per moving-head profile ("calibration: default, enter the real values"); `crates/venue/tests/import_v1.rs` and `crates/venue/tests/saved_folders.rs` keep passing unchanged (the folders saved on Windows and Linux have no `calibration` and load with the default)
- [ ] T008 [P] Implement `Vec3` and `Rotation` in `crates/aim/src/vec3.rs` (`f64`, `Copy`, no allocation) per research.md R-1 and R-7
- [ ] T009 [P] Implement `AimError` in `crates/aim/src/error.rs` per data-model.md (AimError: `Unreachable` with `OutsideTiltRange`, `OutsidePanRange`, `AtHead`; `Invalid { what, value }`; `NoPanTilt`) with `thiserror`
- [ ] T010 Implement `Head::new` in `crates/aim/src/head.rs` per data-model.md (Head: placement, pan and tilt axes with `range_deg`, `v_max`, reference, sign and offset, `front_deg`, `up_deg`, beam half-angle) from `venue::Fixture` and `venue::Profile`: refuse when `Profile::check` or `Fixture::check` reports an error (data-model.md Rules), refuse non-finite numbers, `Axis.range_deg` of 0 or less and `Beam.angle_deg.max` over 180 with `AimError::Invalid` (FR-010); the axis sign is the calibration direction times −1 when the fixture's invert flag is set (research.md R-2)

**Checkpoint**: `cargo test -p venue -p aim --locked` passes; a `Head` exists for every fixture of the v1 venue.

---

## Phase 3: User Story 1 - Know where a head points (Priority: P1) 🎯 MVP

**Goal**: For any pan and tilt (or the fixed direction of a light without them), the beam: start,
centre line and half-angle with margin.

**Independent Test**: floor, ceiling and wall heads at known pan and tilt against hand-computed
directions; the Beamz calibration against a head that points left.

### Tests for User Story 1

- [ ] T011 [P] [US1] Add `crates/aim/tests/mounting.rs`: spec US1 scenarios 1, 2, 5 and 6 (floor at the reference points up, `pitch_deg` 180 points down, pan offset of 10 degrees, `invert_pan`), a wall head (`pitch_deg` 90) and Moving Head 1 of `docs/research/previous-version/venue-config-2026-11-26.json`, each against hand-computed directions within 0.1 degree (FR-001, FR-007, FR-012, SC-004)
- [ ] T012 [P] [US1] Add `crates/aim/tests/calibration.rs`: the Beamz calibration of data-model.md points to the housing front at pan 0 and tilt 0; a profile with `front_deg` 90 differs from it by 90 degrees around the base; mirrored pan and mirrored tilt turn the other way; a 180 degree `front_deg`; a placed fixture takes the profile calibration and its own offsets and invert flags add to it (FR-013, FR-014, US1 scenarios 3 and 4)
- [ ] T013 [P] [US1] Add tests in `crates/aim/src/dmx.rs`: the reference value gives 0 degrees, 0 and `v_max` give the ends of the range, 8 and 16 bit, `to_dmx` rounds to the nearest value and reports `Aim.dmx_error_deg`, a DMX value beyond the axis is refused (FR-002, FR-010)
- [ ] T014 [P] [US1] Add a test in `crates/aim/tests/mounting.rs`: a PAR without pan and tilt has its beam along `front_deg` and `up_deg` turned by its placement (FR-009, US1 scenario 7)

### Implementation for User Story 1

- [ ] T015 [US1] Implement the DMX conversion in `crates/aim/src/dmx.rs` (`Head::to_degrees`, `Head::to_dmx`) per research.md R-3, using data-model.md (Head: `v_max`, reference; Aim: `dmx`, `dmx_error_deg`)
- [ ] T016 [US1] Implement `Head::beam` in `crates/aim/src/beam.rs` per research.md R-2 and contracts/aim-crate.md: azimuth and elevation in the housing frame, rotated by the placement, start at the position, half-angle from data-model.md (Beam: `half_angle_deg`); a head without pan or tilt ignores that axis (FR-001, FR-009)

**Checkpoint**: US1 tests pass; `Head::beam` is the single forward function (FR-011).

---

## Phase 4: User Story 2 - Point a head at a place in the room (Priority: P2)

**Goal**: The pan and tilt nearest the current one whose beam passes through a room point, or an
error with the reason.

**Independent Test**: aim at hand-picked points and at random points; the beam of the result
passes through the point within 0.1 degree.

### Tests for User Story 2

- [ ] T017 [P] [US2] Add `crates/aim/tests/aim.rs`: US2 scenarios 1 to 4 (point below a hanging head gives the straight-down tilt; current pan +200 picks +260 over −100; outside the tilt range gives `Unreachable(OutsideTiltRange)` and no aim; coarse-only head reports up to half a coarse step in `dmx_error_deg`); the flip is chosen when it is nearer; a tie goes to the pan nearest the middle; a point at the head gives `AtHead`; a point on the pan axis keeps the current pan (FR-003, FR-004, FR-006)
- [ ] T018 [P] [US2] Add `crates/aim/tests/round_trip.rs` with `proptest` at 10,000 cases: random placement, calibration and reachable point; `beam(aim_at(p).pan_tilt)` passes through `p` within 0.1 degree; the DMX values are within half a step, about 0.004 degrees with fine channels on 540 degrees and about 1.06 degrees coarse-only (FR-005, FR-006, SC-001, SC-002)

### Implementation for User Story 2

- [ ] T019 [US2] Implement `Head::aim_at` in `crates/aim/src/aim.rs` per research.md R-4: target into the housing frame, `e₀` and `a₀`, the candidates `(a₀ + k·360, e₀)` and the flip within the axis ranges, the choice by the largest move, then the sum, then the pan nearest the middle; the on-axis case and the 1 mm `AtHead` limit; never a clamped aim (contracts/aim-crate.md guarantees); no allocation: the candidates live in a fixed-size array

**Checkpoint**: US1 and US2 tests pass.

---

## Phase 5: User Story 3 - Test a beam against a zone (Priority: P3)

**Goal**: Whether the cone of a beam with its margin can reach a box or prism zone; undecided is a
hit.

**Independent Test**: beams that clearly miss, clearly hit and just touch, against a dense ray
sample.

### Tests for User Story 3 (names contain `safety`)

- [ ] T020 [P] [US3] Add unit tests in `crates/aim/src/zone_test.rs`, names starting with `safety_`: centre line misses but the margin reaches (hit); a clear miss; the apex inside the zone (hit); a beam entering a prism through a side (hit); a non-convex prism outline whose notch the beam passes through (miss); a cone with a half-angle of 90 degrees or more never takes the inside shortcut (FR-008, US3 scenarios 1, 2 and 4)
- [ ] T021 [P] [US3] Add `crates/aim/tests/zone_safety.rs` with `proptest` at 10,000 cases, test name `safety_no_missed_hit_against_ray_sample`: random beams (half-angle up to 135 degrees) and random box and prism zones; when any of a dense sample of rays through the cone enters the zone, `beam_hits_zone` returns `Hit` (SC-003, US3 scenario 3)

### Implementation for User Story 3

- [ ] T022 [US3] Implement `beam_hits_zone` in `crates/aim/src/zone_test.rs` per research.md R-5 for `venue::Shape::Box` and `venue::Shape::Prism`: the apex test, the sphere test for "out", the corner test for "in" only below 90 degrees, the prism outline test per cell, subdivision to depth 8, undecided returns `ZoneHit::Hit` per data-model.md (ZoneHit: `Hit`, `Miss`); no allocation (a fixed-size stack of cells)

**Checkpoint**: all stories pass; `scripts/check safety` lists the zone tests.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T023 [P] Add `crates/aim/tests/timing.rs` with an `#[ignore]` test `aim_timing`: 50 heads and 50 zones, `aim_at` and `beam_hits_zone` for every pair, total time printed and under 1 ms in release mode (SC-005)
- [ ] T024 [P] Add doc comments to every public item of `crates/aim/src/lib.rs` (the why, units, frames) and to `Calibration` in `crates/venue/src/profile.rs`
- [ ] T025 Check that no other crate computes aiming or a beam (FR-011): `crates/venue` holds no maths beyond its own checks; record the check in the item record
- [ ] T026 Run `scripts/check all`; record results, coverage and the `ARCH_CMD` result in `docs/items/DMX-13.md` ("How it was verified") and update its "Next"
- [ ] T027 Run the quickstart (`specs/002-DMX-13-aim-maths/quickstart.md`), including `aim_timing` on the venue laptop, and record the times

---

## Dependencies & Execution Order

- **Setup (T001–T002)** first.
- **Foundational (T003–T010)** blocks every story: T006 before T007 and T010; T008 and T009 before T010.
- **US1 (T011–T016)** after the foundation; T015 before T016.
- **US2 (T017–T019)** after US1 (aiming is tested through `Head::beam`).
- **US3 (T020–T022)** after US1 (needs `Beam`); independent of US2.
- **Polish (T023–T027)** after the stories it measures.

Within each story the test tasks come first and fail before the implementation.

## Parallel Example

```text
After T010: T011, T012, T013, T014 (four test files) in parallel.
After T016: US2 (T017, T018) and US3 (T020, T021) test tasks in parallel; then T019 and T022.
```

## Implementation Strategy

1. **MVP**: Setup, Foundational and US1: the venue carries the calibration and every head has a
   beam. The 3D view and the safety check can already draw and check the centre line.
2. **US3 before US2** is possible when DMX-14 needs the zone test first; both depend only on US1.
3. **US2** completes aiming for live control (DMX-15).
4. Each checkpoint runs `cargo test --workspace --locked` and `scripts/check fast`.
