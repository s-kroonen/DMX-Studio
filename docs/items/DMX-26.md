# DMX-26: yanked serde blocks CI

The record of one item of `TODO.md`. The status lives in `TODO.md`. Everything from "Issue" down is
the PR body. Criteria and checks are written before the work starts; a later change to them goes
into the log with its reason. Every commit updates "Next", even when the next step is only a check.

## Goal

The advisory gate (`scripts/check security-native`, `cargo deny check advisories`) passes again
on `dev` and on every branch, with `serde`, `serde_core` and `serde_derive` at a version that is
not yanked.

## Scope

- In: `Cargo.lock` only: `serde`, `serde_core` and `serde_derive` from 1.0.229 to 1.0.230.
- Out: other dependency updates; the `TODO.md` row of DMX-26, which the owner numbered on the
  DMX-14 branch (an agent branch does not number items, `todo-ids`).

## Research

- `serde` 1.0.229 is yanked on crates.io; `cargo deny` reports "yanked version" for `serde`,
  `serde_core` and `serde_derive` 1.0.229.
- `serde` 1.0.230: released 2026-12-08, MIT OR Apache-2.0, 2 owners (checked with
  `scripts/verify-package crates serde 1.0.230` on 2026-12-10).

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-10 | Agentic bug fix on its own branch, numbered DMX-26 | the yanked version blocks CI on every branch; a patch release in the lock file only | owner |

## Spec

- The advisory gate passes with no exception for the yanked versions.
- `Cargo.lock` changes only the versions and checksums of `serde`, `serde_core` and
  `serde_derive`.

## Open questions

- None.

## Next

- Owner: review and merge the PR; then the DMX-14 branch takes `dev` and its `security-native`
  stage passes.

## Log

- 2026-12-09: found in DMX-14: `scripts/check all` fails only `security-native` on `dev`'s
  `Cargo.lock`, `serde` 1.0.229 yanked.
- 2026-12-10: owner numbered the item DMX-26 on the DMX-14 branch. `cargo update -p serde
  --precise 1.0.230` moves the three crates to 1.0.230 and changes nothing else in the lock file.

## Issue

Closes: DMX-26

## What and why

`cargo deny check advisories` fails on every branch since `serde` 1.0.229 was yanked. The change
moves `serde`, `serde_core` and `serde_derive` to 1.0.230 in `Cargo.lock`; no manifest changes.

## Acceptance criteria

- [x] `cargo deny check advisories` passes — verified by: `scripts/check security-native`
  ("advisories ok, bans ok, sources ok"); before the fix it fails in CI on PR #14 (run
  48625821719, "yanked version")
- [x] No other lock change — verified by: `git diff Cargo.lock` lists the three crates only

## How it was verified

- [x] `scripts/check security-native` passes locally (Windows, 2026-12-10).
- [x] `scripts/check all` locally (Windows, 2026-12-10, in a separate worktree): format, lint,
  tests (204), `safety` (68), coverage, architecture, complexity, fuzz, build, docs links and lint
  pass. gitleaks, trivy and Vale did not run in that worktree (tools not set up there, exit 125,
  not a finding); CI runs them.
- Not verified / known gaps: no test fails before the fix; the failing check is the advisory
  gate.

## PRs labelled `agent`

Bug fix by an agent on `fix/DMX-26-yanked-serde` (agentic work type). Not reviewed by a person
yet.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no; `serde` 1.0.230 is a patch release
- Rollback: revert
