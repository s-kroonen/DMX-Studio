# DMX-14: Safety check and simulated output

## Goal

No value reaches an output without passing one safety check, and that holds from the first line of
output code. A simulated output makes the app usable without an interface.

## Scope

- In: `crates/safety` (limits, no-go zones), the output trait and simulator in `crates/output`, blackout.
  `ARCH_CMD` narrowed to the layout of ADR 0003: only `crates/output` depends on `serial2`, only
  `apps/output` and `apps/supervisor` link `crates/output`, and `apps/studio` does not.
- Out: the route around a keep-out zone (DMX-18; until it exists the head stops before the zone), DMX4ALL driver, latency timer (DMX-10), supervisor and port ownership (DMX-11).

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
| 2026-12-01 | Movement in small steps is an option, off by default | steps can slow or roughen movement on a slow interface | owner |
| 2026-12-01 | Default beam: 25 degree full cone, 5 degree margin on each side | start value, set per fixture | owner |
| 2026-12-01 | Built-in programs run freely without zones; with zones they need zone protection switched off for the venue | a program on the light is outside the control of the app | owner |
| 2026-12-01 | No dimmer or shutter, or none configured: keep out, forced in the fixture setting | the light cannot go dark | owner |
| 2026-12-01 | No way out: dark, then move to the edge or reset where possible | no safe lit position | owner |
| 2026-12-08 | "Both": keep out, and dark whenever the beam can be inside | the strictest of the two rules | owner |
| 2026-12-08 | A target inside a keep-out zone: the head stops at the closest allowed edge and the operator sees the zone and the reason | the operator gets the nearest safe result | owner |
| 2026-12-08 | A move without steps whose possible path touches a dark zone is dark for the whole move, from the start until the head has surely arrived | pan and tilt run at different, unknown speeds | owner |
| 2026-12-08 | Unknown position (start-up, reset): dark until the head has surely reached the commanded position, from the profile speed | a lit beam at an unknown position can reach a zone | owner |
| 2026-12-08 | A profile without a head speed uses a fixed default wait, set per fixture | heads differ; measured values replace the default | owner |
| 2026-12-08 | Two blackout stages: normal sets dimmer, shutter and program channels to their off value; hard sets every channel to 0 and sends the device blackout command | a built-in program may ignore the dimmer | owner |
| 2026-12-08 | Hard blackout from the output process sends the dark value on dimmer and shutter channels whose dark value is not 0; the supervisor sends 0 everywhere | the output process knows the profiles, the supervisor does not | owner |
| 2026-12-08 | A normal blackout from a stopped source lifts when requests return; hard blackout and other faults wait for the operator | a short stop does not need a person; a hard stop does | owner |
| 2026-12-08 | A target behind a keep-out zone stops at the edge on the direct path until DMX-18 | the closest edge overall needs a route | owner |
| 2026-12-08 | The stage used on a fault is a venue setting; hard is the default | the safest default, relaxed on purpose | owner |
| 2026-12-08 | The supervisor always sends hard blackout | it holds no venue profiles to find dimmer or program channels | owner |
| 2026-12-08 | Channel limits: minimum and maximum per channel in the profile; a fixture narrows them, never widens | shared defaults per fixture type, a tighter limit for one head | owner |
| 2026-12-08 | Check time for 50 heads and 50 zones: under 5 ms, target 2 to 3 ms | room for the engine within one 44 Hz update | owner |
| 2026-12-09 | Zone protection exists for the venue and per fixture, on by default; off for the venue ignores every zone for every fixture, off for a fixture ignores every zone for that fixture, keep out of a fixture without a dimmer or shutter included; channel limits and blackout stay; every deviation gives a warning | the choice belongs to the operator; the studio sets the safest default and warns | owner |
| 2026-12-09 | The possible region of a head shrinks over time at the travel-time speeds; a light that went dark comes back only when the head has settled | a head in an effect never settles, so its region grew over the whole effect and the check took too long | owner |
| 2026-12-09 | The keep-out search takes 8 steps: the stop point lies at most 1/256 of the move short of the edge | a head parked at an edge searches again in every update | owner |
| 2026-12-09 | The no-allocation test uses the dev-dependency `allocation-counter` | the workspace forbids `unsafe`, which a counting allocator needs | owner |
| 2026-12-09 | A fixture inside or within 5 cm of a keep-out zone stays dark, and the venue warns | no position keeps its beam out of the zone | owner |
| 2026-12-09 | The safety property tests take 256 cases in a coverage build and 10,000 in every other run | coverage only records which lines run; the test and safety stages keep the full count | owner |
| 2026-12-09 | The check time of SC-005 is decided after `check_timing` on the venue laptop | 7.6 ms on the development PC with the stress scene | owner |
| 2026-12-08 | The two DMX-12 profile bugs (unknown v1 `fixture_type`, contradictory profile values) stay separate items, after DMX-14 | small change (constitution VI) | owner |

## Spec

[`specs/003-DMX-14-safety-and-simulator/spec.md`](../../specs/003-DMX-14-safety-and-simulator/spec.md):
five stories, FR-001 to FR-026, SC-001 to SC-006, written from the criteria below.

## Open questions

- None open. The safety rules were answered on 2026-12-08 (Choices).

## Next

- Owner: number the yanked `serde` item in `TODO.md`; the fix goes on its own `fix/` branch from
  `dev` (agentic) and this branch picks it up after the merge. Until then `scripts/check all`
  fails only on security-native (`cargo deny`, How it was verified).
- `/quality-review` of the branch, then the handover; the owner opens the PR with the label
  `test-change` (256 property cases in the coverage build).
- T040: the quickstart on Fedora and `check_timing` on the venue laptop; then the owner decision
  on SC-005 (7.6 ms on the development PC against the 5 ms limit).

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-08: owner answered the safety questions; blackout split into two stages.
- 2026-12-08: spec written; channel limits and the check time decided by the owner.
- 2026-12-08: plan, research, data model, contract and quickstart written; owner answered the three
  plan questions, FR-021 and FR-023 changed to match.
- 2026-12-08: tasks written (T001 to T040).
- 2026-12-09: analysis: 12 findings fixed in spec, plan, research, data model, contract and tasks;
  owner chose zone protection per venue and per fixture.
- 2026-12-09: T001 to T038 built except T034; the zone property tests found three faults in the
  check, fixed before the tests passed (How it was verified).
- 2026-12-09: profiling of the check time; owner chose a region that shrinks over time (R-3) and
  a keep-out search of 8 steps (R-6); the remaining gap to 5 ms is recorded, the decision waits
  for the venue laptop.
- 2026-12-09: T034 built with `allocation-counter`; review findings answered by the owner: venue
  warnings for a fixture inside a keep-out zone and for a fixture on an undriven universe; 256
  property cases in the coverage build; `check` and `Tables::new` split under the complexity
  limit; yanked `serde` 1.0.229 on `dev` added to `TODO.md` as its own item.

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
- [ ] A built-in program starts when the venue has no zones, or zone protection is off for the venue or the fixture; otherwise it is refused with the reason — verified by: test tagged `safety` with the fixtures in use
- [ ] Zone protection is on by default for the venue and each fixture, only a person on the host switches it off, no zone rule acts where it is off, channel limits and blackout stay active, and each one switched off gives a warning — verified by: test tagged `safety`
- [ ] Switching protection on, or adding a zone, stops running programs and keeps those lights dark until their position is certain — verified by: test tagged `safety`
- [ ] QA-2 and ASR-3 say what holds with zone protection off — verified by: owner review of the quality attributes
- [ ] A fixture without a dimmer or shutter treats every zone as keep out; no setting turns that into dark, and only zone protection off for the venue or the fixture lifts it — verified by: test tagged `safety`
- [ ] No way out: the light goes dark first, and moves only after that — verified by: test tagged `safety`
- [ ] The operator sees which zone acts on which light and why — verified by: unit test on the reported reason
- [ ] An unknown position, an invalid number or a missing profile counts as unsafe, and a slot without a fixture stays 0 — verified by: tests tagged `safety`
- [ ] A failed output or a stopped source leads to blackout within 1 s on the simulator (ASR-4) — verified by: test tagged `safety`
- [ ] Normal blackout sets dimmer, shutter and program channels to their off value; hard blackout sets every channel to 0, the dark value on dimmer and shutter channels whose dark value is not 0, and sends the device blackout command — verified by: tests tagged `safety` on the simulator
- [ ] A fault uses the venue's blackout stage, hard by default — verified by: test tagged `safety`
- [ ] A target inside a keep-out zone stops at the closest allowed edge, with the reason — verified by: test tagged `safety`
- [ ] A head with an unknown position stays dark until it has surely arrived; without a profile speed the fixture's default wait applies — verified by: test tagged `safety`
- [ ] The simulator shows sent frames and can be slow, fail and disconnect — verified by: unit tests
- [ ] The owner reviews the safety code line by line — verified by: owner review on the PR

## How it was verified

- [ ] `scripts/check all` passes locally: every stage passes except security-native, which fails
  on the yanked `serde` 1.0.229 of `dev`'s `Cargo.lock` (its own item in `TODO.md`)
- Architecture: the `ARCH_CMD` of research R-13 in `project.config` passes; a probe crate that
  depends on `output` makes it fail
- Tests: 285 in the workspace, 127 of them tagged `safety`; the two zone properties and the limit
  property run 10,000 cases each in the test and safety stages
- Coverage: 96.0% of all lines, changed lines over the 80% minimum; the coverage build runs the
  property tests with 256 cases (owner, 2026-12-09)
- [ ] Manual check: none on real lights; the simulator proves logic only
- Check time, `check_timing` in release on the development PC (50 moving heads, 50 zones, a third
  of them keep-out, every head aimed at a new position in every update):

  | Phase | Mean per frame | Worst frame |
  |---|---|---|
  | Start-up (first 200 frames) | 5.5 ms | 116 ms (the first frame) |
  | Show | 7.6 ms | 14.9 ms |

  Before the two owner choices of 2026-12-09 the show took 10.8 ms (worst 28 ms). Profiling
  showed 98% of the time in the keep-out search: the region of a head that gets a new target in
  every update grew over the whole effect, and a head parked at a keep-out edge searched again in
  every update. SC-005 is not met on this PC; the venue laptop measures it in T040.
- Not verified / known gaps:
  - SC-005: the check time above stays over 5 ms in the stress scene.

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: `ARCH_CMD` in `project.config`, an owner change
- Database or API contract change? no
- Rollback: revert
