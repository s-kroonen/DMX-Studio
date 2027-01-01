# DMX-47: A normal blackout after a venue change keeps a lamp lit at its old address

## Goal

A normal blackout is dark for every lamp, also right after a venue change.

## Scope

- In: `SafetyCheck::blackout` and `SafetyCheck::update_venue` in `crates/safety`.
- Out: the output process, which does not reach this state (Research).

## Research

- Found with the quality review of DMX-15, in the code of DMX-14. `SafetyCheck::update_venue`
  without an active blackout keeps the last frame. A `SafetyCheck::blackout` at the normal stage
  before the next check holds that frame and darkens only the channels of the new venue. A lamp at
  an address that the new venue does not use keeps its dimmer value for the whole blackout.
- `apps/output` applies a venue only together with a request and checks at once (DMX-15), so a
  blackout always follows a frame of its own venue there. The test
  `safety_blackout_right_after_a_venue_goes_out_at_once` covers it.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|

## Spec

The criteria below.

## Open questions

- None.

## Next

- Owner: agree to the change of `crates/safety` (constitution VII). Then a failing test and the fix.

## Log

- 2027-01-01: found and recorded.

## Issue

Closes: DMX-47

## What and why

## Acceptance criteria

- [ ] After a venue change and a normal blackout without a check between them, every slot without a fixture in the new venue is 0 — verified by: test tagged `safety`

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check:
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
