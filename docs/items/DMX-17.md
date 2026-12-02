# DMX-17: 3D room view with aiming and zones

## Goal

The operator sees the room, fixtures, beams and no-go zones in 3D and aims heads by clicking a point.

## Scope

- In: 3D view in `crates/ui`: room, fixtures, beams, zones, picking, touch gestures.
- Out: calibration, room objects.

## Research

- [UI](../research/stack-ui.md): spike DMX-9, rendering and picking.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | A zone has a rule: dark, keep out, or both | the right reaction depends on the zone | owner |

## Spec

`specs/<nnn>-room-view/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- Zones: drawn in 3D, or as numbers in a form first?

## Next

- Waits for DMX-16.

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.

## Issue

Closes: DMX-17

## What and why

## Acceptance criteria

- [ ] The room, fixtures, beams and zones match the venue — verified by: by hand with the imported venue
- [ ] A click on a point aims the selected heads there — verified by: test of the picking maths and by hand
- [ ] A click whose beam enters a zone, or crosses one, follows the rule of that zone and shows the reason — verified by: UI test
- [ ] The zone rule is visible in the view and set per zone — verified by: UI test
- [ ] At least 30 fps with 50 fixtures (QA-8) — verified by: measurement on Fedora and Windows

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: owner aims heads in the imported venue
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
