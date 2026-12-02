# DMX-15: Engine: live control of fixtures and groups

## Goal

Live values for fixtures and groups become output frames at 44 Hz, on their own thread.

## Scope

- In: `crates/engine`: selection, live values, groups, edit and show mode, update loop on the simulator.
- Out: cues, effects, sound.

## Research

- [Output, engine and safety](../research/stack-output-engine-safety.md): C-2, spike DMX-7.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | Movement in small steps is an option, off by default | steps can slow or roughen movement on a slow interface | owner |

## Spec

`specs/<nnn>-live-engine/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- ASR-1 jitter limit and ASR-7 CPU budget have no number yet; this item measures both.
- When a group and a fixture set the same channel, does the last change win?

## Next

- Waits for DMX-14.

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.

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
