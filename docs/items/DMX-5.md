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

## Spec

None: the playbook lists the steps and when each is done.

## Open questions

- Which small module proves `fast` and `test`: an empty workspace member, or the first real crate?
- Which variables can be decided without code, and which wait for the first feature?

## Log

- 2026-12-01: criteria drafted from the playbook.
- 2026-12-01: before the update: the active Rust 1.100.0 toolchain has no clippy and no rustfmt;
  cargo-llvm-cov and cargo-deny are not installed. Template v0.3.0 read: an update sets executable
  bits, runs its `post-update` script and adds the Rust rules and canaries.

## Issue

Closes: DMX-5

## What and why

## Acceptance criteria

- [ ] The Rust profile is applied and no guardrail is weakened — verified by: `.copier-answers.yml`, owner review of the template diff
- [ ] The canaries pass — verified by: `scripts/check quality-canary`, `scripts/check canary`
- [ ] Format, lint, types and tests pass on a first small module — verified by: `scripts/check fast`, `scripts/check test`
- [ ] Coverage runs, the unproven stage of the profile — verified by: `scripts/check coverage`, locally and in CI
- [ ] The Rust toolchain installs in CI — verified by: a green CI run on the PR
- [ ] Every playbook variable is a command, `none` with a reason, or open with the step that closes it — verified by: `project.config`, `scripts/check stack-layer`
- [ ] A gate that is set fails on a planted problem — verified by: the "Done when" line of its playbook step

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: owner review of the template diff and `project.config`
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: the template update changes standard files; `project.config` is edited by the owner
- Database or API contract change? no
- Rollback: revert
