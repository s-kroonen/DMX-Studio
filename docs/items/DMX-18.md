# DMX-18: Route around keep-out zones

## Goal

A head whose direct path crosses a keep-out zone moves around it, along the closest edge, to its target.

## Scope

- In: a route planner in pan and tilt, its use by the engine.
- Out: the safety check itself (DMX-14), which checks every step of a route.

## Research

- Open: planners in pan and tilt space. Research comes before the plan.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | Movement in small steps is an option, off by default | steps can slow or roughen movement on a slow interface | owner |
| 2026-12-01 | The route follows the closest edge to the target, or similar | keep-out rule | owner |

## Spec

`specs/<nnn>-zone-routes/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- Closest edge in the room or in pan and tilt? Proposed: pan and tilt, because that is what the head moves in.
- A route needs intermediate positions. What replaces it with steps off: dark all the way, or a few waypoints?
- A route takes longer than the direct move: does the head arrive late, or does the cue wait?

## Next

- Waits for DMX-15. Research on routes in pan and tilt comes first.

## Log

- 2026-12-01: drafted, split from DMX-14; numbered on the owner's request; the criteria wait for owner review.

## Issue

Closes: DMX-18

## What and why

## Acceptance criteria

- [ ] A route never enters a keep-out zone with the beam volume and margin — verified by: property test tagged `safety`
- [ ] A route reaches the target whenever the reference search finds a way — verified by: property test against a slow full search
- [ ] Without a route the head stops and shows the reason — verified by: unit test
- [ ] Two zones, a zone across the pan limit and a flip over the top work — verified by: unit tests
- [ ] A dark zone does not change the route — verified by: unit test
- [ ] Planning runs outside the output loop and adds no overrun with 50 heads — verified by: benchmark

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: none on real heads until the Mini-USB is at hand
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert; heads stop before the zone
