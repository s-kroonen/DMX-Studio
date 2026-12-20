# Implementation Plan: Safety check and simulated output

**Branch**: `feat/DMX-14-safety-check-and-simulated-output` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-DMX-14-safety-and-simulator/spec.md`

## Summary

Two new library crates. `crates/safety` turns a requested universe into a `CheckedFrame`, the
only frame type an output accepts: it clamps each value to the profile and fixture limits, darkens
switched-off and unsafe fixtures, and keeps every beam out of zones. Per head it tracks a box in pan
and tilt that holds every position the head can have while it moves, tests that box against the
zones with the aim crate's beam and zone functions, darkens the light before a move that can reach
a dark zone, and cuts a move short at the edge of a keep-out zone. It latches blackout in two
stages and refuses built-in programs while zone protection is on for the venue and the fixture. `crates/output` holds the
`Output` trait, a simulator that records frames and can be slow, fail and disconnect, and an
`OutputLoop` that reaches blackout at the venue's fault stage within 1 s of a fault. `crates/venue`
gains the optional fields the check reads: channel limits, head speed, dimmer response time, the
default wait and the venue's safety settings ([research.md](research.md)).

## Technical Context *(from the stack decision, not chosen here; dev-standard preset)*

**Stack decision**: `docs/decisions/0002-choose-the-stack.md` (status: accepted on 2026-11-27)
**Language/Version**: Rust 1.100.0 (`rust-toolchain.toml`), edition 2024, one Cargo workspace
**Primary Dependencies**: `crates/venue` (venue, profile, fixture, zone types), `crates/aim` (`Head`, `Beam`, `beam_hits_zone`); `thiserror` for errors
**Storage**: venue folder of JSON files (DMX-12); optional new fields in `venue.json`, profiles and `fixtures.json` (R-11)
**Testing**: `cargo test --all-targets --locked` and `cargo test --doc --locked` (`TEST_CMD`); `scripts/check safety` (tests whose name contains `safety`, required); `proptest` for property tests, 10,000 cases for SC-001 and SC-002; `compile_fail` doc tests for FR-001
**Target Platform**: Windows and Linux hosts; the crates have no platform code in this item
**Performance Goals / Constraints**: the check of one frame with 50 heads and 50 zones under 5 ms, target 2 to 3 ms (SC-005); no allocation per frame (AGENTS.md section 7, timing); blackout within 1 s of a fault (QA-2, ASR-4)

**New dependencies for this feature**: `allocation-counter` 0.8.1, a dev-dependency of `crates/safety` for the test that the check allocates nothing per frame (T034; owner, 2026-12-09). The workspace forbids `unsafe` code, and a counting global allocator needs it; the crate holds that code. Checked with `scripts/verify-package crates allocation-counter 0.8.1` on 2026-12-09: it exists, licence MIT or Apache-2.0, one owner, latest release 2023-09-21, no dependencies of its own; its source (about 100 lines) was read before use. It links only into the test binary that uses it. `thiserror` 2.0.21 and `proptest` 1.12.0 are in `Cargo.lock` (verified in DMX-12); the new crates use the same versions.
**Needs a new decision record?** no. ADR 0003 places the check in the output process; this item builds the libraries that process will link.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Spec before code | spec with a Proof row per FR and SC, issue DMX-14, owner review on 2026-12-08, plan before code | pass |
| II. Humans decide | ai-assist: the owner commits; the `ARCH_CMD` line is for the owner to apply; two choices go back to the owner (below) | pass |
| III. Proven | every FR and SC has a test, except FR-026 and SC-004 (review), SC-005 (timing on the venue laptop) and SC-006 (owner review) | pass |
| IV. Secure by default | every request value is checked at the check; non-finite numbers, unknown fixtures and missing profiles make a fixture dark (FR-004); new venue fields are checked on load | pass |
| V. Transparent AI use | no watermarks | pass |
| VI. Small and simple | two crates the ADR already names; one new dev-dependency for a test (`allocation-counter`); one region model for moving and unknown heads (R-3) | pass |
| VII. Physical safety | the check is the one place on the output side; undecided zone tests count as hits; `safety` tests for every rule; the owner reviews every line (SC-006) | pass |
| VIII. Control surface | no API in this item; `Origin::Remote` cannot switch protection off, ready for the API | pass |

Re-check after Phase 1: unchanged, pass. The venue format stays at version 1 because every new
field is optional (R-11).

**Owner choices on the plan** (2026-12-08, constitution VII):

1. R-6: without a route (DMX-18) the head stops at the edge on the direct path. Accepted.
2. R-10: hard blackout sends the dark value on dimmer and shutter channels whose dark value is not
   0, and 0 elsewhere; the supervisor, without profiles, sends 0 everywhere. FR-021 changed to match.
   Replaced on 2026-12-10: hard blackout sends 0 on every channel, the same as the supervisor.
3. R-10: a normal blackout from a stopped source lifts when requests return; hard blackout and
   other faults wait for the operator. FR-023 changed to match.

## Guardrails & Security Check *(dev-standard preset)*

*GATE: pass before implementation; re-check before marking the plan done.*

- [x] No change to guardrail files, except one for the owner: `project.config` `ARCH_CMD`, the line
  in [research.md](research.md) R-13, replacing the `serial2`-only rule of DMX-13. It is run by hand
  against the new crates during the build (quickstart) before the owner applies it.
- [x] Every input from the Security & Data section has a validation step: request values against
  the limits and the fixture state (FR-002 to FR-004); new venue fields in `Profile::check` and
  `Fixture::check` (data-model.md); a time that steps back counts as the last time (contract)
- [x] Every dangerous operation has a guard and a test: hardware output goes only through
  `CheckedFrame` (compile-fail tests) and reaches only the simulator in this item; every rule has a
  `safety` test (spec Proof)
- [x] No secret or personal data: test venues are generated or hand-made geometry
- [x] `scripts/check all` is part of the verification steps ([quickstart.md](quickstart.md))

## Project Structure

### Documentation (this feature)

```text
specs/003-DMX-14-safety-and-simulator/
├── spec.md
├── plan.md                          # this file
├── research.md                      # Phase 0: R-1 to R-13
├── data-model.md                    # Phase 1: format additions, check and output types
├── quickstart.md                    # Phase 1: how to verify
├── contracts/
│   └── safety-and-output-crates.md  # Phase 1: public functions
├── checklists/requirements.md
└── tasks.md                         # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
crates/venue/src/
├── venue.rs             # + VenueParts.safety: SafetySettings
├── profile.rs           # + Channel.limit, Profile.motion, Profile.dimmer_response_ms; checks (off value, warning on a dark value other than 0)
├── fixture.rs           # + Fixture.limits, Fixture.default_wait_ms, Fixture.zone_protection; check against the profile limit
├── import_v1.rs         # v1 imports get the defaults of the new fields
└── folder/master.rs     # + optional `safety` in venue.json

crates/safety/
├── Cargo.toml           # depends on venue, aim, thiserror; dev: proptest
├── src/
│   ├── lib.rs           # public API (contracts/safety-and-output-crates.md)
│   ├── frame.rs         # CheckedFrame (private field), Request, Millis
│   ├── tables.rs        # per-venue tables: slots, limits, dark and off values, rules per fixture and zone
│   ├── region.rs        # PanTiltBox, travel time, region against zones by subdivision (R-3, R-4)
│   ├── head.rs          # HeadState: unknown, moving, settled; dark before moving (R-7)
│   ├── keep_out.rs      # cut a move at the keep-out edge, binary search (R-6)
│   ├── programs.rs      # program ranges, off values, zone protection (R-9)
│   ├── blackout.rs      # stages and latch (R-10)
│   ├── check.rs         # SafetyCheck::check: the order of the rules
│   └── report.rs        # Report, Entry, Reason, describe
└── tests/
    ├── limits_safety.rs       # FR-002, FR-003, FR-004, SC-002
    ├── zones_safety.rs        # FR-005 to FR-011, FR-013, FR-014, SC-001 (property, simulated heads with lag)
    ├── keep_out_safety.rs     # FR-010, FR-015 (planted wrong route)
    ├── unknown_safety.rs      # FR-012
    ├── programs_safety.rs     # FR-017 to FR-019
    ├── blackout_safety.rs     # FR-020, FR-021, FR-023
    ├── report.rs              # FR-016
    ├── common/                # venue builders, a simulated head with lag
    └── timing.rs              # ignored: 50 heads x 50 zones (SC-005)

crates/output/
├── Cargo.toml           # depends on safety, thiserror
├── src/
│   ├── lib.rs           # Output trait, OutputError; compile_fail doc tests (FR-001)
│   ├── simulator.rs     # Simulator, Mode, Record (FR-024)
│   └── output_loop.rs   # OutputLoop: request, tick, fault rules (FR-022)
└── tests/
    ├── simulator.rs           # FR-024
    └── faults_safety.rs       # FR-022, SC-003
```

**Structure Decision**: two new library crates in the workspace (`crates/*` is already a member
glob). `safety` depends on `venue` and `aim`; `output` depends on `safety`. Nothing depends on
`output` yet, and only `output` depends on `safety` (R-13). No `apps/` in this item: the output
process and the supervisor come with the DMX4ALL driver item.

## Complexity Tracking

No violations.

## Departures during build *(dev-standard preset)*

- The keep-out cut searches 8 steps, not 16, and the head region shrinks over time (research R-3,
  R-6; owner, 2026-12-09): the check took too long for heads in an effect.
- Program channels live in `check.rs` and `tables.rs`; there is no `programs.rs` (T032 note).
- Extra files: `crates/safety/src/test_venue.rs` (venues for the doc tests),
  `crates/output/tests/common/mod.rs`, and in `crates/venue` the changes to `zone.rs`,
  `folder/load.rs` and `folder/save.rs` for the new fields and warnings.
- `Cargo.toml`: `opt-level = 3` for `aim` and `safety` in the dev profile, so the 10,000-case zone
  properties run in about a minute, and the `cfg(coverage)` lint for the 256 cases of the
  coverage build (owner, 2026-12-09).
- Channel limits win over keep-out moves; hard blackout sends 0 on every channel; a limit that
  excludes a program off value is a venue error (owner, 2026-12-10, after `/quality-review`).
