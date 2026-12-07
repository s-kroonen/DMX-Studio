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

- `/speckit-implement` from T001 (`specs/002-DMX-13-aim-maths/tasks.md`, 27 tasks).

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

## Issue

Closes: DMX-13

## What and why

## Acceptance criteria

- [ ] Aim and beam are each other's inverse within 0.1 degree — verified by: property test over random positions and mountings
- [ ] The DMX value of an aim is within half a step of the angle, with and without a fine channel; without one, the error is reported — verified by: property test
- [ ] Of the reachable pan and tilt pairs, the one nearest the current pan and tilt is returned — verified by: unit tests with pan ±360 degree and the flip
- [ ] A profile calibration (reference values, beam direction relative to the housing, normal or mirrored axes) sets how a head points; a placed fixture takes it, and its own offsets and invert flags apply on top — verified by: unit tests with the Beamz and a head that points left
- [ ] Floor, ceiling and wall mounting give the hand-computed angles — verified by: unit tests
- [ ] A point out of reach gives an error with the reason, never a clamped aim — verified by: unit test
- [ ] The beam volume with its margin, not the center line, is tested against a zone, and an uncertain result counts as a hit — verified by: property tests tagged `safety`
- [ ] Invalid numbers are refused — verified by: unit test

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: none without a head; the check on Moving Head 1 stays a known gap
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: `project.config` `ARCH_CMD`, set by the owner
- Database or API contract change? yes: the profile of the venue format gains optional calibration fields; format version stays 1
- Rollback: revert
