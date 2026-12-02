# DMX-12: Venue model: fixtures, patch, groups and room

## Goal

One typed model holds everything that describes a venue, and it saves to and loads from a file
without loss. Every other part builds on it.

## Scope

- In: `crates/venue`: profiles, patch, groups, room, zones, file format with a version, import of the old venue file.
- Out: fixture editor, fixture library, UI.

## Research

- [Venue file of the previous version](../research/previous-version/venue-config-2026-11-26.json): the real fixtures and room.
- [Storage](../research/stack-api-storage-libraries.md): C-9.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | A zone has a rule: dark, keep out, or both | the right reaction depends on the zone | owner |
| 2026-12-01 | The profile defines the beam; the default is a cone plus a margin | lights have different beam types | owner |
| 2026-12-01 | Default beam: 25 degree full cone, 5 degree margin on each side | start value, set per fixture | owner |
| 2026-12-01 | The laser profile imports and is disregarded until lasers are built | import works without loss | owner |

## Spec

`specs/<nnn>-venue-model/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- File format: one file per venue or one folder?
- Which beam shapes come after the cone (for example a bar, or several beams per fixture)?

## Next

- Owner reviews the criteria; then `feat/DMX-12-venue-model` and `/speckit-specify`.

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.

## Issue

Closes: DMX-12

## What and why

## Acceptance criteria

- [ ] A profile describes channel map, fine channels, pan/tilt range and named ranges — verified by: unit tests with the fixtures in use
- [ ] A profile defines its beam: shape, angle (a range with zoom) and margin; without one it gets a 25 degree full cone and a 5 degree margin on each side — verified by: unit tests
- [ ] A profile defines how the light goes dark, and which channel ranges start built-in programs or movement — verified by: unit tests with the fixtures in use
- [ ] A zone has a shape and a rule (dark, keep out, both); a zone without a known rule loads as both — verified by: unit tests tagged `safety`
- [ ] A patch with overlapping addresses or past channel 512 is refused with the reason — verified by: unit test
- [ ] Addresses carry a universe number (ASR-7) — verified by: unit test
- [ ] Save and load gives an equal venue; a newer file version is refused — verified by: round-trip test
- [ ] A broken file gives an error, never a panic — verified by: fuzz target
- [ ] A failed save keeps the previous file — verified by: test
- [ ] A laser profile imports and saves without loss, and its fixtures have no output — verified by: unit test
- [ ] The old venue file imports; what does not import is listed — verified by: test on the file

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: import of the old venue file on Fedora and Windows
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? yes: first version of the venue file
- Rollback: revert
