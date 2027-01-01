---

description: "Task list for the live engine and the output process (DMX-15)"
---

# Tasks: Engine: live control of fixtures and groups

**Input**: Design documents from `specs/004-DMX-15-live-engine/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/engine-crate.md,
contracts/link-protocol.md, quickstart.md

**Tests**: Required. Every FR and SC has a Proof row in the spec (constitution III, VII); test
tasks come before the code they prove and fail first. Every test of a safety rule has `safety` in
its name, so `scripts/check safety` runs it.

**Organization**: Tasks are grouped by user story. The output process (US6, P1) comes right after
US1, because the simulator proofs of US2 and US3 run through it: the engine never links the
simulator (FR-015). Code in `crates/output`, the link security and the output process is safety
code: the owner reviews every line (SC-007).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1 to US6)

## Path Conventions

Cargo workspace: `crates/engine/` and `crates/link/` (new), `apps/output/` (new, package
`output-process`), `crates/venue/` and `crates/output/` (small additions). Paths as in plan.md.
"data-model.md" below is `specs/004-DMX-15-live-engine/data-model.md`; a citation such as
`data-model.md Messages.Request` names the table and its row.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The three new packages in the workspace and the dependencies the plan names.

- [X] T001 Set `members = ["crates/*", "apps/*"]` in `Cargo.toml`; create `crates/engine/Cargo.toml` (package `engine`, workspace version, edition, lints; dependencies `venue` and `link` by path with `version = "0.0.0"`, `thiserror = "2.0.21"`; feature `test-layer = []`; dev-dependencies `engine = { path = ".", version = "0.0.0", features = ["test-layer"] }`, `proptest = "1.12.0"`, `allocation-counter = "0.8.1"`) and `crates/engine/src/lib.rs` with the module list of plan.md
- [X] T002 Create `crates/link/Cargo.toml` (package `link`; dependencies `venue` by path, `serde_json` and `serde` at the versions of `crates/venue/Cargo.toml`, `thiserror = "2.0.21"`, `hmac = "0.13.0"`, `sha2 = "0.11.3"`, `getrandom = "0.4.3"`; dev-dependency `proptest = "1.12.0"`) and `crates/link/src/lib.rs` with the module list of plan.md
- [X] T003 Create `apps/output/Cargo.toml` (package `output-process`, library `output_process` and binary `output-process`; dependencies `link`, `venue`, `safety`, `output` by path; dev-dependencies `engine` by path, `allocation-counter = "0.8.1"`) `apps/output/src/lib.rs` with the module list of plan.md and a thin `apps/output/src/main.rs`; run `cargo build --workspace` once without `--locked` so `Cargo.lock` takes `hmac` 0.13.0, confirm with `git diff Cargo.lock` that it gains only `hmac` and the three workspace packages, then `cargo build --workspace --locked`
- [X] T004 Run `scripts/check architecture`: `ARCH_CMD` passes with `safety` only under `output` and `output-process`, and `output` only under `output-process` (FR-015); record the result in `docs/items/DMX-15.md`
- [X] T005 [P] Add `crates/engine/tests/common/mod.rs`: venue builders (a moving head with pan 540, tilt 270 and fine channels and a head speed, a head without a head speed, a PAR with red, green, blue, a fixture with a custom channel, two groups that share a fixture), a fake clock, and `proptest` strategies for targets, values and moves

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The venue additions, the engine's value types and the link's message reader and
writer. Every story needs them.

### Tests first

- [X] T006 [P] Add to `crates/venue/tests/safety_fields.rs`: `steps` round trip; a `venue.json` without `steps` loads with `false`; folders saved by DMX-14 load and save byte for byte the same; `VenueParts` to JSON and back gives equal parts (data-model.md `Venue format addition.steps`; FR-019)
- [X] T007 [P] Add `crates/link/tests/messages_safety.rs`: each kind of data-model.md `Messages` written and read back; `safety_link_length_above_limit_closes_before_payload`, `safety_link_unknown_kind_refused`, `safety_link_wrong_payload_size_refused`, `safety_link_venue_json_that_does_not_parse_refused`, `safety_link_blackout_stage_other_than_0_or_1_refused`, `safety_link_zone_protection_scope_above_256_bytes_refused` (FR-021)

### Implementation

- [X] T008 Add `steps` to `SafetySettings` in `crates/venue/src/venue.rs` and to `venue.json` in `crates/venue/src/folder/master.rs`, written only when it is `true` (data-model.md `Venue format addition.steps`); add `Serialize` and `Deserialize` with `deny_unknown_fields` to `VenueParts`; T006 passes
- [X] T009 [P] Add `Function`, `Target`, `LiveValue`, `Skipped` and `Refused` in `crates/engine/src/value.rs` and `crates/engine/src/target.rs`, with the value ranges of data-model.md `Engine.Function`, the fields of data-model.md `Engine.LiveValue` and `Engine.Skipped`, and the refusals of data-model.md `Engine.Refused`
- [X] T010 [P] Add `Mode` in `crates/engine/src/mode.rs` (data-model.md `Engine.Mode`)
- [X] T011 Add the message types and limits in `crates/link/src/lib.rs`, `read` in `crates/link/src/read.rs` (length, then the limit of its kind, then the payload into a buffer the caller owns; every check before use) and `write` in `crates/link/src/write.rs` (data-model.md `Messages.Venue`, `Messages.Request`, `Messages.Blackout`, `Messages.Release`, `Messages.ZoneProtection`, `Messages.Bye`, `Messages.Refused`, `Messages.VenueProblems`, `Messages.Status`, `Messages.Frame`; research R-3); `read` of a `Request` allocates nothing; T007 passes
- [X] T012 [P] Add `crates/link/tests/fuzz_read.rs` (ignored by default, `${FUZZ_SECONDS:-30}`): random bytes and mutated valid messages into `read` never panic and never accept a message that breaks its limit

**Checkpoint**: Foundation ready; the venue carries `steps`, the link reads and writes every message.

---

## Phase 3: User Story 1 - Set live values on fixtures, a selection and a group (Priority: P1) 🎯 MVP

**Goal**: Live values for every function on a fixture, a selection and a group become one request
of 512 slots, with priority layers and profile defaults.

**Independent Test**: Load a venue with mixed profiles, set values on a fixture, a selection and a
group, and read `Engine::update`.

### Tests for User Story 1

- [X] T013 [P] [US1] Add `crates/engine/tests/targets.rs`: a fixture, a selection and a group as target (FR-001); each function and a custom channel by label and by number reach their slots (FR-002); a mixed selection sets the fixtures with the function and names the others in `Skipped` (FR-003); 16-bit pan and tilt split into coarse and fine, coarse only without a fine channel (FR-004); a group value follows a change of its members in the venue (FR-005); clearing a fixture, a selection and a group returns their channels to the defaults (FR-008); a value out of range, an unknown fixture or group and an empty target are refused or reported and earlier values stay (FR-018)
- [X] T014 [P] [US1] Add `crates/engine/tests/layers.rs`: a higher layer wins per channel over the live layer; within one layer the last change wins between a group and a fixture and between two groups; a channel no layer sets holds its profile default; slots of no fixture are 0; a fixture on universe 2 is named as skipped (FR-006, FR-007)

### Implementation for User Story 1

- [X] T015 [US1] Add `Layer`, `Layers` and `SlotTable` in `crates/engine/src/layers.rs`: per fixture and profile channel a value and a change number, group values stored once and expanded at every set, clear and venue change, the slot table rebuilt only then (data-model.md `Engine.Layer`, `Engine.Layers`, `Engine.SlotTable`; research R-6); the test layer only with the feature `test-layer`
- [X] T016 [US1] Add `Selection` and the target expansion in `crates/engine/src/target.rs` (data-model.md `Engine.Selection`, `Engine.Target`)
- [X] T017 [US1] Add `Engine::new`, `set`, `clear`, `select`, `deselect`, `clear_selection` and `update` (slot table only, no steps yet) in `crates/engine/src/lib.rs` as in `contracts/engine-crate.md`; T013 and T014 pass

**Checkpoint**: The engine produces the right request for every live value, in one process.

---

## Phase 4: User Story 6 - The output process and tests end to end (Priority: P1)

**Goal**: The output process checks every request from an authenticated host and drives the
simulator; integration tests run the host and the output process as two processes.

**Independent Test**: Start the output process with the simulator and a host with a venue, set
values, kill or freeze the host, and read the records file.

### Tests for User Story 6

- [X] T018 [P] [US6] Add `crates/link/tests/auth_safety.rs`: `safety_link_wrong_secret_refused`, `safety_link_replayed_answer_refused`, `safety_link_answer_after_one_second_closed`, `safety_link_message_before_challenge_closed`, `safety_link_fake_output_process_fails_host_check`, `safety_link_role_outside_host_and_watcher_refused`, `safety_link_second_host_refused`, `safety_link_fifth_watcher_refused`, `safety_link_watcher_control_message_refused`, `safety_link_failed_challenge_delays_next_accept`, `safety_link_failed_challenge_leaves_connected_host_alone` (FR-025, FR-026, FR-029)
- [X] T019 [P] [US6] Add `crates/link/tests/secret.rs`: a new secret per start; the file is replaced whole; on Linux `safety_link_secret_folder_wider_than_0700_refuses_start`, `safety_link_secret_file_wider_than_0600_refuses_start`, `safety_link_secret_without_xdg_runtime_dir_refuses_start`; the secret appears in no `Display` or `Debug` output and no error (FR-027)
- [X] T020 [P] [US6] Add `crates/link/tests/local_only.rs`: the listener's address is `127.0.0.1`; the peer check refuses an address that is not loopback (FR-024)
- [X] T021 [P] [US6] Add `crates/output/tests/stop_safety.rs`: `safety_source_stopped_normal_lifts_at_next_request`, `safety_source_stopped_hard_waits_for_release`, and the simulator records the changed slots of each frame (research R-4, R-5)
- [X] T022 [P] [US6] Add `apps/output/tests/common/mod.rs`: start `output-process` (`env!("CARGO_BIN_EXE_output-process")`) with a free port, a temporary `XDG_RUNTIME_DIR` or `LOCALAPPDATA` and a records file; run the test binary again as the host (`std::env::current_exe`, an environment variable naming the scripted session); read and parse the records file (data-model.md `Output process.Record line`; research R-9)
- [X] T023 [US6] Add `apps/output/tests/end_to_end.rs`: a dimmer set in the host reaches the records as a checked frame; a head aimed into a keep-out zone stops at the edge; a universe 2 request is refused and universe 1 keeps its request (FR-020, FR-023, FR-028)
- [X] T024 [US6] Add `apps/output/tests/faults_safety.rs`: `safety_killed_host_blacks_out_at_next_update`, `safety_closed_connection_blacks_out_at_fault_stage`, `safety_silent_host_blacks_out_within_one_second`, `safety_bye_gives_normal_blackout_and_keeps_aim`, `safety_bye_blackout_lifts_at_next_host_request`, `safety_hard_blackout_after_crash_stays_for_next_host`, `safety_no_host_holds_normal_blackout` (FR-022)
- [X] T025 [US6] Add `apps/output/tests/link_safety.rs`: a broken, oversized or out-of-range message from the host is refused and the records show the last state; a second host and a wrong secret are refused end to end; a watcher reads `Status` and `Frame` and its control messages are refused; a watcher that stops reading leaves the tick times unchanged; a killed output process is reported by the host, which keeps its live values (FR-021, FR-025, FR-026). Add `apps/output/tests/start.rs`: a taken port stops the start and names the port; a port outside 1024 to 65535, a missing argument and a records file that exists are refused

### Implementation for User Story 6

- [X] T026 [US6] Add `OutputLoop::source_stopped(stage, now)` in `crates/output/src/output_loop.rs`, latching blackout with `Trigger::SourceStopped` as the 250 ms rule does, and the changed slots per frame record in `crates/output/src/simulator.rs` (research R-4, R-5); T021 passes; owner review of both changes
- [X] T027 [US6] Add the challenge, answer and proof with roles in `crates/link/src/auth.rs` (data-model.md `Challenge`, `Messages.Challenge`, `Messages.Answer`, `Messages.Proof`; research R-2): `hmac` `verify_slice` for the comparison, nonces from `getrandom`, the text `dmx-link/1 client` and `dmx-link/1 server`
- [X] T028 [US6] Add the secret file in `crates/link/src/secret.rs` (data-model.md `Secret file`): 32 bytes from `getrandom`, written to a new file and moved into place; on Linux folder 0700 and file 0600 checked at start; no `Display` or `Debug` that shows the bytes; T019 passes
- [X] T029 [US6] Add `Listener` in `crates/link/src/server.rs` (loopback only, peer check, 1 s for the challenge, the pause of 1 s after a failed challenge (FR-029), one host and 4 watchers per data-model.md `Output process.Clients`) and `Client` in `crates/link/src/client.rs` (connect, challenge, proof check, a wait for `Challenge` longer than the pause, `TCP_NODELAY`, send, receive `Status`); T018 and T020 pass
- [X] T030 [US6] Add the connection threads in `apps/output/src/clients.rs`: host messages into the universe slot (data-model.md `Output process.Shared`), the venue through `Venue::build` and `SafetyCheck::update_venue` with `VenueProblems` back, blackout, release and zone protection with `Origin::Host`; a closed host connection or `Bye` sets the stop reason (data-model.md `Output process.StopReason`, `Output process.HostState`); watcher queues of one update
- [X] T031 [US6] Add the output thread in `apps/output/src/output_thread.rs`: ticks when a request arrives, at the earliest 0.9 periods after the last start and without a request after 1.5 periods, woken through a `Condvar` also by a stop reason, a blackout and a release (research R-4); copies the fresh request into `OutputLoop::request`, calls `source_stopped` for `Bye` and a closed connection, `Status` and `Frame` to the clients; no allocation per tick
- [X] T032 [US6] Add the records writer thread in `apps/output/src/records.rs` (a bounded `std::sync::mpsc::sync_channel`, one flushed line per record; data-model.md `Output process.Record line`) with `create_new`, the checked arguments in `apps/output/src/args.rs`, and wire `main.rs`: secret, listener, threads, normal blackout before the first host; `start.rs` of T025 passes
- [X] T033 [US6] Wire the engine to the link: `spawn` in `crates/engine/src/update_loop.rs` sends `Venue` after the challenge and waits for `VenueProblems`, then sends one `Request` per update through `link::Client`, and `Bye` on a clean stop; a lost link is reported through the handle and the live values stay (contracts/engine-crate.md, contracts/link-protocol.md "Order"; FR-021). The scripted host of T022 runs the real engine; T023, T024 and T025 pass

**Checkpoint**: Two processes, every frame on the records from the safety check, every fault dark
in time, only an authenticated host in control.

---

## Phase 5: User Story 2 - Blackout wins (Priority: P1)

**Goal**: Blackout from the engine wins over every source; live values stay and come back after
the release.

**Independent Test**: Set lit values, trigger blackout, keep changing values, release, and read the
records.

### Tests for User Story 2

- [X] T034 [P] [US2] Add `crates/engine/tests/blackout_safety.rs`: `safety_engine_blackout_sends_blackout_once_and_keeps_requests`, `safety_engine_sets_during_blackout_change_layers_only`, `safety_engine_release_sends_current_values` (data-model.md `State: the engine's blackout`; FR-009)
- [X] T035 [P] [US2] Add to `apps/output/tests/end_to_end.rs`: `safety_no_lit_frame_during_engine_blackout_for_any_change` and `safety_live_values_return_after_release` on the records (FR-009)

### Implementation for User Story 2

- [X] T036 [US2] Add `Engine::blackout` and `Engine::release` in `crates/engine/src/lib.rs` and the blackout state in the update loop of `crates/engine/src/update_loop.rs`; T034 and T035 pass

**Checkpoint**: No live value lights a fixture during a blackout.

---

## Phase 6: User Story 3 - The update loop on the simulator (Priority: P1)

**Goal**: The engine and the output thread run at the period in use without allocation; only changed
channels go out; a slow output lowers the rate and it climbs back.

**Independent Test**: Run both processes at 44 Hz with 512 changing channels, then with the
simulator slow, and read overruns, the period in use and allocations.

### Tests for User Story 3

- [X] T037 [P] [US3] Add `crates/engine/tests/update_loop.rs` with the fake clock: one request per period at each rate; a time that steps back counts as the last time; a rate setting outside 1 to 44 is refused (data-model.md `Engine.Rate`); the engine follows `period_in_use`; a live change reaches the next request (FR-010, FR-012)
- [X] T038 [P] [US3] Add `crates/engine/tests/no_alloc.rs` with `allocation-counter`: 0 allocations over 10,000 updates with live values, groups, steps and blackout (FR-011, SC-002)
- [X] T039 [P] [US3] Add `apps/output/tests/rate.rs`: `output_process::rate::RateRule` with fixed tick times raises the period in use at once to 1.1 × the longest of the last 8 ticks; back at normal speed the period falls by at most 10 % per second to the setting; the period never passes 1 s; with two processes, unchanged channels are not among the changed slots of a record, and a slow simulator lowers and restores the rate (data-model.md `Output process.RateRule`; FR-012). Add `apps/output/tests/latency.rs`: engine, link and output thread in one test process on one clock, the time from a live change to its frame on the simulator (SC-003); a host that sends at twice the rate does not raise the tick rate; without requests the ticks go on
- [X] T040 [P] [US3] Add `apps/output/tests/no_alloc.rs`: the tick of `output_process::output_thread` in the test process with `allocation-counter`, a fed `Shared` slot and a test `Output` that records nothing (the simulator allocates per record): 0 allocations over 10,000 ticks (FR-011)

### Implementation for User Story 3

- [X] T041 [US3] Add `RateRule` in `apps/output/src/rate.rs` (data-model.md `Output process.RateRule`; research R-5), apply it in `apps/output/src/output_thread.rs` and send the period in use in `Status` (data-model.md `Messages.Status`); `rate.rs` of T039 and T040 pass
- [X] T042 [US3] Add the engine thread in `crates/engine/src/update_loop.rs`: sleep to the next due time, the period from `Status`, the lateness histogram (data-model.md `Engine.Lateness`), `Engine::set_rate` (data-model.md `Engine.Rate`) and `Engine::period_in_use` in `crates/engine/src/lib.rs`; T037, T038 and `latency.rs` of T039 pass
- [X] T043 [US3] Add `apps/output/tests/timing.rs` (ignored, release mode): 30 s at 44 Hz with 512 changing channels and two processes; prints overruns, the 99th percentile and maximum lateness, the engine time per update with 50 fixtures, and the time of one request over the link with 1 and 16 universes per update (SC-001, SC-004, SC-005, SC-008)

**Checkpoint**: The loop keeps time on the simulator and adapts to a slow output.

---

## Phase 7: User Story 4 - Moves in small steps (Priority: P2)

**Goal**: With steps on, pan and tilt move by what the slower axis covers in one update; off, a move
goes out in one go under the DMX-14 rule.

**Independent Test**: With steps on and off, move a head with lag across a dark zone and toward a
keep-out zone, and compare the records.

### Tests for User Story 4

- [X] T044 [P] [US4] Add `crates/engine/tests/steps_safety.rs`: `safety_steps_never_exceed_slower_axis_per_update` (property, 10,000 cases, SC-006), `safety_steps_use_default_wait_without_head_speed`, `safety_steps_off_for_new_venue_and_old_file`, `safety_steps_continue_from_last_sent_on_new_target`, `safety_steps_hold_during_blackout`, `safety_steps_stop_when_profile_or_mounting_changes`, `safety_steps_off_sends_target_at_once` (data-model.md `Engine.Steps`, `Steps per update`; FR-013, FR-014)
- [X] T045 [P] [US4] Add to `apps/output/tests/end_to_end.rs`: `safety_steps_off_move_across_dark_zone_is_dark` and `safety_steps_off_move_into_keep_out_stops_at_edge` on the records (FR-014)

### Implementation for User Story 4

- [X] T046 [US4] Add `Steps` in `crates/engine/src/steps.rs` (data-model.md `Engine.Steps`, `Steps per update`; research R-7) and apply them in `Engine::update`; T044 and T045 pass

**Checkpoint**: Steps on and off both keep the DMX-14 rules on the records.

---

## Phase 8: User Story 5 - Edit mode and show mode (Priority: P2)

**Goal**: Show mode refuses every setup change; live control and blackout work in both modes.

**Independent Test**: Switch to show mode, try each setup change, then set live values.

### Tests for User Story 5

- [X] T047 [P] [US5] Add `crates/engine/tests/modes.rs`: show mode refuses a venue change, zone protection, the rate and every setup call with `Refused::ShowMode` and the venue stays unchanged; live values, clear, blackout and release work in both modes; a venue change in edit mode drops the live values of a removed fixture and keeps the others (data-model.md `Engine.Mode`; FR-016, FR-017)

### Implementation for User Story 5

- [X] T048 [US5] Add `Engine::set_mode`, `update_venue` and `set_zone_protection` with the mode check in `crates/engine/src/lib.rs`; send `Venue` after each accepted `update_venue`, and `ZoneProtection`, over the link from the update loop; T047 passes

**Checkpoint**: Every user story works on its own and end to end.

---

## Phase 9: Polish & Cross-Cutting Concerns

**Purpose**: Gates, measurements, records and review.

- [X] T049 Owner: add the fuzz test to `FUZZ_CMD` and the timing test to `PERF_CMD` in `project.config`, and `crates/link` and the package `output-process` to the project map of `AGENTS.md` sections 7 and 8 (plan, Guardrails)
- [X] T050 Owner: record E-004 in `docs/security-exceptions.md`: the output process does not check the access list of `%LOCALAPPDATA%\DMX-Studio\` on Windows (FR-027), with the reason of the spec's Assumptions and an end date
- [ ] T051 [P] Run T043 on Fedora, Windows and the venue laptop on mains power; record the numbers in `docs/items/DMX-15.md` for the owner's ASR-1 jitter limit and ASR-7 CPU budget (quickstart.md)
- [X] T052 [P] Run `scripts/check safety` and confirm the new `safety` tests are listed and pass; update the Proof table of `spec.md` with the test names, and add a section for the link to `docs/security/control-surface.md` with CS-1 to CS-9 and their tests
- [ ] T053 Run every step of `quickstart.md` on Fedora and Windows 11; record what passed in `docs/items/DMX-15.md` "How it was verified"
- [X] T054 Run `scripts/check all`; fix what fails or record it in the handover
- [X] T055 `/quality-review` and the owner's line-by-line review of the safety code: `crates/output`, `crates/link/src/auth.rs`, `secret.rs`, `server.rs`, `apps/output/src`, the blackout and steps code of `crates/engine` (SC-007)
- [X] T056 Update "Departures during build" in `plan.md`, the "Next" section and the PR text of `docs/items/DMX-15.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies.
- **Foundational (Phase 2)**: after Setup; blocks every story.
- **US1 (Phase 3)**: after Foundational.
- **US6 (Phase 4)**: after Foundational; T033 needs US1 (`Engine::update`).
- **US2, US3 (Phases 5, 6)**: engine tests after US1; their simulator tests after US6.
- **US4, US5 (Phases 7, 8)**: after US1; their simulator tests after US6.
- **Polish (Phase 9)**: after every story; T049 and T050 before T054.

### Within Each User Story

- Tests first, and they fail before the code that makes them pass.
- Types before the engine and the threads that use them.
- The owner reviews each change to `crates/output` before the next story uses it (T026).

### Parallel Opportunities

- T005 with T001 to T004 once the crates exist; T006, T007 in parallel; T009, T010, T012 in parallel.
- All test tasks marked [P] within a story.
- After US1 and US6: US2, US3, US4 and US5 touch different files except `crates/engine/src/lib.rs`
  and `apps/output/tests/end_to_end.rs`; run their implementation tasks one after another.

---

## Parallel Example: User Story 6

```bash
# Tests together:
Task: "auth_safety.rs in crates/link/tests/"
Task: "secret.rs in crates/link/tests/"
Task: "local_only.rs in crates/link/tests/"
Task: "stop_safety.rs in crates/output/tests/"
Task: "common/mod.rs in apps/output/tests/"
```

---

## Implementation Strategy

### MVP First

1. Setup and Foundational.
2. US1: the engine produces the right requests (tests in one process).
3. US6: the output process, the secured link and the end-to-end and fault tests.
4. **Stop and validate**: two processes on the simulator, faults dark in time.

### Incremental Delivery

1. US2 (blackout), then US3 (loop, rate, timing), then US4 (steps), then US5 (modes).
2. Each story adds its tests to `scripts/check safety` and keeps the earlier ones green.

---

## Notes

- [P] tasks = different files, no dependencies.
- The owner commits; every commit updates the "Next" section of `docs/items/DMX-15.md`.
- A test that must change after it passed needs the PR label `test-change`.
