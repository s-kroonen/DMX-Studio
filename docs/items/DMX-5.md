# DMX-5: Add the stack layer

## Goal

The Rust profile of dev-standard is active and proven, and every gate of the playbook has a decision,
so that the first feature starts with working checks.

## Scope

- In: `stack=rust`, the two canaries, a decision per variable of the
  [playbook](../process/stack-layer.md), the CI toolchain.
- Out: feature code; gates whose trigger does not exist yet stay open with the step that closes them.

## Research

- [Toolability](../research/stack-toolability.md): the Rust profile is verified except coverage.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | Template pinned at v0.3.0, `stack=rust` | no other upgrade in the same change | owner |

## Spec

None: the playbook lists the steps and when each is done.

## Open questions

- None.

## Next

- PR 5: title `chore(DMX-5): add the Rust stack layer`, a green CI run, the open boxes ticked, merge.
- After the merge: DMX-4 and DMX-5 to `done`; then DMX-12 and the docking test of DMX-16.

## Log

- 2026-12-01: criteria drafted from the playbook.
- 2026-12-01: before the update: the active Rust 1.100.0 toolchain has no clippy and no rustfmt;
  cargo-llvm-cov and cargo-deny are not installed. Template v0.3.0 read: an update sets executable
  bits, runs its `post-update` script and adds the Rust rules and canaries.
- 2026-12-01: profile applied; quality canary (6 cases) and security canary (25 findings) pass. First
  module: the DMX address in `crates/venue`, with a `safety` test and no dependencies. The profile's test
  command skips doc tests, and its file formatter assumes edition 2021; the proposed `project.config`
  lines override both.
- 2026-12-02: CI on PR 5 shows three gaps of the standard (uv missing, lint levels read as
  dependencies, a download without retry); workarounds in `project.config` and `Cargo.toml`, the list
  in `draft-standard-gaps.md`. Next after the merge: DMX-12 and the docking test of DMX-16.

## Issue

Closes: DMX-5

## What and why

The Rust profile of dev-standard v0.3.0 is active, so that code has format, lint, test, coverage and
security gates. A first module, the DMX address in `crates/venue`, proves them. `project.config` decides
every playbook variable; a gate without anything to check yet is `none`, with the item that sets it.

## Acceptance criteria

- [ ] The Rust profile is applied and no guardrail is weakened — verified by: `.copier-answers.yml`, owner review of the template diff
- [x] The canaries pass — verified by: `scripts/check quality-canary`, `scripts/check canary`
- [x] Format, lint, types and tests pass on a first small module — verified by: `scripts/check fast`, `scripts/check test`
- [ ] Coverage runs, the unproven stage of the profile — verified by: `scripts/check coverage`, locally and in CI
- [ ] The Rust toolchain installs in CI — verified by: a green CI run on the PR
- [ ] Every playbook variable is a command, `none` with a reason, or open with the step that closes it — verified by: `project.config`, `scripts/check stack-layer`
- [x] A gate that is set fails on a planted problem — verified by: the "Done when" line of its playbook step

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: owner review of the template diff and `project.config`
- Planted in a scratch copy, each one fails: a 40-branch function (complexity 41 of 15), an `unwrap`, a broken doc test, a dependency with RUSTSEC-2020-0071
- Not verified / known gaps:
  - The CI toolchain, until the CI run of this PR.
  - The Windows build: CI runs on Linux only (ASR-5).
  - The CI setup installs cargo-llvm-cov without a pinned version (standard file).
  - Open gates: architecture (DMX-13), performance (DMX-15), UI (DMX-16), fuzzing (DMX-12), contract and running-app scan (control surface, no item yet).

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: the template update changes standard files; `project.config` is edited by the owner
- Database or API contract change? no
- Rollback: revert
