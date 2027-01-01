# DMX-27: Report the dev-standard gaps found in DMX-5

## Goal

The flaws of dev-standard v0.3.0 that DMX-5 ran into are reported upstream, so that the next update
fixes them and the workarounds in this project can go.

## Scope

- In: a report per gap in the tracker of dev-standard, the workaround here, its removal after the fix.
- Out: changes to standard files in this repository.

## Research

| Gap | Seen in | Workaround here | Upstream |
|---|---|---|---|
| The Rust CI setup does not install `uv`; `coverage-changed` fails with `uvx: command not found` | PR 5, job `test` | `COVERAGE_CMD` in `project.config` installs uv 0.13.7 with pipx | new; close to STD-79 |
| `new-deps` reads `[workspace.lints]` entries (`unwrap_used = "deny"`) as dependencies | PR 5, job `test-integrity` | lint levels as tables: `{ level = "deny" }` | new |
| `scripts/install-tools` downloads without a retry; curl error 618 fails a job | PR 4 `licenses`, PR 5 `stack layer (contract)` | a rerun | new |
| After a failed coverage run, `coverage-total` and `coverage-changed` read the old `lcov.info` and pass | local run with the Fedora cargo | `rm -f lcov.info` in `COVERAGE_CMD` | new |
| The Rust CI setup installs `cargo-llvm-cov` without a version | `.github/actions/setup/action.yml` | none | new; close to STD-79 |
| The Rust profile's `TEST_CMD` skips doc tests (`--all-targets`), so a `compile_fail` test never runs | DMX-5, planted broken doc test | `TEST_CMD` in `project.config` adds `cargo test --doc` | new |
| The Rust profile's `FORMAT_FILE_CMD` fixes edition 2021 | `check.config` | `FORMAT_FILE_CMD` with edition 2024 | new |
| The git policy hook reads `--branch` of `git clone` and `gh` as creating a branch, and blocks reads | DMX-5 | read through `gh api` or by commit | close to issue 4 |
| An agent may not open the branch for an ai-assist item, though it never commits there; work lands on the checked-out branch | DMX-12 and DMX-23, 2026-12-07 | a person opens `feat/` and `chore/` branches | [issue 36](https://github.com/s-kroonen/dev-standard/issues/36); related to issue 24 |

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|

## Spec

None.

## Open questions

- One issue per gap, or one issue with a list?

## Next

- Owner numbers the item; then one issue per gap in dev-standard, or one with the list.

## Log

- 2026-12-02: drafted from DMX-5; checked against the issues and `TODO.md` of dev-standard (STD-1 to STD-93, issues 3 to 26).

## Issue

Closes: DMX-27

## What and why

## Acceptance criteria

- [ ] Every gap above has an issue in dev-standard — verified by: the links in this record
- [ ] A workaround here goes once its fix is in a released version — verified by: `scripts/check standard-version`, the update PR

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: the issues exist
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
