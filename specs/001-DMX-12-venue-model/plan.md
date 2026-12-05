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

**New dependencies for this feature** (checked with `cargo info`, 2026-12-04; `scripts/verify-package` to run once `jq` is installed):

| Crate | Version | Kind | Why | Licence |
|---|---|---|---|---|
| `serde` (feature `derive`) | 1.0.229 | normal | typed file types, unknown fields refused (ADR 0002 C-9) | MIT OR Apache-2.0 |
| `serde_json` | 1.0.154 | normal | the JSON file format (R-1) | MIT OR Apache-2.0 |
| `thiserror` | 2.0.21 | normal | typed errors in libraries (AGENTS.md section 7) | MIT OR Apache-2.0 |
| `sha2` | 0.11.3 | normal | file checksums in the master file (FR-019) | MIT OR Apache-2.0 |
| `proptest` | 1.12.0 | dev | round-trip over generated venues and the fuzz tests (R-5) | MIT OR Apache-2.0 |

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
- **v1 safety zones skipped.** The v1 file holds no zones, and their format is not documented; the
  import lists `safety_zones` as skipped instead of guessing a shape.
- **Stray `.saving` file.** Recovery removes a `.saving` or `.previous` entry that is a file as well
  as one that is a folder (`remove_any`); the interrupted-save tests found the case.
- **Example and run configurations for the manual checks (T045).** `examples/venue_check.rs`
  imports, saves and compares venues for SC-001 and SC-007; `.run/` holds RustRover run
  configurations for these and for SC-005 (owner request). No new dependency.
- **`scripts/verify-package` not run (T001).** It needs `jq`, which is missing on the build
  machine; `cargo info` gave the version, licence and repository of each crate instead.
