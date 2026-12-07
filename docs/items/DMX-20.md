# DMX-20: Fixture library: shared profiles, update a venue from the library

## Goal

The studio keeps one library of fixture profiles in its data folder, shared by every venue. A
profile can be tested on its own, and a venue takes a newer library profile only when the operator
chooses it, after seeing what changes.

## Scope

- In: library folder (`<data>/library/fixtures/`), one file per profile, add and remove profiles,
  "update from library" for a venue with the differences per profile, the data folder on Windows,
  Linux and in the portable build.
- Out: fixture editor UI (DMX-16 or later), packages and moving to another PC (DMX-21).

## Research

- [Venue storage layout](../research/venue-storage-layout.md): the venue folder and profile copies.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-04 | A venue keeps its own copy of each profile, with the library profile and revision it came from | a venue moves to another PC complete; a library change never alters a venue unasked | owner |

## Spec

Not written yet: `specs/<nnn>-DMX-20-fixture-library/` with `/speckit-specify`.

## Open questions

- Profile revision: a number per profile or a checksum of its content?

## Next

- After DMX-12: owner reviews the criteria; then `feat/DMX-20-fixture-library` and `/speckit-specify`.

## Log

- 2026-12-04: drafted and numbered on the owner's request, split off from DMX-12.

## Issue

Closes: DMX-20

## What and why

## Acceptance criteria

- [ ] The library lives in the per-user data folder on Windows and Linux, and next to the program in the portable build — verified by: unit test on the path rules; manual check on both systems
- [ ] A profile file in the library loads with the same checks and levels as in a venue — verified by: unit test
- [ ] "Update from library" lists the differences per profile and changes the venue only after the operator confirms — verified by: unit test
- [ ] A library change never changes a venue on its own — verified by: unit test

## How it was verified

- [ ] `scripts/check all` passes locally
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? yes: library file format
- Rollback: revert
