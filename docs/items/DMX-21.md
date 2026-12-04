# DMX-21: Export and import: packages, choose what to take, move to another PC

## Goal

A venue, or only some profiles, goes into one package file that moves to another PC on Windows or
Linux. On import, the operator sees what the package holds, chooses what to take, and decides per
conflict. Nothing in a package blocks the import.

## Scope

- In: package format (`.dmxpkg`: a zip archive of JSON files with its own master file), export of a
  venue or of chosen profiles, import with a list to choose from, conflicts (keep, replace, keep
  both), the v1 venue file through the same choice list.
- Out: cloud or network sharing.

## Research

- [Venue storage layout](../research/venue-storage-layout.md): master file, checksums, file names
  that work on Windows and Linux.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-04 | Import never blocks: faulty items come in and get no output until fixed | the operator keeps the work; safety stays on the output side | owner |

## Spec

Not written yet: `specs/<nnn>-DMX-21-export-import/` with `/speckit-specify`.

## Open questions

- A zip library is a new dependency: which crate, checked with `scripts/verify-package`?
- Size limit per package and per file inside it (zip bombs).

## Next

- After DMX-20 and the desktop UI (DMX-16): owner reviews the criteria; then `/speckit-specify`.

## Log

- 2026-12-04: drafted and numbered on the owner's request, split off from DMX-12.

## Issue

Closes: DMX-21

## What and why

## Acceptance criteria

- [ ] A venue exported on Windows imports equal on Linux and the other way — verified by: round-trip test; manual check on both systems
- [ ] Export of chosen profiles only — verified by: unit test
- [ ] Import shows the contents and takes only what the operator chose — verified by: unit test
- [ ] A profile conflict offers keep, replace and keep both — verified by: unit test
- [ ] Paths inside a package never leave the target folder; size limits hold — verified by: unit tests tagged `safety`, fuzz target
- [ ] A package with faulty items imports; the faulty items have no output — verified by: unit test tagged `safety`

## How it was verified

- [ ] `scripts/check all` passes locally
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? yes: package format
- Rollback: revert
