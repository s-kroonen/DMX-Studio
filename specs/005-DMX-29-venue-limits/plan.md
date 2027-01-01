# Implementation Plan: Limits for venue files from outside

**Branch**: `claude/admiring-archimedes-ex6cop` | **Date**: 2027-01-01 | **Spec**: [spec.md](spec.md) | **Issue**: DMX-29 (`docs/items/DMX-29.md`)

**Input**: Feature specification from `specs/005-DMX-29-venue-limits/spec.md`

## Summary

One check of counts, shared by the folder load, the v1 import and the save, refuses a venue over a
limit. The load adds up file sizes before it reads and reads within what is left. Problems go
through a list that counts per item and level and ends with the number left out. Three searches
that grow with the product of two counts become lookups.

## Owner choices

The build starts after the owner approves these:

1. **The limit values** in [data-model.md](data-model.md), "Limits".
2. **Inner lists refuse too.** A profile with 513 channels refuses the whole venue. Today it is an
   error on the profile, and only its fixtures are off. Proposed because the criterion asks that a
   venue over a limit fails to load. It is an exception to the DMX-12 choice "load never refuses a
   venue for faulty items" (2026-12-04).
3. **One file above 16 MiB stays an error on that file** and is left out of the total, as DMX-12 and
   its test have it. The other choice is to refuse the folder; that changes an existing test.

## Technical Context *(from the stack decision, not chosen here; dev-standard preset)*

**Stack decision**: `docs/decisions/0002-choose-the-stack.md` (status: accepted)
**Language/Version**: Rust, edition 2024, toolchain from `rust-toolchain.toml`
**Primary Dependencies**: `serde`, `serde_json`, `thiserror` (already in `crates/venue`)
**Storage**: the venue folder, format version 1, unchanged
**Testing**: `cargo test --all-targets --locked`, `scripts/check safety`, coverage 80 % changed and total
**Target Platform**: host on Windows and Linux
**Performance Goals / Constraints**: SC-002 (2 s at the limits), SC-003 (100 ms to refuse by size), SC-004 (512 MB)

**New dependencies for this feature**: none
**Needs a new decision record?** No

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Spec before code | spec with Proof table, issue DMX-29, plan before code | pass |
| II. Humans decide | the owner approves the values and the choices above; no guardrail file changes | pass |
| III. Proven | every FR and SC has a Proof row; timing and memory are named manual runs | pass |
| IV. Secure by default | the limits are the guard on input from outside; each has a test at and above it | pass |
| V. Transparent AI use | no watermarks | pass |
| VI. Small and simple | one module with constants and one check; no dependency, no setting | pass |
| VII. Physical safety | `crates/safety` and `crates/output` are not touched; `has_output` comes from the full check before the list is cut (FR-007, `safety` test); a refused venue never reaches the engine | pass |
| VIII. Control surface | no API in this feature | not applicable |

Re-check after Phase 1: unchanged, pass.

## Effect on the lights

- A venue within the limits: the same parts, the same `has_output`, the same values.
- A venue over a limit: refused before the engine has it; the host keeps the venue it has.
- The output process builds the venue it receives with `Venue::build`, which refuses nothing. It
  gets the capped problem list and the same output decisions.
- `Profile::program_off_value` is read by `crates/safety` for blackout. Its result must not change:
  a property test compares the indexed search with the present one.

## Guardrails & Security Check *(dev-standard preset)*

- [x] No change to guardrail files
- [x] Every input from the Security & Data section has a validation step: size sum, read budget, counts
- [x] The dangerous operation (file reads) has a guard and a test
- [x] No secret or personal data
- [x] `scripts/check all` is part of the verification steps ([quickstart.md](quickstart.md))

## Project Structure

### Documentation (this feature)

```text
specs/005-DMX-29-venue-limits/
├── spec.md  plan.md  research.md  data-model.md  quickstart.md  tasks.md
├── contracts/venue-crate.md
└── checklists/requirements.md
```

### Source Code (repository root)

```text
crates/venue/
├── src/
│   ├── limits.rs        # added: constants, count check, quoted text
│   ├── problem.rs       # list that counts per item and level
│   ├── venue.rs         # profile map; problems through the list
│   ├── profile.rs       # program ranges by channel
│   ├── fixture.rs       # channel limits by channel
│   ├── group.rs  zone.rs   # quoted text cut
│   ├── import_v1.rs     # raw counts, count check, capped report
│   └── folder/          # files.rs: sizes, read budget; load.rs; save.rs; mod.rs: TooMany
├── examples/venue_check.rs
└── tests/limits.rs      # added: each limit at and above, folder, v1 and save; limits_timing
```

**Structure Decision**: everything stays in `crates/venue`. `crates/ui` and `apps/studio` belong to
the DMX-16 session and are not touched.

## Design

- `limits::check(&VenueParts)` gives the first count above its limit. `load` and `import_v1` call
  it before `Venue::build_with`, `save` before it encodes.
- `load` counts profile entries of `venue.json` before it reads a file. `master::parse` and
  `MAX_FILES` stay, with their tests.
- `import_v1` counts the raw `fixture_profiles`, `room.fixtures`, `groups` and `room.safety_zones`
  before it converts them, so entries it skips count; `limits::check` covers the inner lists.
- `save` encodes `venue.json` with the other files, so the total holds every byte a load reads.
- `needs_backup` reads a copy through the same size and count checks: over a limit means keep.

## Complexity Tracking

No violations.

## Departures during build *(dev-standard preset)*

- None yet.
