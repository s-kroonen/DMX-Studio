# DMX-13: Aim maths: from a point in the room to pan and tilt

## Goal

A head with a position and mounting gets the pan and tilt that point its beam at a room point, and
the beam of any pan and tilt is known. The safety check and the 3D view use the same functions.

## Scope

- In: `crates/aim`: forward and inverse functions, reach, fine channels, beam volume against a zone.
  `crates/venue`: the calibration fields of a profile (reference values, beam direction relative to
  the housing, direction of each axis), with a default for profiles without them.
- Out: calibration solver, movement over time, the route around zones (DMX-18).

## Research

- [Maths](../research/stack-api-storage-libraries.md): C-10.
- [Venue file of the previous version](../research/previous-version/venue-config-2026-11-26.json): mounting and calibration of the real heads.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | The profile defines the beam; the default is a cone plus a margin | lights have different beam types | owner |
| 2026-12-07 | Two precision bounds: the angle maths within 0.1 degree; the DMX value within half a step, with the coarse-only error reported | one coarse step of a 540 degree pan is about 2.1 degree | owner |
| 2026-12-07 | Of the reachable pan and tilt pairs, the one nearest the current pan and tilt wins; a tie goes to the pan nearest the middle of its range | least movement; answers the open question | owner |
| 2026-12-07 | Pan and tilt are centred: the middle DMX value is pan 0 and tilt 0, tilt 0 points straight out of the base; per-fixture offsets and invert flags correct the real head | profiles do not say where DMX 0 points | owner |
| 2026-12-07 | The centred zero is the default only: a profile carries a calibration (reference DMX values, beam direction relative to the housing front, normal or mirrored axes) | heads of different makes point differently at the same values (Beamz to the display, others to the left) | owner |
| 2026-12-07 | Orientation is yaw about `z`, then pitch about `y`, then roll about `x`; the housing front is the side of the display | stated from scratch; the aiming of v1 is not reused | owner |
| 2026-12-07 | Order of the computation: placement, then profile calibration, then the offsets and invert flags of the fixture | a placed fixture takes the calibration of its profile | owner |
| 2026-12-07 | `crates/aim` uses the venue types of `crates/venue` (DMX-12) | one definition of position, orientation, axes, beam and zones; the code waits for the DMX-12 merge | owner |

## Spec

[`specs/002-DMX-13-aim-maths/`](../../specs/002-DMX-13-aim-maths/spec.md), written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- None.

## Next

- Owner review of the change; the PR gets the label `test-change` (one line list in
  `crates/venue/tests/import_v1.rs` grows by three calibration notes).
- `scripts/check all` outside the sandbox: coverage, markdownlint, the advisory and Trivy scans,
  the canaries and the hooks test need network access or write access the sandbox refuses.

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-07: criteria reviewed by the owner: two precision bounds, nearest solution, centred
  zero, venue types.
- 2026-12-07: spec written; owner: profile calibration for the pan and tilt behaviour of each make,
  orientation as yaw `z`, pitch `y`, roll `x`, aiming written from scratch.
- 2026-12-07: plan written: `crates/aim` with own vectors, no new package; calibration as an
  optional block in the venue profile; zone test by subdivision, undecided counts as a hit.
- 2026-12-07: `/speckit-analyze` found 8 points, all fixed. Owner: the default reference is 127
  (32767 with a fine channel); `Head::new` refuses a fixture or profile with errors. Calibration
  errors get `safety` tests; a no-panic property test is added (T004).
- 2026-12-07: implemented with `/speckit-implement`, T001 to T027. The calibration is written only
  when it differs from the default, so the saved folders of DMX-12 stay byte for byte the same.
  The zone test adds a certain-hit test (a zone point at a cell centre inside the cone) and
  compares cosines, which keeps SC-005 under 1 ms.
- 2026-12-07: CI `security-native` failed: `cargo deny` refuses the path dependency on `venue`
  without a version as a wildcard. The dependency names version 0.0.0; `deny.toml` stays as it
  is.

## Issue

Closes: DMX-13

## What and why

## Acceptance criteria

- [x] Aim and beam are each other's inverse within 0.1 degree — verified by: property test over random positions and mountings
- [x] The DMX value of an aim is within half a step of the angle, with and without a fine channel; without one, the error is reported — verified by: property test
- [x] Of the reachable pan and tilt pairs, the one nearest the current pan and tilt is returned — verified by: unit tests with pan ±360 degree and the flip
- [x] A profile calibration (reference values, beam direction relative to the housing, normal or mirrored axes) sets how a head points; a placed fixture takes it, and its own offsets and invert flags apply on top — verified by: unit tests with the Beamz and a head that points left
- [x] Floor, ceiling and wall mounting give the hand-computed angles — verified by: unit tests
- [x] A point out of reach gives an error with the reason, never a clamped aim — verified by: unit test
- [x] The beam volume with its margin, not the center line, is tested against a zone, and an uncertain result counts as a hit — verified by: property tests tagged `safety`
- [x] Invalid numbers are refused — verified by: unit test

## How it was verified

- [ ] `scripts/check all` passes locally: in the sandbox on Fedora (2026-12-07) these pass:
  constitution, format, lint, secrets, test (202 tests), safety (67 tests, with every new
  `safety_` test), architecture (`ARCH_CMD`: no crate depends on `serial2`), complexity, fuzz,
  stack-layer, build, lockfiles, licences, docs links, writing rule, proof. Not run in the
  sandbox: coverage (`llvm-tools-preview` missing), markdownlint (npm cache read-only),
  security-native and Trivy (no network, `~/.cargo` read-only), quality canary (`tests/` read-only),
  hooks test (signing key hidden).
- Proof per criterion:
  - inverse within 0.1 degree: `crates/aim/tests/round_trip.rs`, 10,000 cases with fine
    channels and 10,000 coarse-only;
  - DMX within half a step: the same property tests, and `a_coarse_only_head_reports_the_dmx_error_up_to_half_a_step`;
  - nearest pair, flip, tie: `crates/aim/tests/aim.rs`;
  - calibration with the Beamz and a head that points left: `crates/aim/tests/calibration.rs`,
    venue side `crates/venue/tests/calibration.rs`;
  - floor, ceiling, wall and Moving Head 1: `crates/aim/tests/mounting.rs`;
  - out of reach: `a_point_outside_the_tilt_range_is_an_error_without_an_aim`,
    `a_point_outside_the_pan_range_names_the_pan_range`, `a_point_at_the_head_has_no_direction`;
  - beam volume against zones, `safety`: `crates/aim/src/zone_test.rs` and
    `safety_no_missed_hit_against_ray_sample` (10,000 cases); each was seen to fail with the
    90 degree rule or the cell size removed from the code;
  - invalid numbers: `crates/aim/tests/head.rs` (2,000 cases of arbitrary numbers, no panic) and
    the DMX unit tests.
- SC-005 on the venue laptop (Fedora, release build, sandbox): median of 11 passes 0.50 to 0.73 ms
  over three runs for 2,500 aims and 2,500 zone tests.
- FR-011: no crate outside `crates/aim` computes a beam or an aim; the only trigonometry in
  `crates/venue` builds a circular outline in a room test.
- [ ] Manual check: none without a head; the check on Moving Head 1 stays a known gap
- Not verified / known gaps: the Beamz calibration against the real head; the timing on Windows;
  the stages listed above as not run in the sandbox. The tests were written in the same session
  as the code, so they were not all seen to fail before it; the two zone mutations above were.

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: `project.config` `ARCH_CMD`, set by the owner
- Test change: `crates/venue/tests/import_v1.rs` expects three more guessed notes (the default
  calibration of the three moving-head profiles); the PR needs the label `test-change`
- Database or API contract change? yes: the profile of the venue format gains optional calibration fields; format version stays 1
- Rollback: revert
