# DMX-15: Engine: live control of fixtures and groups

## Goal

Live values for fixtures and groups become output frames at 44 Hz, on their own thread.

## Scope

- In: `crates/engine`: selection, live values, priority layers, groups, edit and show mode, update
  loop; `apps/output`: the output process with the safety check and the simulator, the local link
  to the host; integration tests of both processes.
- Out: cues, programs, effects, sound; the DMX4ALL driver, the supervisor, fixture defaults (DMX-32).

## Research

- [Output, engine and safety](../research/stack-output-engine-safety.md): C-2, spike DMX-7.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | Movement in small steps is an option, off by default | steps can slow or roughen movement on a slow interface | owner |
| 2026-12-20 | Per channel the highest priority layer wins; within a layer the last change wins | cues and programs come later and need a priority over live control or under it | owner |
| 2026-12-20 | A channel no layer sets holds its profile default; fixture defaults stay DMX-32 | smallest change, venue format unchanged | owner |
| 2026-12-20 | The output process (`apps/output`) and its link to the host are part of this item | integration tests prove the engine and the safety check together | owner |

## Spec

`specs/004-DMX-15-live-engine/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- ASR-1 jitter limit and ASR-7 CPU budget have no number yet; this item measures both.
- The order of the layers of cues and programs: decided with those items.

## Next

- Owner: review the criteria below (branch `feat/DMX-15-live-engine` from `dev` at `956d3cb`).
- Owner: `scripts/repo-settings apply`, so that the ruleset on `main` and `dev` requires signed
  commits (`verify` reports `rule missing: required_signatures`).
- Owner: the `ARCH_CMD` change of DMX-34 before the first code of `apps/output`.
- `/speckit-plan` for `specs/004-DMX-15-live-engine/` (or `/speckit-clarify` first).

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-20: DMX-14 merged (PR 14). Checks on `dev` at `956d3cb`: `scripts/check all` passes
  (310 tests, 152 tagged `safety`; sast and canary skipped, DMX-38); `scripts/check
  standard-version` passes (v0.4.1); `scripts/repo-settings verify` fails on the missing
  `required_signatures` rule, while GitHub verifies the signatures of `956d3cb`, `15e13d2` and
  `bd6a521`. In `TODO.md` on the owner's request: DMX-14 `done`, DMX-15 `doing`, the open items
  numbered DMX-27 to DMX-44, and `docs/items/draft-standard-gaps.md` renamed to
  `docs/items/DMX-27.md`.
- 2026-12-20: spec drafted in `specs/004-DMX-15-live-engine/` (FR-001 to FR-019, SC-001 to
  SC-007); three questions wait for the owner.
- 2026-12-20: owner answered the three questions (Choices); the output process and the
  integration tests joined the item (FR-020 to FR-024, user story 6).

## Issue

Closes: DMX-15

## What and why

## Acceptance criteria

- [ ] Colour, dimmer, strobe, pan/tilt and custom channels work for a fixture, a selection and a group — verified by: unit tests
- [ ] Blackout wins over every source — verified by: test tagged `safety`
- [ ] With steps on, a pan/tilt change goes out below the head's slowest speed along the checked path; off is the default — verified by: test tagged `safety`
- [ ] With steps off, a move that can touch a zone follows the DMX-14 rule for moves without steps — verified by: test tagged `safety`
- [ ] Only changed channels go out, and a slow output lowers the rate (ASR-1) — verified by: tests with the simulator
- [ ] 44 Hz with 512 changing channels gives 0 overruns over 30 s on the simulator — verified by: benchmark on Fedora and Windows
- [ ] The loop allocates nothing per frame — verified by: test with a counting allocator
- [ ] Show mode refuses setup changes in the engine — verified by: unit test
- [ ] A higher priority layer wins per channel, the last change within a layer — verified by: unit tests
- [ ] The output process checks every request and blacks out within 1 s when the host crashes, hangs or closes the link — verified by: integration tests tagged `safety` with two processes
- [ ] A message on the link that is broken or out of range is refused — verified by: tests tagged `safety` and a fuzz test

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: measurement on Fedora and Windows
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
