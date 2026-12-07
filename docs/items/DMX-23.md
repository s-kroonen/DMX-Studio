# DMX-23: serde_json advisories block CI

The record of one item of `TODO.md`. The status lives in `TODO.md`. Everything from "Issue" down is
the PR body. Criteria and checks are written before the work starts; a later change to them goes
into the log with its reason. Every commit updates "Next", even when the next step is only a check.

## Goal

The advisory gate (`scripts/check security-native`, `cargo deny check advisories`) passes again
on `dev` and on every branch, with `serde_json` at a version that has no known advisory.

## Scope

- In: the `serde_json` version in `crates/venue/Cargo.toml` and `Cargo.lock`; a test that a deeply
  nested venue file does not crash a load.
- Out: other dependency updates; the `raw_value` feature of `serde_json`, which the venue crate
  does not use.

## Research

- [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649): a `RawValue`
  deserialized from a `Map` skips JSON validation. The venue crate has no `RawValue`.
- [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650): a nested `RawValue`
  marker skips the nesting limit of 128 and can overflow the stack. The venue crate parses
  `venue.json` into a `serde_json::Value` (`crates/venue/src/folder/master.rs:64`), so a venue file
  from outside reaches the parser.
- Both: fixed in `serde_json` 1.0.157 (released 2026-12-07, MIT OR Apache-2.0, checked with
  `scripts/verify-package crates serde_json`).

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-07 | Agentic bug fix on its own branch, numbered DMX-23 | The advisory blocks CI on every branch; a version bump within the same major version | owner |

## Spec

- The advisory gate passes with no exception for these advisories.
- A load of a venue folder whose `venue.json` holds the input of RUSTSEC-2026-0650 returns without
  a crash.

## Open questions

- None.

## Next

- Owner: review and merge the PR to `dev`, and set "Next free number" in `TODO.md` to DMX-24 on
  `dev` (CI `todo-ids` keeps agent branches from changing it). Then bring `dev` into the open
  branches (DMX-11, DMX-13) so their `security-native` job passes.

## Log

- 2026-12-07: CI on PR #8 (DMX-11) fails `security-native`: `cargo deny` reports RUSTSEC-2026-0649
  and RUSTSEC-2026-0650 on `serde_json` 1.0.154, published after DMX-12 merged. `dev` fails the
  same way. Assessment: the venue crate does not enable `raw_value`, so the input of
  RUSTSEC-2026-0650 is refused on 1.0.154 too (test `deep_input` passes before and after the
  bump); the failure is the advisory gate itself. Fix: `serde_json` 1.0.157.
- 2026-12-07: CI `todo-ids` failed on the first push: the branch raised "Next free number" to
  DMX-24, which counts as a new number from an agent. The line stays at DMX-23 for a person.

## Issue

Closes: DMX-23

## What and why

`cargo deny check advisories` fails on every branch since two advisories against `serde_json`
1.0.154 came out on 2026-12-07. The change moves `serde_json` to 1.0.157, which fixes both, and
adds a test that the input of RUSTSEC-2026-0650 inside `venue.json` does not crash a load.

## Acceptance criteria

- [x] `cargo deny check advisories` passes — verified by: `scripts/check security-native` (CI job
  "stack layer (security-native)")
- [x] A `venue.json` with the input of RUSTSEC-2026-0650 is refused without a crash — verified by:
  `crates/venue/tests/deep_input.rs` (`safety_a_deeply_nested_venue_json_is_refused_without_a_crash`)

## How it was verified

- [x] `cargo deny check advisories` on 1.0.157: "advisories ok"; on 1.0.154 it fails in CI
  (PR #8, run 47840431081).
- [x] `scripts/check all` passes locally (Windows, 2026-12-07): 146 tests, 54 `safety` tests;
  `sast` and `canary` skipped (open rule sets not vendored locally).
- Not verified / known gaps: the new test passes on 1.0.154 as well, because the venue crate does
  not enable `raw_value`; it guards a later change that enables the feature. The failing check
  before the fix is the advisory gate, not a test.

## PRs labelled `agent`

Bug fix by an agent on `fix/DMX-23-serde-json-advisories` (agentic work type). Not reviewed by a
person yet.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no; `serde_json` 1.0.157 is a patch release
- Rollback: revert
