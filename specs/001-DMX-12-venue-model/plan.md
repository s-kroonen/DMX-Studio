# Implementation Plan: Venue model

**Branch**: `feat/DMX-12-venue-model` | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md) | **Issue**: DMX-12 (`docs/items/DMX-12.md`)

**Input**: Feature specification from `specs/001-DMX-12-venue-model/spec.md`

## Summary

`crates/venue` gains the typed venue model (profiles with beam, dark values and program ranges;
fixtures; patch; groups; room; zones with a rule), a check that lists every problem as an error or
a warning and switches output off for items with errors, a venue folder of JSON files with a master
file and checksums, a safe folder save with recovery on load, and an import of the v1 venue file
with a report. Fixture library, packages and show files follow in DMX-20, DMX-21 and DMX-22 on
the same folder format.

## Technical Context *(from the stack decision, not chosen here; dev-standard preset)*

**Stack decision**: `docs/decisions/0002-choose-the-stack.md` (status: accepted)
**Language/Version**: Rust, edition 2024, toolchain from `rust-toolchain.toml` (rust-version 1.100)
**Primary Dependencies**: serde with strict loading (ADR 0002, C-9)
**Storage**: a folder of JSON files per venue with a master file, format version 1 ([research.md](research.md) R-1; JSON or TOML left to this spec by ADR 0002)
**Testing**: `cargo test --all-targets --locked` (`TEST_CMD`), `scripts/check safety` (tests named `safety`), coverage through `cargo llvm-cov` (80 % changed and total)
**Target Platform**: host on Windows and Linux
**Performance Goals / Constraints**: SC-005: a large venue saves and loads in under 1 s each; measured estimate under 1 ms to parse

**New dependencies for this feature** (checked with `scripts/verify-package crates <name> <version>`, 2026-12-07: each exists at the pinned version, licence as listed):

| Crate | Version | Kind | Why | Licence |
|---|---|---|---|---|
| `serde` (feature `derive`) | 1.0.229 | normal | typed file types, unknown fields refused (ADR 0002 C-9) | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | normal | the JSON file format (R-1) | MIT OR Apache-2.0 |
| `thiserror` | 2.0.21 | normal | typed errors in libraries (AGENTS.md section 7) | MIT OR Apache-2.0 |
| `sha2` | 0.11.3 | normal | file checksums in the master file (FR-019) | MIT OR Apache-2.0 |
| `proptest` | 1.12.0 | dev | round-trip over generated venues and the fuzz tests (R-5) | MIT OR Apache-2.0 |
| `tempfile` | 3.27.0 | dev | private, randomly named scratch folders for tests, instead of fixed names in the shared temp folder (SAST finding `temp-dir`); already in `Cargo.lock` through `proptest` | MIT OR Apache-2.0 |

**Needs a new decision record?** No: JSON is one of the two formats ADR 0002 leaves to this spec;
the folder layout is recorded in the research note and the item record.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Spec before code | spec with Proof table, issue DMX-12, plan before code | pass |
| II. Humans decide | ai-assist: the owner commits; `FUZZ_CMD` change listed for the owner | pass |
| III. Proven | every FR and SC has a Proof row; fuzz, timing and the Windows–Linux move named as manual runs | pass |
| IV. Secure by default | every file size-limited, strictly parsed and fully checked; paths stay inside the folder; safe save | pass |
| V. Transparent AI use | no watermarks | pass |
| VI. Small and simple | one crate, five crates.io dependencies, no maths crate; library, packages and shows left to their own items | pass |
| VII. Physical safety | every error switches output off for the items concerned (R-4); the rules sit in one function with `safety` tests; DMX-14 enforces it on the output side; the owner reviews every line (ai-assist) | pass |
| VIII. Control surface | no API in this feature | not applicable |

Re-check after Phase 1: unchanged, pass. Loading a venue with errors instead of refusing it is an
owner decision (2026-12-04) and stays inside VII because errors mean no output.

## Guardrails & Security Check *(dev-standard preset)*

- [x] No change to guardrail files, except one for the owner: `project.config`
  `FUZZ_CMD="cargo test -p venue --locked --test fuzz_load -- --ignored"` (the test reads
  `FUZZ_SECONDS` for its run length), replacing `"none"   # no parser yet; DMX-12 sets this`
- [x] Every input from the Security & Data section has a validation step: size limit, version,
  path check, strict parse, full check with levels (R-3); v1 import through its own types (R-7)
- [x] Every dangerous operation has a guard and a test: file read (size limit), path from the
  master file (inside the folder), file names (R-8), folder save (interrupted-save tests)
- [x] No secret or personal data: test data is the v1 file already in the repository
- [x] `scripts/check all` is part of the verification steps ([quickstart.md](quickstart.md))

## Project Structure

### Documentation (this feature)

```text
specs/001-DMX-12-venue-model/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/venue-crate.md
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
crates/venue/
├── Cargo.toml
├── src/
│   ├── lib.rs           # public API: load, save, import_v1, Venue
│   ├── address.rs       # exists: universe and channel
│   ├── id.rs            # identifier and file name rules (R-8)
│   ├── profile.rs       # Profile, Channel, NamedRange, Axis, Beam, ProgramRange, Part
│   ├── fixture.rs       # Fixture, position, orientation
│   ├── room.rs          # Room, floor shape and point-in-room checks
│   ├── zone.rs          # Zone, shapes, rule (unknown → both)
│   ├── group.rs
│   ├── problem.rs       # Problem, level, item
│   ├── venue.rs         # Venue::build, patch check, problems, has_output (R-4)
│   ├── folder/
│   │   ├── master.rs    # master file, checksums, path checks
│   │   ├── files.rs     # file types (serde), size limit
│   │   ├── load.rs      # load, recovery of a stopped save
│   │   └── save.rs      # folder save and swap (R-2)
│   └── import_v1.rs     # v1 types, mapping, ImportReport
└── tests/
    ├── round_trip.rs    # proptest over generated venues; large_venue_timing (ignored)
    ├── save_interrupted.rs
    ├── hand_edits.rs    # checksum warnings, extra and missing files, paths outside
    ├── import_v1.rs     # the v1 file: expected venue and report
    └── fuzz_load.rs     # ignored by default; FUZZ_CMD runs it
```

**Structure Decision**: one library crate, `crates/venue`, as AGENTS.md section 8 names it
(venue: model, storage). File types stay apart from model types so the model never holds unchecked
values; the folder code sits in its own module, which DMX-20 and DMX-22 reuse for the library and
show files.

## Complexity Tracking

No violations.

## Departures during build *(dev-standard preset)*

- **No separate file types (T030).** The model types carry the serde derives and
  `deny_unknown_fields` and are written to the files directly; a second set of file types would
  only copy them. `folder/files.rs` holds the read limit, JSON writing and checksums.
- **`Refused::NotAVenueFile`.** `import_v1` refuses a file that is not v1 JSON with this variant
  (T036). `TooLarge` carries no byte count (the read stops at the limit), and `Io` and `SaveError`
  carry the system message; `contracts/venue-crate.md` matches the code.
- **`serde_json` feature `float_roundtrip`.** Without it some generated `f64` values change in the
  last digit on load and the round-trip test fails (FR-012).
- **Integration tests start with `#![cfg(test)]`.** The workspace lint denies `unwrap` outside test
  code; the attribute marks the files under `tests/` as test code, so no lint is switched off.
- **v1 safety zones skipped, output off (owner decision of 2026-12-06).** Their format is not
  documented, so the import lists each one as skipped instead of guessing a shape. A v1 file with
  safety zones imports with an error, no zones and every fixture off (like a missing zones file,
  FR-024); the real v1 file has none.
- **Save and load delete only venue copies (quality review, owner decision).** `save` refuses a
  target folder that is not empty unless it is a venue folder whose `venue.json` lists every file
  in it, a `.saving` entry that holds anything other than venue files, and a `.previous` entry that
  is not a venue folder (`SaveError` step `check`; nothing changes). Load restores or removes
  leftovers under the same rules; anything else stays, with a warning. Folders are flushed before
  the swap on Unix. Tests in `tests/save_interrupted.rs`.
- **Only regular files are read; Windows device names are refused (quality review).** A master-file
  path whose segment is a device name (`con`, `aux`, `com1` … before the first `.`) refuses the
  venue like a path outside the folder (FR-020, FR-021). A folder, link, pipe or device in place of
  a listed file is not opened and gives an error for that file; a link on the way to a file (for
  example `profiles` as a link) is not followed.
- **Limits for memory and time (quality review, owner decision of 2026-12-06).** Overlap checks of
  the patch and of named ranges sort and sweep, giving one problem per fixture or range instead of
  one per pair; an outline over `MAX_OUTLINE_POINTS` (1024) is an error before the crossing check;
  `venue.json` may list at most `MAX_FILES` (4096) files and no path twice. The outside-room check
  runs only for a valid room. Tests with 20 000 fixtures, 50 000 ranges and 200 000 outline points.
- **Third quality review (owner decision of 2026-12-06).** An outline must enclose at least
  1 cm² (three points on one line passed the crossing check and left output on); a save encodes
  every file and reads it back before anything on disk changes, so a number that is not finite or
  two profiles with one identifier refuse the save (step `check`) instead of writing a folder the
  next load cannot read; the v1 import gives identifiers that clean to the same one a `-2`, `-3`
  suffix; labels in overlap reasons are cut to 40 characters; a master-file path segment ending in
  `.` is refused. Total size and count limits, and the unknown zone rule on save, are a follow-up
  item in `TODO.md`.
- **Fourth quality review (2026-12-06).** An empty target folder is removed before the swap
  instead of kept as `.previous`, so a stopped first save never blocks the next one; colliding v1
  identifiers keep a counter per identifier; save refuses a file above `MAX_FILE_BYTES`; a v1 room
  without a size gives an error; `com0` and `lpt0` are reserved; the fuzz run prints its seed and
  `FUZZ_SEED` replays it. `load` accepts any safe path in `venue.json` (for example `extra/p.json`),
  while `save` writes only its own layout and refuses to overwrite such a folder: a venue loaded
  from one saves to a new folder.
- **Fifth quality review (owner decision of 2026-12-06).** A venue that loaded with an unreadable
  file still saves, and the earlier save stays as `<name>.backup-<seconds>` (never removed by save
  or load). Save refuses more than `MAX_FILES` files. A copy is removed with `venue.json` last, so
  a removal that stops part-way never blocks the next save; a leftover that cannot be removed is a
  warning on load. `Stop::FailWriting` and `Stop::FailSwapping` stand for a write and a rename
  error in the tests. The v1 import lists role ranges and part channels it drops and a custom
  default it does not use (the real v1 file: one more skipped part, a strobe range on a profile
  without a strobe channel). An unknown v1 `fixture_type` and the zoom angle rule are follow-up
  items.
- **Sixth quality review (owner decisions of 2026-12-06).** The backup is decided from the copy
  on disk, not from the venue in memory: save (prepare and clean-up) and load keep an earlier copy
  that holds a file that does not read as `<name>.backup-<seconds>`. A v1 channel with two
  functions and no value ranges imports with both functions as overlapping ranges, so the profile
  check gives an error and its fixtures have no output, also after a save and a load (the real v1
  file: the unused profile `cheap-par-shared-dimmer-strobe-4ch`; the Windows test folder is saved
  again, the Linux one waits for the owner on Fedora). A pan or tilt channel without its range is
  a profile error; a zone thinner than 1 mm is an error; the fuzz cases save each loaded venue and
  load it again. Backups that pile up and group content rewritten on save are follow-up items.
- **Patch arithmetic cannot overflow (quality review).** A profile with 0 channels gave a panic in
  the patch check (`0 + 0 - 1`); the span of a fixture uses checked arithmetic. The fuzz tests
  damage up to three files per case, change the real v1 file, and a property test sets arbitrary
  numbers across files (`tests/fuzz_load.rs`).
- **Duplicate identifiers.** Profiles, fixtures and zones give an error (a zone used twice switches
  every fixture off, like any zone error); a group used twice gives a warning, since groups never
  change output (FR-009, owner decision of 2026-12-05; the spec edge case says the same).
- **A channel number appears once per profile.** `data-model.md` allows a number twice with
  separate value ranges; the build models a shared channel as one Channel with NamedRanges per
  function (as the v1 import does), so a repeated number is an error.
- **Test-only stop points are public but hidden.** `Stop` and `save_until` are `#[doc(hidden)]`
  public items instead of "compiled only for tests" (T027): integration tests in `tests/` cannot
  reach `cfg(test)` items, and a test-only Cargo feature adds more than it saves.
- **Saved folders as test data.** `tests/data/saved-on-windows/` and `saved-on-linux/` (manual
  check SC-007) are read by `tests/saved_folders.rs`: both load equal to the v1 import, and a save
  writes the same bytes. `tests/common/mod.rs` holds the helpers the integration tests share.
- **Guessed dark values stay in the import report (owner decision).** The v1 import guesses the
  dark value of each profile and lists it in `ImportReport.guessed`; the imported venue gives no
  warning for it, and its fixtures keep output. The import UI shows the report.
- **Example and run configurations for the manual checks (T045).** `examples/venue_check.rs`
  imports, saves and compares venues for SC-001 and SC-007; `tests/saved_folders.rs` does the
  compare on every test run. `.run/` holds RustRover run configurations for the `scripts/check`
  stages and the builds only (owner request). No new dependency.
- **`scripts/verify-package` (T001)** ran on 2026-12-07, once `jq` was installed; before that,
  `cargo info` gave the version, licence and repository of each crate.
