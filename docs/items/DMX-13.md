# DMX-13: Aim maths: from a point in the room to pan and tilt

## Goal

A head with a position and mounting gets the pan and tilt that point its beam at a room point, and
the beam of any pan and tilt is known. The safety check and the 3D view use the same functions.

## Scope

- In: `crates/aim`: forward and inverse functions, reach, fine channels, beam volume against a zone.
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
| 2026-12-07 | `crates/aim` uses the venue types of `crates/venue` (DMX-12) | one definition of position, orientation, axes, beam and zones; the code waits for the DMX-12 merge | owner |

## Spec

`specs/<nnn>-aim-maths/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- The rotation order of `yaw_deg`, `pitch_deg` and `roll_deg` in a fixture orientation, and the
  direction of positive pan and tilt: the v1 file has them, its code is not read yet. Decided in
  `/speckit-clarify`.

## Next

- `/speckit-specify` on `feat/DMX-13-aim-maths`, then `/speckit-clarify` for the rotation order.
- The code waits for the DMX-12 merge (venue types).

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-07: criteria reviewed by the owner: two precision bounds, nearest solution, centred
  zero, venue types.

## Issue

Closes: DMX-13

## What and why

## Acceptance criteria

- [ ] Aim and beam are each other's inverse within 0.1 degree — verified by: property test over random positions and mountings
- [ ] The DMX value of an aim is within half a step of the angle, with and without a fine channel; without one, the error is reported — verified by: property test
- [ ] Of the reachable pan and tilt pairs, the one nearest the current pan and tilt is returned — verified by: unit tests with pan ±360 degree and the flip
- [ ] The middle DMX value is pan 0 and tilt 0; offsets and invert flags apply — verified by: unit tests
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

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
