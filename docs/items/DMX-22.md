# DMX-22: Show files in the venue folder

## Goal

Shows (cues, animations, patterns, sound settings) are stored as their own files in the venue
folder and listed in its master file, so the venue files stay the size of the rig and a show can be
copied between venues.

## Scope

- In: show file format, listing in the venue master file, save and load with the same checks and
  safe save as the venue, import of v1 animations and patterns where the engine supports them.
- Out: the engine features themselves (DMX-15 and later).

## Research

- [Venue storage layout](../research/venue-storage-layout.md): shows hold most of the text in v1.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-04 | One file per show in `shows/` of the venue folder | a show is the large, often changing part | owner |

## Spec

Not written yet: `specs/<nnn>-DMX-22-show-files/` with `/speckit-specify`.

## Open questions

- Does a show name fixtures by id or by group, so that it moves to another venue?

## Next

- With the engine (DMX-15): owner reviews the criteria; then `/speckit-specify`.

## Log

- 2026-12-04: drafted and numbered on the owner's request, split off from DMX-12.

## Issue

Closes: DMX-22

## What and why

## Acceptance criteria

- [ ] A show saves and loads equal, as its own file listed in the master file — verified by: round-trip test
- [ ] A show that names a missing fixture or group loads with that part marked, without output — verified by: unit test tagged `safety`

## How it was verified

- [ ] `scripts/check all` passes locally
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? yes: show file format
- Rollback: revert
