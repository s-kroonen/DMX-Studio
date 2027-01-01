---

description: "Task list for the limits on venue files from outside (DMX-29)"
---

# Tasks: Limits for venue files from outside

**Input**: Design documents from `specs/005-DMX-29-venue-limits/`

**Prerequisites**: the owner's approval of plan.md, "Owner choices"

**Tests**: Required (constitution III). Test tasks come before the code they prove and fail first.
Tests of a safety rule have `safety` in their name.

**Organization**: by user story. "data-model.md" is the one in this folder; all code paths are in
`crates/venue/`.

## Phase 1: Setup

- [ ] T001 Record the owner's answers in `docs/items/DMX-29.md` (Choices) and `specs/005-DMX-29-venue-limits/plan.md`; set the spec to Approved

## Phase 2: Foundational

- [ ] T002 Add `src/limits.rs` with the constants of data-model.md "Limits" and "Caps on lists", and `check(&VenueParts)` that gives kind, count and limit of the first one exceeded; export the constants in `src/lib.rs`; unit test per kind at and above the limit, and the comparison of SC-001
- [ ] T003 Add `Refused::TooMany` (data-model.md "Refusal") in `src/folder/mod.rs`
- [ ] T004 Add generators to `tests/common/mod.rs`: a venue, a folder and a v1 file with a given count per kind; a sparse folder of a given size

## Phase 3: User Story 1 - Refuse a venue folder that is too large (P1) 🎯 MVP

**Goal**: a folder over a limit is refused with kind, count and limit.
**Independent Test**: `cargo test -p venue --test limits folder`

- [ ] T005 [US1] Tests in `tests/limits.rs`: total size at and above, 257 profile entries without files, each kind at and above its limit, one file above 16 MiB stays an error on that file (FR-001, FR-002, FR-004)
- [ ] T006 [US1] Add the size sum and the read budget in `src/folder/files.rs`, with a unit test for a file that grows after the sum (data-model.md Limits `MAX_VENUE_BYTES`)
- [ ] T007 [US1] Apply the profile entry count, the size sum and `limits::check` in `src/folder/load.rs`
- [ ] T008 [US1] Make `needs_backup` in `src/folder/load.rs` keep a copy over a limit, with a `safety` test in `tests/limits.rs` (FR-012)
- [ ] T009 [US1] Cap the warnings for unlisted files in `src/folder/load.rs` and the list of names in `src/folder/save.rs`, with a test of 50 files (FR-010)

## Phase 4: User Story 2 - Refuse a v1 file with too many items (P1)

**Goal**: the import applies the same limits.
**Independent Test**: `cargo test -p venue --test limits v1`

- [ ] T010 [US2] Tests in `tests/limits.rs`: each kind at and above its limit, with entries the import skips (FR-003)
- [ ] T011 [US2] Count the raw lists and call `limits::check` in `src/import_v1.rs`

## Phase 5: User Story 3 - Read the problem list (P2)

**Goal**: 20 errors and 20 warnings per item, with the number left out.
**Independent Test**: `cargo test -p venue problem`

- [ ] T012 [US3] Unit tests in `src/problem.rs` and `src/venue.rs`: 20 and 21 problems, 2000 repeated members, one error after many warnings, and `safety`: the same `has_output` with a cut list (FR-006, FR-007)
- [ ] T013 [US3] Add the counting problem list in `src/problem.rs` (data-model.md Caps on lists `MAX_PROBLEMS_PER_ITEM`) and use it in `src/venue.rs`
- [ ] T014 [US3] Cut quoted text to 40 characters in `src/venue.rs`, `src/group.rs`, `src/zone.rs` and `src/profile.rs`, with tests of 1 MB names (FR-009)
- [ ] T015 [US3] Cap the import report per item in `src/import_v1.rs`, with a test of 200 unknown fields (data-model.md Caps on lists `MAX_NOTES_PER_ITEM`, FR-008)

## Phase 6: User Story 4 - Never save a venue the studio cannot open (P2)

**Goal**: a save over a limit fails and the earlier save stays.
**Independent Test**: `cargo test -p venue --test limits save`

- [ ] T016 [US4] Tests in `tests/limits.rs`: each count and the total size over an earlier save (FR-005)
- [ ] T017 [US4] Encode `venue.json` with the other files and apply both checks in `src/folder/save.rs`, after the present `MAX_FILES` check

## Phase 7: Speed within the limits

- [ ] T018 Property test in `src/profile.rs`: `program_off_value` gives the same value as the present search (kept in the test) for generated profiles; `safety` in its name
- [ ] T019 Index program ranges by channel in `src/profile.rs`, channel limits in `src/fixture.rs`, and look profiles up in a map in `src/venue.rs` (FR-011)
- [ ] T020 Add `limits_timing` (ignored) to `tests/limits.rs` for SC-002 and SC-003; run it here in release and record the result

## Phase 8: Polish

- [ ] T021 [P] Update `specs/001-DMX-12-venue-model/` (spec edge cases, data-model.md, contract) with the limits and the exception to "load never refuses"
- [ ] T022 [P] Run the fuzz test for 60 s with its seed recorded; measure peak memory of hostile files (SC-004)
- [ ] T023 Run `scripts/check all` and `/quality-review`; fix the findings; complete the item record
- [ ] T024 Push and open the pull request into `dev` with `--body-file`

## Dependencies & Execution Order

- T001 waits for the owner; T002 to T004 come before every story.
- US1, US2 and US3 are independent after Phase 2. US4 uses the generators only.
- T018 passes on the present code before T019 changes it. Phase 7 comes after US3, which also edits
  `src/venue.rs`.
- T021 and T022 run in parallel: different files, no shared output.

## Implementation Strategy

US1 alone closes the widest hole (the folder). US2 closes the v1 file. US3 and US4 follow. One
commit per phase; each commit updates "Next" in the item record.
