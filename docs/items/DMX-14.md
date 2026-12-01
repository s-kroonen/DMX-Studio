# DMX-14: Safety check and simulated output

## Goal

No value reaches an output without passing one safety check, and that holds from the first line of
output code. A simulated output makes the app usable without an interface.

## Scope

- In: `crates/safety` (limits, no-go zones), the output trait and simulator in `crates/output`, blackout.
- Out: the route around a keep-out zone (`draft-zone-routes.md`; until it exists the head stops before the zone), DMX4ALL driver, latency timer (DMX-10), supervisor and port ownership (DMX-11).

## Research

- [Output, engine and safety](../research/stack-output-engine-safety.md): C-2, C-3.
- QA-2, ASR-3 and ASR-4 in [quality attributes](../product/quality-attributes.md).

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | A zone has a rule: dark, keep out, or both | the right reaction depends on the zone | owner |
| 2026-12-01 | The profile defines the beam; the default is a cone plus a margin | lights have different beam types | owner |
| 2026-12-01 | Dark: the head moves through the zone with the light off | zone rule | owner |
| 2026-12-01 | Keep out: the head moves around the zone along the closest edge, or similar | zone rule | owner |
| 2026-12-01 | The path between two positions is checked, by the rule of each zone it crosses | a sweep can cross a zone | owner |

## Spec

`specs/<nnn>-safety-and-simulator/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- "Both", proposed: keep out, and dark whenever the beam is inside or the position is uncertain. To confirm.
- A target inside a keep-out zone, proposed: stop at the closest allowed edge and show the reason.
- No way out (a zone appears around the beam, no route, a fixed light in a keep-out zone), proposed: dark.
- A fixture that cannot go dark, proposed: every zone counts as keep out for it.
- The real position is unknown: DMX has no feedback. Proposed: estimate from the slowest and fastest speed
  in the profile, and treat all positions between them as possible. Unknown speed and start-up: dark.
- A built-in program moves the head on its own. Proposed: its ranges are blocked while a zone exists.

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.

## Issue

Closes: DMX-14

## What and why

## Acceptance criteria

- [ ] Only the safety check can create the frame type that an output accepts (ASR-3) — verified by: compile-fail test, `ARCH_CMD`
- [ ] Limits hold for every channel value — verified by: property test tagged `safety`
- [ ] Dark zone: every frame in which the beam can be inside has the light off; it returns only when the beam is surely out — verified by: property test tagged `safety`
- [ ] Keep-out zone: no frame sends a position that brings the beam inside, on or off — verified by: property test tagged `safety`
- [ ] Both rules on one zone, and overlapping zones with different rules, give the strictest result — verified by: property test tagged `safety`
- [ ] The path between two positions is checked, with pan and tilt at different speeds — verified by: property test tagged `safety` on simulated heads with lag
- [ ] The light is dark before the beam can reach a dark zone, for a fixture with a slow dimmer as well — verified by: test tagged `safety` on a simulated head
- [ ] The safety check does not trust the route planner: a wrong route is stopped or dark — verified by: test tagged `safety` with a planted wrong route
- [ ] A built-in program cannot move a head into a zone — verified by: test tagged `safety` with the fixtures in use
- [ ] The operator sees which zone acts on which light and why — verified by: unit test on the reported reason
- [ ] An unknown position, an invalid number or a missing profile counts as unsafe — verified by: tests tagged `safety`
- [ ] A failed output or a stopped source leads to blackout within 1 s on the simulator (ASR-4) — verified by: test tagged `safety`
- [ ] The simulator shows sent frames and can be slow, fail and disconnect — verified by: unit tests
- [ ] The owner reviews the safety code line by line — verified by: owner review on the PR

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: none on real lights; the simulator proves logic only
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
