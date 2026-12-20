---

description: "Task list for the safety check and simulated output (DMX-14)"
---

# Tasks: Safety check and simulated output

**Input**: Design documents from `specs/003-DMX-14-safety-and-simulator/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md,
contracts/safety-and-output-crates.md, quickstart.md

**Tests**: Required. Every FR and SC has a Proof row in the spec (constitution III, VII); test
tasks come before the code they prove and fail first. Every test of a safety rule has `safety` in
its name, so `scripts/check safety` runs it.

**Organization**: Tasks are grouped by user story. The simulator (US5, P3) moves into the
foundational phase, because the fault tests of US3 need its fail and disconnect modes; its own
tests (FR-024) run there.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1 to US4)

## Path Conventions

Cargo workspace: `crates/safety/` and `crates/output/` (new), `crates/venue/` (format additions).
Paths as in plan.md. "data-model.md" below is `specs/003-DMX-14-safety-and-simulator/data-model.md`.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The two new crates in the workspace.

- [X] T001 Create `crates/safety/Cargo.toml` (package `safety`, workspace version, edition, lints; dependencies `venue = { path = "../venue", version = "0.0.0" }`, `aim = { path = "../aim", version = "0.0.0" }`, `thiserror = "2.0.21"`; dev-dependency `proptest = "1.12.0"`) and `crates/safety/src/lib.rs` with the module list of plan.md
- [X] T002 Create `crates/output/Cargo.toml` (package `output`; dependencies `safety = { path = "../safety", version = "0.0.0" }`, `thiserror = "2.0.21"`) and `crates/output/src/lib.rs` with the module list of plan.md; confirm `cargo build --workspace --locked` adds only the two workspace packages to `Cargo.lock`
- [X] T003 [P] Add `crates/safety/tests/common/mod.rs`: venue builders (a moving head with pan 540 and tilt 270 and fine channels, a PAR, a head without dimmer or shutter whose dark values are RGB 0, a head with a dimmer dark at 255, a laser), box and prism zone builders with each rule, a fake clock, a simulated head with lag that follows pan and tilt at its own speed per axis and reports the beam at each time (aim `Head::beam`), and `proptest` strategies for requests, zones and mountings

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The venue fields the check reads, the frame and report types, the check skeleton, the
`Output` trait and the simulator. Every story needs them.

### Tests first

- [X] T004 [P] Add `crates/venue/tests/safety_fields.rs`: round trip of every new field; folders saved by DMX-12 and DMX-13 load and save byte for byte the same; an older file without the fields loads with the defaults; tests `safety_profile_limit_min_above_max_is_an_error`, `safety_fixture_limit_wider_than_profile_switches_fixture_off`, `safety_fixture_limit_on_unknown_channel_switches_fixture_off`, `safety_program_channel_without_off_value_is_an_error`, `safety_motion_speed_zero_or_not_finite_is_an_error`, `safety_dimmer_response_out_of_range_is_an_error`, `safety_default_wait_out_of_range_is_an_error`, `safety_fixture_limit_channel_twice_is_an_error`, a warning test for a dimmer dark value other than 0, and `safety_protection_off_warns_for_venue_and_fixture` (FR-002, FR-017, FR-025)
- [X] T005 [P] Add `crates/output/tests/simulator.rs`: frames and device commands come back in order with their times; `Slow` stamps records later; `Fail` and `Disconnected` return `OutputError` and record nothing (FR-024)

### Implementation

- [X] T006 Add `SafetySettings` to `crates/venue/src/venue.rs` (`VenueParts.safety`) and the optional `safety` object to `crates/venue/src/folder/master.rs`, written only when it differs from the default, with a venue warning when `zone_protection` is off (data-model.md `venue.json safety.zone_protection`, `safety.fault_blackout`; research R-11)
- [X] T007 [P] Add `Channel.limit`, `Profile.motion` and `Profile.dimmer_response_ms` with `Profile::check` rules, the off value of a program channel and the warning for a dimmer or shutter dark value other than 0, in `crates/venue/src/profile.rs` (data-model.md `Profile channel.limit.min`, `.limit.max`, `Profile.motion.pan_deg_per_s`, `.motion.tilt_deg_per_s`, `Profile.dimmer_response_ms`; research R-9, R-10); add a public `Profile::program_off_value(channel)` for the check
- [X] T008 Add `Fixture.limits`, `Fixture.default_wait_ms` and `Fixture.zone_protection` with the check against the profile limit in `crates/venue/src/fixture.rs` and `crates/venue/src/venue.rs`, so a bad limit puts the fixture in `off`, and a fixture warning when `zone_protection` is off (data-model.md `Fixture.limits`, `Fixture.default_wait_ms`, `Fixture.zone_protection`); give v1 imports the defaults in `crates/venue/src/import_v1.rs`; T004 passes
- [X] T009 [P] Add `Millis`, `Request` and `CheckedFrame` (private field, `slots()`, constructors visible only inside the crate) in `crates/safety/src/frame.rs` (data-model.md `CheckedFrame`, `Request`, `Millis`; research R-1, R-2)
- [X] T010 [P] Add `Report`, `Entry`, `Reason` and `Cause` in `crates/safety/src/report.rs`, the report with capacity 512 and cleared each frame, `Entry.fixture` empty for a slot without a fixture (data-model.md `Report`, `Entry.fixture`, `Reason`, `Cause`)
- [X] T011 Add the per-venue tables in `crates/safety/src/tables.rs`: per slot its fixture or none; per fixture its slots, `aim::Head` (or the cause when `Head::new` fails), dark values, program ranges and off values, limits per slot (fixture limit, else profile limit, else 0 to 255), and whether it has output (`Venue::has_output`) (research R-8, R-12)
- [X] T012 Add the `SafetyCheck` skeleton in `crates/safety/src/check.rs` and `crates/safety/src/lib.rs`: `new`, `update_venue`, `check` returning the request unchanged except for fixtures without output, and a time that steps back counting as the last time (contract)
- [X] T013 Add the `Output` trait and `OutputError` in `crates/output/src/lib.rs`, and `Simulator`, `Mode` and `Record` in `crates/output/src/simulator.rs` (data-model.md `Output`, `OutputError`, `Simulator`, `Record`, `Mode`); T005 passes

**Checkpoint**: `cargo test --workspace --locked` passes; the venue carries the new fields.

---

## Phase 3: User Story 1 - No value reaches an output unchecked (Priority: P1) MVP

**Goal**: one check creates every frame; limits hold; switched-off and unsafe fixtures are dark.

**Independent Test**: random requests through the check into the simulator; every value within its
limits; switched-off fixtures at their dark values; a frame built outside the check does not
compile.

### Tests for User Story 1

- [X] T014 [P] [US1] Add two `compile_fail` doc tests to `crates/output/src/lib.rs`: a `CheckedFrame` struct literal, and a frame made from bytes with no constructor that exists; each with a passing twin that differs only in the forbidden line (FR-001)
- [X] T015 [P] [US1] Add `crates/safety/tests/limits_safety.rs`: `safety_values_stay_within_profile_and_fixture_limits` (property, 10,000 cases, SC-002), `safety_switched_off_fixture_gets_dark_values`, `safety_missing_profile_is_dark`, `safety_mounting_value_not_finite_is_dark` (a mounting that `aim::Head::new` refuses), `safety_slot_without_fixture_stays_zero` (property, any value on unpatched slots), `safety_unknown_zone_rule_acts_as_both`; each checks the report entry (FR-002, FR-003, FR-004). A pan or tilt value beyond its axis cannot occur: a DMX slot holds 0 to 255 and every value maps inside the axis, so no test for it

### Implementation for User Story 1

- [X] T016 [US1] In `crates/safety/src/check.rs`, apply in order: slots without a fixture to 0 (`Reason::Unpatched`), fixtures without output to their dark values (`Reason::FixtureOff`), unsafe causes to dark (`Reason::Unsafe`), then clamping to the slot limits (`Reason::Limit`), with a report entry for each change (data-model.md `Entry.requested`, `Entry.sent`, `Entry.reason`); T014 and T015 pass

**Checkpoint**: US1 complete; the frame type and the limits hold.

---

## Phase 4: User Story 2 - Beams stay out of zones (Priority: P1)

**Goal**: no beam lit in a dark zone, no beam in a keep-out zone, on any path a head can take.

**Independent Test**: simulated heads with lag and random zones; 0 lit beams in dark zones and 0
positions in keep-out zones.

### Tests for User Story 2

- [X] T017 [P] [US2] Add `crates/safety/tests/zones_safety.rs`: `safety_no_lit_beam_in_dark_zone` and `safety_no_position_in_keep_out_zone` (property, 10,000 cases each, simulated heads with lag at different pan and tilt speeds, SC-001); `safety_both_rule_keeps_out_and_darkens`; `safety_overlapping_zones_apply_every_rule`; `safety_move_across_dark_zone_is_dark_for_whole_move`; `safety_dark_value_goes_out_before_first_pan_or_tilt_change`; `safety_slow_dimmer_is_off_before_beam_arrives`; `safety_no_dimmer_or_shutter_turns_dark_zone_into_keep_out`; `safety_no_way_out_goes_dark_before_moving`; `safety_par_with_fixed_beam_in_zone_stays_dark` (FR-005 to FR-009, FR-011, FR-013, FR-014)
- [X] T018 [P] [US2] Add `crates/safety/tests/keep_out_safety.rs`: `safety_target_in_keep_out_stops_at_edge_on_direct_path` (the stop point's box from the start misses the zone, a point 0.5 degree further on reaches it, the report names the zone), `safety_target_behind_keep_out_stops_at_edge`, `safety_wrong_route_is_stopped_or_dark` (a planted sequence of targets that crosses a keep-out zone) (FR-010, FR-015)
- [X] T019 [P] [US2] Add `crates/safety/tests/unknown_safety.rs`: `safety_start_up_is_dark_until_travel_time`, `safety_reset_value_makes_position_unknown`, `safety_without_motion_uses_fixture_default_wait`, `safety_venue_update_makes_every_position_unknown` (FR-012)
- [X] T020 [P] [US2] Add unit tests in `crates/safety/src/region.rs`: the widened cell cone holds every direction of the cell (dense sample of pan and tilt inside the cell), the box of two boxes, travel time with and without `motion`, a box over the full range for an unknown position

### Implementation for User Story 2

- [X] T021 [US2] Add `PanTiltBox`, the union of boxes and the travel time in `crates/safety/src/region.rs` (data-model.md `PanTiltBox`; research R-3: slowest speed, default wait scaled by the fraction of the range, plus one update)
- [X] T022 [US2] Add the region-against-zone test in `crates/safety/src/region.rs`: subdivision with the widened beam, fixed stack, hit on small cell, half-angle of 90 degrees or more, or depth limit (research R-4); only `aim::beam_hits_zone` decides a cell (FR-026); T020 passes
- [X] T023 [US2] Add the effective rule per fixture and zone in `crates/safety/src/tables.rs`: `both` keeps out and darkens, no dark value on a dimmer or shutter turns `dark` into `both`, and zone protection off for the venue or the fixture gives no rule (data-model.md `Rule.keep_out`, `Rule.dark`; research R-5)
- [X] T024 [US2] Add `HeadState` and its transitions in `crates/safety/src/head.rs`: unknown, moving, settled; dark before moving until `dark_since + dimmer_response`, pan and tilt held meanwhile; light back only when settled and clear of dark zones; no way out; a head without pan and tilt as a one-point region (data-model.md `HeadState.region`, `.target`, `.settled_at`, `.dark_since`, `.held`; research R-7)
- [X] T025 [US2] Add the keep-out cut in `crates/safety/src/keep_out.rs`: binary search of 16 steps (8 after the owner's choice of 2026-12-09, research R-6) along the direct pan and tilt line for the furthest point whose box from the current region misses every keep-out zone (research R-6)
- [X] T026 [US2] Wire zones into `crates/safety/src/check.rs` after the limits: per fixture with pan and tilt, convert slots to degrees (`Head::to_degrees`), cut keep-out moves, update the head state, write the held or cut pan and tilt back as DMX values (`Head::to_dmx`), darken as the state requires, and report `DarkZone`, `KeepOut`, `Moving`, `PositionUnknown` or `NoWayOut`; zone tests only for heads whose region changed (research R-12); T017, T018 and T019 pass

**Checkpoint**: US1 and US2 complete; the safety rules for zones hold on simulated heads.

---

## Phase 5: User Story 3 - Blackout in two stages (Priority: P2)

**Goal**: normal and hard blackout, a fault reaches the venue's stage within 1 s, release rules.

**Independent Test**: each fault and each stage on the simulator; frames, commands and times read
back.

### Tests for User Story 3

- [X] T027 [P] [US3] Add `crates/safety/tests/blackout_safety.rs`: `safety_normal_blackout_sets_dark_and_program_off_values`, `safety_hard_blackout_is_zero_except_non_zero_dark_values` (a dimmer dark at 255 stays 255), `safety_no_lit_value_during_blackout`, `safety_hard_blackout_release_makes_positions_unknown`, `safety_source_returned_lifts_only_normal_blackout_from_stopped_source` (FR-020, FR-021, FR-023)
- [X] T028 [P] [US3] Add `crates/output/tests/faults_safety.rs`: `safety_new_venue_output_failure_reaches_hard_blackout_within_1s`, `safety_disconnect_reaches_blackout_after_reconnect_first`, `safety_stopped_source_reaches_venue_stage_within_1s`, `safety_hard_blackout_sends_device_command_after_frame`, `safety_normal_blackout_from_stopped_source_lifts_when_requests_return`, `safety_hard_or_output_fault_blackout_waits_for_operator`; times on the fake clock (FR-021, FR-022, FR-023, SC-003)

### Implementation for User Story 3

- [X] T029 [US3] Add the blackout latch in `crates/safety/src/blackout.rs` and `SafetyCheck::blackout`, `release`, `source_returned`, `blackout_stage`, `fault_stage`: normal and hard frames, the trigger of the latch (data-model.md `Trigger`), release rules, positions unknown after a hard release (data-model.md `Stage`, blackout latch; research R-10); `check` returns the blackout frame while latched (`Reason::Blackout`); T027 passes
- [X] T030 [US3] Add `OutputLoop` in `crates/output/src/output_loop.rs`: `request` (the latest request before a tick wins, with a unit test), `tick`, the source timeout of 250 ms, blackout at the venue's fault stage on a send error or a disconnect (`Trigger::OutputFault`) or a stopped source (`Trigger::SourceStopped`), a retry every tick, `device_blackout` after a hard frame, and `source_returned` at the next request after a stopped source (data-model.md `OutputLoop.last_request`, `OutputLoop.source_timeout`); T028 passes

**Checkpoint**: US3 complete; every fault ends in blackout within 1 s on the simulator.

---

## Phase 6: User Story 4 - Zone protection and built-in programs (Priority: P2)

**Goal**: programs only without zones or with protection off; protection off only from the host.

**Independent Test**: programs with and without zones, protection on and off, a zone added while a
program runs.

### Tests for User Story 4

- [X] T031 [P] [US4] Add `crates/safety/tests/programs_safety.rs`: `safety_program_runs_without_zones`, `safety_program_refused_with_zones_and_protection_on`, `safety_program_runs_with_protection_off`, `safety_remote_cannot_switch_protection_off`, `safety_protection_on_by_default`, `safety_limits_and_blackout_stay_active_with_protection_off`, `safety_protection_on_stops_programs_and_darkens_until_certain`, `safety_added_zone_stops_programs_and_darkens_until_certain`, `safety_fixture_protection_off_ignores_zones_for_that_fixture_only`, `safety_program_runs_on_fixture_with_protection_off`, `safety_remote_cannot_switch_fixture_protection_off`, `safety_venue_protection_off_lifts_keep_out_of_fixture_without_dimmer`, `safety_fixture_protection_on_stops_its_program` (FR-013, FR-017, FR-018, FR-019)

### Implementation for User Story 4

- [X] T032 [US4] Add program handling and zone protection in `crates/safety/src/check.rs` (no separate `programs.rs`: the rule is one match in the order of `check`) and `SafetyCheck::set_zone_protection(scope, on, origin)`: a `program` or `movement` value refused with zones and protection on for the venue and the fixture (off value, `Reason::ProgramRefused`); zone rules skipped for the venue or the fixture with protection off while limits and blackout stay; switching on, or `update_venue` with a new zone, sets the program channels it concerns to their off values and those positions to unknown (data-model.md `Origin`, `Scope`; venue.json `safety.zone_protection`, `Fixture.zone_protection`; research R-9); T031 passes

**Checkpoint**: every story complete.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T033 [P] Add `crates/safety/tests/report.rs`: every `Reason` has a `describe` text with the fixture name and, where it applies, the zone name and the limit (FR-016, SC-004)
- [X] T034 [P] Add a test with a counting global allocator (dev-dependency `allocation-counter`, owner 2026-12-09) in `crates/safety/tests/no_alloc.rs`: after `new`, 1,000 calls of `check`, `blackout` and `release` with moving heads and zones allocate nothing (AGENTS.md section 7, timing; research R-12)
- [X] T035 [P] Add `crates/safety/tests/timing.rs` with an `#[ignore]` test `check_timing`: 50 moving heads and 50 zones, the time per frame printed against 5 ms and the 2 to 3 ms target (SC-005)
- [X] T036 [P] Add doc comments to every public item of `crates/safety/src/lib.rs` and `crates/output/src/lib.rs` (the why, units, time from the caller) and to the new venue fields
- [X] T037 Run the `ARCH_CMD` of research R-13 by hand as in quickstart.md, including the throwaway `crates/arch-probe` that must fail; record the result and the final line in `docs/items/DMX-14.md` for the owner to put in `project.config`
- [X] T038 Check that the check calls `crates/aim` for every beam and zone test and holds no other zone test (FR-026); record it in `docs/items/DMX-14.md`
- [X] T039 Run `scripts/check all`; record the results, the `safety` test list and coverage in `docs/items/DMX-14.md` ("How it was verified") and update its "Next"
- [X] T040 Run the quickstart (`specs/003-DMX-14-safety-and-simulator/quickstart.md`) on Windows and Fedora, including `check_timing` on the venue laptop, and record the times
- [X] T041 Fix the quality review findings F1 and F2 of 2026-12-17 in `crates/safety/src/check.rs`, tests first: `update_venue` during a normal blackout rebuilds the frame (`safety_venue_change_during_normal_blackout_keeps_new_dimmer_dark`, `safety_venue_change_during_normal_blackout_zeroes_slots_without_fixture`, `safety_venue_change_during_normal_blackout_keeps_unchanged_fixture_held` in `blackout_safety.rs`); `set_zone_protection` restarts each head it switches on from the pan and tilt last sent (`safety_protection_on_does_not_move_lit_head_to_old_position` in `programs_safety.rs`) (FR-019, FR-020)
- [X] T042 Answer the second quality review of 2026-12-18, tests first: a profile compared by content across a venue change; tests for each condition of the FR-020 rule (`safety_venue_change_during_normal_blackout_zeroes_fixture_without_output`, `..._zeroes_fixture_with_changed_profile`, `..._keeps_held_values_within_new_limits`); `safety_dark_value_outside_its_limit_goes_out` (FR-002); the protection switch for one fixture (`safety_fixture_protection_on_does_not_move_lit_head_to_old_position`) and the dark value in that frame; `set_zone_protection` without allocation, in `no_alloc.rs` (FR-002, FR-019, FR-020)
- [X] T043 Answer the third quality review of 2026-12-19, tests first: a venue change during a normal blackout compares the mounting and the zone rules that act on a fixture too (`safety_venue_change_during_normal_blackout_zeroes_moved_fixture`, `..._zeroes_fixture_with_new_zone`, `..._zeroes_fixture_with_moved_zone`, `..._zeroes_fixture_with_changed_zone_rule`, `..._zeroes_fixture_when_protection_comes_on`, `..._zeroes_fixture_when_protection_goes_off`, `..._keeps_fixture_with_same_zones`); the allocation test asserts that each protection switch is accepted (FR-017, FR-020)
- [X] T044 Answer the fourth quality review of 2026-12-20, tests first: the fixture's own zone protection and the protection switched at the host in the FR-020 comparison (`safety_venue_change_during_normal_blackout_zeroes_fixture_when_its_protection_comes_on`, `..._when_its_protection_goes_off`, `..._compares_protection_switched_at_the_host`) (FR-017, FR-020)

---

## Dependencies & Execution Order

- **Setup (T001–T003)** first; T002 needs T001; T003 can run beside T002.
- **Foundational (T004–T013)** blocks every story: T006 and T007 before T008; T009 and T010 before
  T011; T011 before T012; T009 before T013.
- **US1 (T014–T016)** after the foundation.
- **US2 (T017–T026)** after US1 (zones run after the limits in `check`); T021 before T022; T022 and
  T023 before T024; T024 before T025 and T026.
- **US3 (T027–T030)** after US1; independent of US2 except T029's position reset, which uses
  `HeadState` (T024).
- **US4 (T031–T032)** after US2 (it switches zone rules and resets positions).
- **Polish (T033–T040)** after the stories; T037 needs both crates; T039 and T040 last.

Within each story the test tasks come first and fail before the implementation.

## Parallel Example

```text
After T003: T004 and T005 (test files) in parallel; then T006/T007, T009/T010 in parallel.
After T013: T014 and T015 in parallel.
After T016: T017, T018, T019, T020 (four test files) in parallel.
After T026: T027, T028 and T031 (test files) in parallel; then T029, T030, T032.
Polish: T033, T034, T035, T036 in parallel.
```

## Implementation Strategy

1. **MVP**: Setup, Foundational and US1: the venue carries the new fields, the simulator records
   frames, and nothing reaches it without the check and its limits.
2. **US2** adds the zone rules, the core of QA-2; the owner reviews this code line by line.
3. **US3** adds the two blackout stages and the fault rules; DMX-15 can then run its loop on the
   simulator.
4. **US4** adds programs and zone protection.
5. Each checkpoint runs `cargo test --workspace --locked`, `scripts/check safety` and
   `scripts/check fast`.
6. `ARCH_CMD` goes into `project.config` by the owner after T037, once both crates exist.
