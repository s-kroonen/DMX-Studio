# DMX-24: a save after a hand-edited zone rule loses the edit and fails the fuzz gate

The record of one item of `TODO.md`. The status lives in `TODO.md`. Everything from "Issue" down is
the PR body. Criteria and checks are written before the work starts; a later change to them goes
into the log with its reason. Every commit updates "Next", even when the next step is only a check.

## Goal

A save after a load of a hand-edited venue file keeps the edited copy as a backup, and the fuzz
gate (`scripts/check fuzz`) passes on every run.

## Scope

- In: the backup rule of `crates/venue/src/folder/load.rs` and `save.rs`; the round-trip check of
  `crates/venue/tests/fuzz_load.rs`; the rule in the DMX-12 data model.
- Out: the wording of the DMX-12 spec (CI `proof` accepts a spec change only for the item of the
  branch); the problem caps, size limits and other parts of the follow-up item of DMX-12; how the
  studio shows or removes backups (its own item).

## Research

- Failing run: `FUZZ_SEED=1796657856` (`cargo test -p venue --locked --test fuzz_load -- --ignored`),
  on `dev` at 68bb92a. The damage turns the zone rule `dark` into `dar`. The first load reads
  `Unknown("dar")` with a warning and treats the zone as `both` (FR-005); the save writes `both`;
  the second load reads `Known(Both)`, so the parts differ and FR-012 fails. About one 30 second
  run in six hit it.
- The backup rule of DMX-12 (owner decisions of 2026-12-06) keeps an earlier copy only when a file
  does not read. A file with an unknown or missing rule reads, so the save replaced it without a
  backup and the hand edit was lost.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-07 | A missing or unknown zone rule stays `both` and a save writes `both` | `both` is the strictest rule: no beam and no head in the zone, whatever was meant | owner |
| 2026-12-07 | A save keeps the earlier copy as a backup when one of its files does not read or changed outside the studio (checksum differs from `venue.json`) | a manual edit or an error in a file is never lost by a save | owner |
| 2026-12-07 | Agentic bug fix on its own branch, numbered DMX-24 | the fuzz gate fails at random on every branch | owner |

## Spec

- A save after a load of a folder with a hand-edited file keeps the earlier copy as
  `<name>.backup-<seconds>`, holding the edited file unchanged.
- A zone with a missing or unknown rule is written as `both`; the next load reads `both`.
- The fuzz round trip compares the second load with the first, with the zone rules at their
  fallback.

## Open questions

- None.

## Next

- Owner: add DMX-24 to `TODO.md` on `dev` and set "Next free number" to DMX-25 (CI `todo-ids`
  keeps a `fix/` branch from numbering an item); then review the PR. The PR needs the label
  `test-change` (`fuzz_load.rs` accepts the fallback `both` after a save). The PR title needs the
  colon: `fix(DMX-24): keep a backup when a save replaces a hand-edited file`.
- Owner, after the merge: the DMX-12 spec states the rule in a `docs` change. Edge case: an earlier
  copy that holds a file changed outside the studio stays as a backup (owner decision of
  2026-12-07). FR-012: a zone with a missing or unknown rule comes back with its fallback `both`
  written (FR-005), and the earlier copy stays as a backup.

## Log

- 2026-12-07: found while checking the merge of DMX-11 to DMX-13 on `dev`: `scripts/check fuzz`
  failed once in six runs. Assessment above; the owner chose the fallback `both` with a backup.
- 2026-12-07: fixed: `needs_backup` in `load.rs` also counts a file whose checksum differs from
  `venue.json`. On the owner's request, the Next sections of DMX-11, DMX-12, DMX-13 and DMX-23 are
  cleaned up. Open work moves to new `TODO.md` items; finished steps are dropped.
- 2026-12-08: CI `proof` refuses a change to the DMX-12 spec from a DMX-24 branch; the spec change
  moves to the owner's Next step, and the data model keeps the rule. CI `pr-rules` refuses the PR
  title without the colon.

## Issue

Closes: DMX-24

## What and why

A load of a venue folder with a hand-edited zone rule (`"dar"`, or no rule) treats the zone as
`both`, the strictest rule. The next save wrote `both` and replaced the edited copy, so the edit
was gone, and the fuzz gate failed at random because the second load differed from the first. A
save keeps the earlier copy as a backup when one of its files changed outside the studio, so the
edit stays on disk; the saved venue keeps the safe fallback `both`.

## Acceptance criteria

- [x] A save after a hand-edited zone rule (unknown, or missing) keeps the edited copy as a backup
  and writes `both` — verified by: `crates/venue/tests/save_interrupted.rs`
  (`safety_save_after_a_hand_edited_zone_rule_keeps_a_backup`), which fails without the fix
- [x] The fuzz gate passes, including the failing seed — verified by: `FUZZ_SEED=1796657856` and
  five 60 second runs with new seeds (54,240 cases)
- [x] A clean save keeps no backup — verified by: `a_clean_save_keeps_no_backup` (unchanged)

## How it was verified

- [x] `cargo test -p venue --locked` passes; the regression test fails on `dev` at the backup count
  and passes with the fix.
- [x] `FUZZ_SEED=1796657856` passes; five 60 second runs (seeds 1796658814 to 1796659056) pass.
- [ ] `scripts/check all`: see the PR; the local run is in the sandbox (network-bound stages
  not run).
- Not verified / known gaps: a save after any hand edit keeps a backup, so backups pile up faster;
  listing and removing them is the open backup item in `TODO.md`.

## PRs labelled `agent`

Bug fix by an agent on `fix/DMX-24-zone-rule-backup` (agentic work type). Not reviewed by a
person yet.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no; the files keep their format
- Test change: `crates/venue/tests/fuzz_load.rs` compares the second load with the zone rules at
  their fallback, and checks the backup; the PR needs the label `test-change`
- Rollback: revert
