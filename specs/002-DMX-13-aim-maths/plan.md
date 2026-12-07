# Implementation Plan: Aim maths

**Branch**: `feat/DMX-13-aim-maths` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/002-DMX-13-aim-maths/spec.md`

## Summary

A new library crate, `crates/aim`, turns the placement of a fixture, the calibration of its
profile and a pan and tilt into a beam in room coordinates, aims a head at a room point, and tests
the beam cone with its margin against a zone. `crates/venue` gains one optional block per profile,
the calibration, which says where the beam of that make points at a reference pan and tilt and
which way each axis turns. The maths is plain `f64` vector and rotation code with no new crate:
spherical angles in the frame of the housing, an active rotation for the placement, and a zone
test that subdivides the zone and counts every undecided part as a hit ([research.md](research.md)).

## Technical Context *(from the stack decision, not chosen here; dev-standard preset)*

**Stack decision**: `docs/decisions/0002-choose-the-stack.md` (status: accepted on 2026-11-27)
**Language/Version**: Rust 1.100.0 (`rust-toolchain.toml`), edition 2024, one Cargo workspace
**Primary Dependencies**: `crates/venue` (types: `Fixture`, `Profile`, `Axis`, `Beam`, `Zone`, `Shape`); `thiserror` for the error type
**Storage**: venue folder of JSON files (DMX-12); the profile file gains an optional `calibration` object
**Testing**: `cargo test --workspace --locked`; `scripts/check safety` (tests whose name contains `safety`); `proptest` for the property tests; coverage through `scripts/check coverage`
**Target Platform**: Windows and Linux hosts; the crate has no platform code
**Performance Goals / Constraints**: aiming and the zone test for 50 heads and 50 zones under 1 ms in total (SC-005), so the safety check fits in one update at 44 Hz (QA-1, ASR-1); no allocation in the beam and aim functions, so the output process can call them in its loop (AGENTS.md section 7, timing)

**New dependencies for this feature**: none. `thiserror` 2.0.21 and `proptest` 1.12.0 are in the workspace through `crates/venue` (verified in DMX-12); `crates/aim` adds them as its own dependency and dev-dependency at the same versions, so `Cargo.lock` gains no package.
**Needs a new decision record?** no

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Spec before code | spec with a Proof row per FR and SC, issue DMX-13, plan before code | pass |
| II. Humans decide | ai-assist: the owner commits; the `ARCH_CMD` line is listed for the owner | pass |
| III. Proven | every FR and SC has a test, except SC-005 (timing on the venue laptop, manual) and FR-011 (review) | pass |
| IV. Secure by default | every number entering `crates/aim` is checked for finite values and ranges (FR-010); the calibration is checked on load like every venue field | pass |
| V. Transparent AI use | no watermarks | pass |
| VI. Small and simple | one new crate with no new package; the calibration is one optional block in the profile | pass |
| VII. Physical safety | the zone test counts every undecided case as a hit; `safety` property tests compare it against a dense ray sample; enforcement stays in DMX-14 on the output side; the owner reviews every line | pass |
| VIII. Control surface | no API in this feature | not applicable |

Re-check after Phase 1: unchanged, pass. The calibration changes the venue profile format, which
stays at version 1 because the field is optional (R-6).

## Guardrails & Security Check *(dev-standard preset)*

*GATE: pass before implementation; re-check before marking the plan done.*

- [x] No change to guardrail files, except one for the owner: `project.config`
  `ARCH_CMD="! cargo tree --workspace --locked -e normal -i serial2 2>/dev/null | grep -q ."`,
  replacing `"none"   # one crate; DMX-13 adds the second crate and sets this`. It fails when any
  crate depends on `serial2`; DMX-14 narrows it to "only `crates/output`" when that crate exists
  (R-8)
- [x] Every input from the Security & Data section has a validation step: finite values, axis
  ranges above 0, beam angle at most 180 degrees, DMX values within the axis (FR-010); the
  calibration is checked in `Profile::check` with errors that switch the profile's fixtures off
- [x] Every dangerous operation has a guard and a test: none reachable; the zone test, whose miss
  would let a beam into a zone, has `safety` property tests (FR-008, SC-003)
- [x] No secret or personal data: test data is hand-computed geometry and the v1 venue file
- [x] `scripts/check all` is part of the verification steps ([quickstart.md](quickstart.md))

## Project Structure

### Documentation (this feature)

```text
specs/002-DMX-13-aim-maths/
├── spec.md
├── plan.md              # this file
├── research.md          # Phase 0: maths decisions
├── data-model.md        # Phase 1: calibration, frames, aim types
├── quickstart.md        # Phase 1: how to verify
├── contracts/
│   └── aim-crate.md     # Phase 1: public functions of crates/aim
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
crates/venue/src/
├── profile.rs           # + Calibration, AxisDirection; Profile.calibration with a default
└── import_v1.rs         # v1 profiles get the default calibration (no field in v1)

crates/aim/
├── Cargo.toml           # depends on venue, thiserror; dev: proptest
├── src/
│   ├── lib.rs           # public API (contracts/aim-crate.md)
│   ├── vec3.rs          # Vec3 and Rotation (3x3), f64, no allocation
│   ├── head.rs          # Head: placement + calibration + fixture offsets, built from venue types
│   ├── dmx.rs           # DMX value <-> degrees per axis, 8 and 16 bit
│   ├── beam.rs          # forward: pan and tilt -> Beam (start, direction, half-angle)
│   ├── aim.rs           # inverse: point -> candidate pairs -> nearest
│   ├── zone_test.rs     # cone against box and prism, subdivision, undecided = hit
│   └── error.rs         # AimError (thiserror)
└── tests/
    ├── mounting.rs      # floor, ceiling, wall, Moving Head 1 (hand-computed)
    ├── calibration.rs   # Beamz front, head pointing left, mirrored, 180 degree offset
    ├── round_trip.rs    # property: aim then beam within 0.1 degree; DMX half step
    ├── zone_safety.rs   # property, names contain `safety`: no missed hit against a ray sample
    └── timing.rs        # ignored: 50 heads x 50 zones under 1 ms (SC-005)
```

**Structure Decision**: one new library crate in the workspace (`crates/*` is already a member
glob). `crates/aim` depends on `crates/venue` for the types (owner choice, 2026-12-07); `venue`
does not depend on `aim`. The safety check (DMX-14) and the 3D view (DMX-17) call `crates/aim`.

## Complexity Tracking

No violations.

## Departures during build *(dev-standard preset)*

- [none yet]
