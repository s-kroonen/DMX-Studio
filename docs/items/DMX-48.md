# DMX-48: Update `TODO.md` after the merge of DMX-15

The record of one item of `TODO.md`. The status lives in `TODO.md`. Everything from "Issue" down is
the PR body. Criteria and checks are written before the work starts; a later change to them goes
into the log with its reason. Every commit updates "Next", even when the next step is only a check.

## Goal

`TODO.md` and the item records show the state after the merge of pull request 17.

## Scope

- In: the rows of DMX-15, DMX-25, DMX-30, DMX-46 and DMX-48; "Next" of DMX-15 and DMX-46.
- Out: code, guardrail files, the status of other items.

## Research

- Pull request 17 is merged into `dev` as `2bb1475`.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2027-01-01 | DMX-15 and DMX-46 become `done` | pull request 17 is merged | owner |

## Spec

None.

## Open questions

- None.

## Next

- Owner: review and merge of the pull request into `dev`.

## Log

- 2027-01-01: number 48 taken, because pull request 12 used DMX-25. The open measurements of DMX-15
  (T051, T053) go to DMX-30, the item for open checks of merged items.

## Issue

Closes: DMX-48

## What and why

Pull request 17 is merged, so DMX-15 and DMX-46 are `done` in `TODO.md`. The measurements of DMX-15
that need other machines stay visible in DMX-30. DMX-25 is `done` with pull request 12, and the
recurring row for these updates carries the number DMX-48.

## Acceptance criteria

- [x] DMX-15 and DMX-46 are `done` with their pull request — verified by: reading `TODO.md`
- [x] The open checks of DMX-15 stand in an open item — verified by: the row of DMX-30
- [x] The next free number is unused on `dev` and on every branch — verified by: a search over the remote branches

## How it was verified

- [x] `scripts/check docs dev` and `scripts/check todo-ids` pass locally
- [ ] Manual check: none
- Not verified / known gaps: none

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
