---

description: "Tasks for DMX-12, venue model"
---

# Tasks: Venue model

**Input**: Design documents from `specs/001-DMX-12-venue-model/`
**Issue**: DMX-12 (`docs/items/DMX-12.md`)

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/venue-crate.md](contracts/venue-crate.md)

**Tests**: requested. The spec's Proof table names a test for every requirement, and a test is
written first and seen failing before its implementation (constitution III). Tests whose name
contains `safety` are the ones `scripts/check safety` counts.

**Organization**: grouped by user story; all paths are under `crates/venue/`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story from spec.md (US1 to US6)

---

## Phase 1: Setup

**Purpose**: dependencies and module skeleton

- [X] T001 Add `serde` (feature `derive`) 1.0.229, `serde_json` 1.0.154, `thiserror` 2.0.21, `sha2` 0.11.3 and dev-dependency `proptest` 1.12.0 to `crates/venue/Cargo.toml` (plan "New dependencies"); run `scripts/verify-package crates <name> <version>` for each and record the output in the handover
- [X] T002 Declare the modules of the plan's structure in `crates/venue/src/lib.rs` (`id`, `problem`, `profile`, `fixture`, `room`, `zone`, `group`, `venue`, `folder`, `import_v1`), each an empty file, so the crate builds

---

## Phase 2: Foundational

**Purpose**: identifiers, problems and the venue shell every story uses

**⚠️ CRITICAL**: no user story work starts before this phase is done

- [X] T003 [P] Tests for identifier and file name rules in `crates/venue/src/id.rs`: allowed characters, length 1 to 64, first character, Windows reserved names (`con`, `nul`, `com1`, `lpt1`), upper case refused (research.md R-8; FR-021)
- [X] T004 Implement the `Id` type and `file_name()` in `crates/venue/src/id.rs` per data-model.md (header: identifiers) and research.md R-8, so T003 passes
- [X] T005 [P] Implement `Problem` with a one-line `Display` in `crates/venue/src/problem.rs` per data-model.md Venue.problems, Problem.level, Problem.item, Problem.file, Problem.reason
- [X] T006 Implement the `Venue` shell in `crates/venue/src/venue.rs`: `VenueParts`, `Venue::build` that runs a list of check functions and collects every `Problem`, `problems()`, and `has_output()` returning false while any error names the fixture (contracts/venue-crate.md API; research.md R-4), with a unit test that a venue with three faults lists all three and still builds (FR-011)

**Checkpoint**: the crate builds; `Venue::build` collects problems

---

## Phase 3: User Story 1 - Describe the fixtures in use (Priority: P1) 🎯 MVP

**Goal**: profiles of every fixture in use, with channels, ranges, beam, dark values, program ranges and parts

**Independent Test**: build the profiles of the fixtures in the v1 file and check each value (spec US1 scenarios 1 to 6)

### Tests for User Story 1

- [X] T007 [P] [US1] Tests in `crates/venue/src/profile.rs` that build the 14-channel RGBW moving head, the Beamz MHL108, the KLS-120 light bar and the shared dimmer/strobe PAR from the v1 file by hand, and check: channels and fine channels (FR-001), shared channel with two NamedRanges, default beam 25/25/5 when missing and an angle range with zoom (FR-002), dark values and program, movement and reset ranges (FR-003), light bar derby and spot parts (FR-004)
- [X] T008 [US1] Tests in `crates/venue/src/profile.rs` for each rejected value: channel number above `channel_count`, two functions on one channel without ranges, overlapping NamedRanges, range above 255, beam angle 0 or above 180, negative or too large margin, empty `dark`; each gives an error Problem naming the profile, and every fixture of that profile has no output (test name contains `safety`)

### Implementation for User Story 1

- [X] T009 [US1] Implement `Profile`, `Channel`, `NamedRange`, `Axis`, `Beam`, `ProgramRange`, `Part` in `crates/venue/src/profile.rs` with the constraints of data-model.md Profile.channel_count, Profile.channels, Profile.pan, Profile.tilt, Profile.beam, Profile.dark, Profile.program_ranges, Profile.parts, Profile.name, Channel.number, Channel.function, Channel.default, NamedRange.function, NamedRange.min, NamedRange.max, Beam.shape, Beam.angle_deg, Beam.margin_deg, ProgramRange.kind, Part.kind
- [X] T010 [US1] Add `Profile.source` (data-model.md Profile.source) and `Profile.kind` (data-model.md Profile.kind) to `crates/venue/src/profile.rs`
- [X] T011 [US1] Register the profile checks in `Venue::build` in `crates/venue/src/venue.rs` so a profile error turns output off for its fixtures; T007 and T008 pass

**Checkpoint**: every profile in use can be described and checked

---

## Phase 4: User Story 2 - Patch fixtures and catch a bad patch (Priority: P1)

**Goal**: fixtures on addresses; overlaps and spans past 512 found and their fixtures switched off

**Independent Test**: spec US2 scenarios 1 to 3

### Tests for User Story 2

- [X] T012 [P] [US2] Tests in `crates/venue/src/venue.rs`: `safety_patch_overlap_switches_both_fixtures_off` (Moving Head 1 at 1/1 plus a fixture at 1/10: one error naming both fixtures and channels 10 to 14, both without output), `safety_patch_past_512_switches_fixture_off` (14 channels at 500), `patch_same_channel_other_universe_is_fine`
- [X] T013 [P] [US2] Tests in `crates/venue/src/fixture.rs`: non-finite position or angle and angles outside −360..=360 give an error; a fixture with a missing profile gives an error and no output (test name contains `safety`)

### Implementation for User Story 2

- [X] T014 [US2] Implement `Fixture` in `crates/venue/src/fixture.rs` per data-model.md Fixture.id, Fixture.profile, Fixture.address, Fixture.position, Fixture.orientation, Fixture.pan_offset_deg, Fixture.tilt_offset_deg, using `Address` from `crates/venue/src/address.rs`
- [X] T015 [US2] Implement the patch check in `crates/venue/src/venue.rs` (data-model.md Patch) and register the fixture checks; T012 and T013 pass

**Checkpoint**: a venue with profiles and fixtures builds; a bad patch switches its fixtures off

---

## Phase 5: User Story 3 - Describe the room, groups and zones (Priority: P1)

**Goal**: room, groups and zones with their checks; warnings for positions outside the room

**Independent Test**: spec US3 scenarios 1 to 4

### Tests for User Story 3

- [X] T016 [P] [US3] Tests in `crates/venue/src/room.rs`: floor with 2 points, crossing edges, a zero-length edge, size ≤ 0 each give an error and every fixture has no output (`safety_broken_room_switches_all_off`); point-in-room for the v1 L-shaped floor
- [X] T017 [P] [US3] Tests in `crates/venue/src/zone.rs`: each rule round-trips; `safety_unknown_zone_rule_loads_as_both` and `safety_missing_zone_rule_loads_as_both` (each with a warning); `safety_zero_volume_zone_switches_all_off`
- [X] T018 [P] [US3] Tests in `crates/venue/src/group.rs`: a group with a missing fixture loads with the fixtures that exist and a warning, and every fixture keeps its output (FR-009); a duplicate fixture id gives a warning and is kept once; a wrong colour gives a warning and loads as `#ffffff`
- [X] T019 [P] [US3] Test in `crates/venue/src/venue.rs`: a fixture outside the room gives a warning naming it and keeps its output (FR-023)

### Implementation for User Story 3

- [X] T020 [P] [US3] Implement `Room` and the floor and point-in-room checks in `crates/venue/src/room.rs` per data-model.md Room.size, Room.floor (research.md R-6: no maths crate)
- [X] T021 [P] [US3] Implement `Zone` with `box` and `prism` shapes and the rule with its fallback in `crates/venue/src/zone.rs` per data-model.md Zone.id, Zone.shape, Zone.rule
- [X] T022 [P] [US3] Implement `Group` in `crates/venue/src/group.rs` per data-model.md Group.id, Group.color, Group.fixtures; a group never changes `has_output`
- [X] T023 [US3] Register room, zone, group and outside-room checks in `crates/venue/src/venue.rs` and extend `has_output` with the room and zone rules of research.md R-4; T016 to T019 pass
- [X] T024 [US3] Add duplicate-identifier checks for profiles, fixtures, groups and zones in `crates/venue/src/venue.rs`, with a test

**Checkpoint**: the full in-memory venue builds and lists its problems

---

## Phase 6: User Story 4 - Save and load a venue folder without loss (Priority: P1)

**Goal**: the venue folder of research.md R-1 with master file, checksums, safe save and recovery

**Independent Test**: spec US4 scenarios 1 to 6

### Tests for User Story 4

- [X] T025 [P] [US4] Round-trip tests in `crates/venue/tests/round_trip.rs`: a hand-built venue with every kind of data, and a `proptest` strategy for generated venues; save, load, compare (FR-012, SC-002); a saved venue folder loads complete with no fixture library present and keeps `Profile.source` (FR-022); `large_venue_timing` marked `#[ignore]`, printing save and load times for 200 fixtures, 50 profiles, 20 groups, 50 zones (SC-005)
- [X] T026 [P] [US4] Tests in `crates/venue/tests/hand_edits.rs`: changed file gives a checksum warning naming it (FR-019); file missing from the folder gives an error; file in the folder but not in the master file is not read and gives a warning; `safety_path_outside_folder_refuses_venue` for `..`, absolute and drive paths (FR-020); newer `format_version` refused naming both versions (FR-013); unknown field in a file gives an error for that file; file above 16 MiB refused before parsing (FR-014); for each row of data-model.md "Effect of a missing or broken file", one test with the file missing and one with it broken, checking the stated effect (FR-024), among them `safety_missing_zones_file_switches_all_off`, `safety_broken_zones_file_switches_all_off`, `safety_missing_room_file_switches_all_off`, `safety_broken_room_file_switches_all_off`, and a test that a broken groups file loads no groups while every fixture keeps its output
- [X] T027 [P] [US4] Tests in `crates/venue/tests/save_interrupted.rs`: stop the save after writing `.saving`, after renaming to `.previous`, and before removing `.previous` (a test hook in `save.rs`, compiled only for tests); each time the next `load` gives the earlier or the new complete venue and a recovery warning (FR-015, SC-004); a save into a folder that cannot be written returns `SaveError` and the previous venue loads unchanged
- [X] T028 [P] [US4] Fuzz test in `crates/venue/tests/fuzz_load.rs`, `#[ignore]`: `proptest` cases of arbitrary bytes and mutated valid files for every file kind, written to a temporary venue folder and loaded; asserts no panic; runs until `FUZZ_SECONDS` (default 30) have passed (research.md R-5; `FUZZ_CMD`)
- [X] T029 [P] [US4] Test in `crates/venue/src/folder/files.rs`: written files are UTF-8, two-space indented, LF line endings, end with a newline, lists sorted by id

### Implementation for User Story 4

- [X] T030 [US4] Implement serde file types for room, fixtures, groups, zones and profiles in `crates/venue/src/folder/files.rs` with unknown fields refused and the field order of data-model.md, plus the 16 MiB read limit and mapping to and from the model types
- [X] T031 [US4] Implement the master file in `crates/venue/src/folder/master.rs` per data-model.md Master file.format_version, Master file.id, Master file.name, Master file.files: SHA-256 per file with `sha2`, path checks of research.md R-3 and FR-020
- [X] T032 [US4] Implement `save` in `crates/venue/src/folder/save.rs` per research.md R-2: write `<id>.saving/` with every file flushed and the master file last, swap through `<id>.previous/`, remove `.previous`; file names from `Id::file_name()`
- [X] T033 [US4] Implement `load` in `crates/venue/src/folder/load.rs`: recovery of research.md R-2, master file, refusals of contracts/venue-crate.md `Refused`, per-file parse with problems instead of refusal and the effect per file kind of data-model.md "Effect of a missing or broken file" (FR-024), checksum warnings, extra-file warnings, then `Venue::build`; T025 to T029 pass
- [X] T034 [US4] Expose `load` and `save` in `crates/venue/src/lib.rs` per contracts/venue-crate.md

**Checkpoint**: venues save and load as folders; the MVP is complete (US1 to US4)

---

## Phase 7: User Story 5 - Import the venue of the previous version (Priority: P2)

**Goal**: the v1 file imports into a venue with a report of skipped parts and guessed values

**Independent Test**: import `docs/research/previous-version/venue-config-2026-11-26.json`

### Tests for User Story 5

- [X] T035 [P] [US5] Test in `crates/venue/tests/import_v1.rs` on the v1 file: three fixtures at 1/1, 1/15, 1/29 with positions and orientations, group "all" with all three, 8 profiles including the laser, room with 6 floor points; the report lists `animations`, `patterns`, `audio`, `room.objects`, `room.animation_points` as skipped and every guessed dark value and program range (FR-018, SC-001)
- [X] T036 [P] [US5] Tests in `crates/venue/src/import_v1.rs`: v1 ids with upper case or other characters are cleaned with a warning (research.md R-8); a v1 file with an unknown field lists it as skipped; a file that is not v1 JSON gives `Refused`

### Implementation for User Story 5

- [X] T037 [US5] Implement tolerant v1 serde types in `crates/venue/src/import_v1.rs` for the fields of the v1 file
- [X] T038 [US5] Implement the mapping to `VenueParts` in `crates/venue/src/import_v1.rs` per research.md R-7: channels map and custom channels to Channel and NamedRange, `role_ranges` to shared-channel NamedRanges, profile `zones` to Parts, dark values from the dimmer channel, program, movement and reset ranges from `macro`, `mode`, `reset` functions and channel labels, each guess in `ImportReport.guessed`
- [X] T039 [US5] Expose `import_v1` in `crates/venue/src/lib.rs`; T035 and T036 pass

**Checkpoint**: the real venue imports

---

## Phase 8: User Story 6 - Keep laser profiles without driving them (Priority: P3)

**Goal**: laser profiles survive save and load; laser fixtures have no output

**Independent Test**: spec US6 scenarios 1 and 2

- [X] T040 [P] [US6] Tests in `crates/venue/src/venue.rs`: `safety_laser_fixture_has_no_output`; laser profile from the v1 file round-trips equal through save and load (FR-017)
- [X] T041 [US6] Extend `has_output` in `crates/venue/src/venue.rs` with the laser rule of research.md R-4; T040 passes

---

## Phase 9: Polish & Cross-Cutting

- [X] T042 Run `FUZZ_SECONDS=600 scripts/check fuzz` and record the result in the handover (SC-003)
- [X] T043 Run `scripts/check safety` and check that it lists the tests named in spec SC-006
- [X] T044 Run `scripts/check all`; coverage at or above 80 % changed and total (install `cargo-llvm-cov` first if missing)
- [ ] T045 Manual checks of quickstart.md: v1 import on Fedora and Windows (SC-001), venue folder moved between Windows and Fedora (SC-007), `large_venue_timing` on the venue laptop (SC-005)
- [ ] T046 Owner review of the venue folder layout against `docs/research/venue-storage-layout.md` (FR-016, Proof kind review); fill the Proof outcomes in the handover and the "How it was verified" section of `docs/items/DMX-12.md`; update its "Next" section

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)** → **Foundational (Phase 2)** → user stories
- **US1** (profiles) before **US2** (fixtures need profiles)
- **US2** before **US3** (outside-room warning and group checks need fixtures)
- **US4** (folder) needs US1 to US3 for the file types
- **US5** (v1 import) needs US1 to US3; its save-and-load step needs US4
- **US6** needs US1 and US2; its round-trip test needs US4
- **Polish** after every story

### Within Each User Story

- Tests first, seen failing, then the implementation
- Model types before the checks registered in `venue.rs`

### Parallel Opportunities

- T003 and T005 (different files); T004 after T003
- In US1: T007, then T008 (same file)
- In US3: tests T016 to T019, then T020 to T022
- In US4: tests T025 to T029
- US5 and US6 in parallel once US4 is done

---

## Parallel Example: User Story 3

```text
Task: "T016 room tests in crates/venue/src/room.rs"
Task: "T017 zone tests in crates/venue/src/zone.rs"
Task: "T018 group tests in crates/venue/src/group.rs"
Task: "T019 outside-room test in crates/venue/src/venue.rs"
```

---

## Implementation Strategy

### MVP First

1. Phases 1 and 2
2. US1 to US3: the in-memory venue with every check
3. US4: save and load; **stop and validate** with the round-trip, interrupted-save and fuzz tests
4. US5 and US6

### Incremental Delivery

Each checkpoint leaves `cargo test -p venue` green; the owner reviews and commits per checkpoint
(ai-assist).

---

## Notes

- Tests named with `safety`: T008, T012, T013, T016, T017, T026, T040 (SC-006)
- No task changes a guardrail file
- Each commit updates the "Next" section of `docs/items/DMX-12.md` (AGENTS.md section 7)
