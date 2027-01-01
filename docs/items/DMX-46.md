# DMX-46: A release while the source is still stopped lights its last request

The record of one item of `TODO.md`. The status lives in `TODO.md`. Everything from "Issue" down is
the PR body. Criteria and checks are written before the work starts; a later change to them goes
into the log with its reason. Every commit updates "Next", even when the next step is only a check.

## Goal

A release of a blackout never lights the last request of a source that is gone. The output stays
dark until a source sends a request.

## Scope

- In: `OutputLoop::tick` in `crates/output/src/output_loop.rs`, and its `safety` test.
- Out: `crates/safety`; the link and the output process (DMX-15).

## Research

- Cause: `OutputLoop` keeps the last request, and the flag `stopped` switches the 250 ms rule off
  until the next request. `SafetyCheck::release` clears the latch, so the next tick checks and
  sends the old request, and no rule makes the output dark again.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-31 | A release while the source is still stopped gives a normal blackout with `Trigger::SourceStopped` at the next update, which the next request lifts | the release ends a hard blackout as the operator asks, and the old request stays dark | owner |

## Spec

- After a release with a stopped source, every frame is a normal blackout until the next request.
- The next request lifts that blackout.
- It holds for a stop told by the caller and one found by the 250 ms rule, at both stages.

## Open questions

- None.

## Next

- Owner: the review of `OutputLoop::tick` with the pull request of DMX-15, which holds the fix.

## Log

- 2026-12-31: found by a probe in DMX-15 (T026); the code is from DMX-14. Owner approved the rule.
- 2026-12-31: `safety_release_while_source_stopped_stays_dark_until_next_request` fails before the
  fix (no blackout one update after the release) and passes with it; the existing tests of
  `crates/output` pass unchanged.

## Issue

Closes: DMX-46

## What and why

A blackout released while no source sends requests lit the last request of the stopped source for as
long as none came. `OutputLoop::tick` latches a normal blackout again in that state.

## Acceptance criteria

- [x] After a release with a stopped source every frame stays dark until a new request — verified by: `safety_release_while_source_stopped_stays_dark_until_next_request`

## How it was verified

- [x] `cargo test -p output` passes
- [ ] Manual check: none; the simulator only
- Not verified / known gaps: real lights (DMX-37)

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
