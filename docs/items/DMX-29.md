# DMX-29: Limits for venue files from outside

## Goal

A venue folder or a v1 file from another person or PC cannot exhaust memory or time. A file over a
limit is refused with the limit and the count in the reason, and the problem list stays short
enough to read.

## Scope

- In: `crates/venue`: a total byte limit per venue folder, count limits per item kind for the
  folder load and the v1 import, the same limits on save, a cap on problems per item and on import
  notes, lookups that do not search every profile per fixture.
- Out: the safety check, the output process and the link (no change), the UI that shows the
  refusal (DMX-16), export packages (DMX-21), which version of a file wins when two differ.

## Research

- [Venue storage layout](../research/venue-storage-layout.md): a large venue (200 fixtures, 50
  profiles, 20 groups, 50 zones) is about 180 KB.
- [Measurements of 2027-01-01](../../specs/005-DMX-29-venue-limits/research.md): a venue at every
  proposed count is 1.9 MB and loads in 13 ms; 256 zones of 1024 outline points each take 6 s.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|

## Spec

[`specs/005-DMX-29-venue-limits/`](../../specs/005-DMX-29-venue-limits/spec.md), written with
`/speckit-specify` before the code. The criteria below are its input.

## Open questions

The owner answers these before the build (proposals in the plan, "Owner choices"):

- The limit values (`data-model.md`, Limits).
- A count over a limit refuses the whole venue, also for a list inside one profile, group or
  fixture.
- One file above 16 MiB stays an error on that file, as DMX-12 has it, and does not count toward
  the folder total.

## Next

- The owner approves the plan and the limit values. Then T001 of `tasks.md`.

## Log

- 2027-01-01: record, spec, plan and tasks written; candidate limits measured. Waits for the owner.

## Issue

Closes: DMX-29

## What and why

A venue folder may hold 4096 files of 16 MiB each, and nothing limits how many fixtures, groups,
profiles or zones a folder or a v1 file holds. This change adds the limits, so a file from outside
loads in bounded time and memory or is refused with a clear reason.

## Acceptance criteria

- [ ] A total byte limit per venue folder, checked before the content is held in memory — verified by:
- [ ] A count limit per item kind (fixtures, groups, profiles, zones and the lists inside them), for the folder format and the v1 import — verified by:
- [ ] The number of problems per item is capped, and the report says that more were left out — verified by:
- [ ] Tests on large generated files prove each limit, and a normal venue still loads unchanged — verified by:

## How it was verified

- [ ] `scripts/check all` passes locally
- Not verified / known gaps: nothing is built yet

## PRs labelled `agent`

Filled in with the quality review.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? yes: limits on the venue folder format; one more `Refused` variant
- Rollback: revert
