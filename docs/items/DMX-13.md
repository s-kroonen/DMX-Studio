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

## Spec

`specs/<nnn>-aim-maths/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- Which of several reachable solutions wins: the nearest to the current position?

## Next

- Waits for DMX-12. Then owner review of the criteria and `/speckit-specify`.

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.

## Issue

Closes: DMX-13

## What and why

## Acceptance criteria

- [ ] Aim and beam are each other's inverse within 0.1 degree (proposed) — verified by: property test over random positions and mountings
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
