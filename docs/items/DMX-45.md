# DMX-45: Every work type at the agentic level

## Goal

An agent does every step from the item number to the pull request, for every work type, also in a
cloud session. The owner steers in the chat, reviews the pull request and merges.

## Scope

- In: `feature_level: agentic` in the answers of dev-standard v0.4.1 and the files it generates; the
  README section "How AI is used". Docs, chore and refactor work on `chore/` branches by an agent.
  Item numbers and the status `done` by an agent.
- Out: merges, tags, releases, approval labels and guardrail files, which stay with a person.

## Research

- `docs/process/updating.md`: the answers of the template set the AI level per work type; docs, chore
  and refactor work has no answer.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-31 | Feature work is agentic | a commit by hand after each step takes too long, and a cloud session cannot work at the ai-assist level | owner |
| 2026-12-31 | Every other work type is agentic too, and agents number items | the owner's input is the chat and the merge | owner |
| 2026-12-31 | Docs, chore and refactor work keeps its `chore/DMX-<n>-<slug>` branches; the git policy allows them through a local change | the branch name shows the work type; the standard has no setting for it ([dev-standard issue 45](https://github.com/s-kroonen/dev-standard/issues/45)) | owner |

## Spec

None: a setting of the standard and a project rule.

## Open questions

- None.

## Next

- Owner: add the label `guardrail-change` to the pull request, review and merge.
- Owner: merge `dev` into `feat/DMX-15-live-engine`. An agent then sets "Next free number" in
  `TODO.md` to DMX-46 there, and DMX-45 to `done`.

## Log

- 2026-12-31: owner ran `copier update` for v0.4.1 with `feature_level=agentic`: six files changed,
  no conflicts. DMX-27 to DMX-44 are numbered on `feat/DMX-15-live-engine`, so this item takes
  DMX-45, and the line "Next free number" changes on that branch.
- 2026-12-31: `scripts/check hooks` passes (248 cases, 3 parsers).
- 2026-12-31: owner widened the item to every work type and the item numbers. Without the
  `AGENT_BRANCH_RE` line, `todo-ids` fails on `feat/DMX-15-live-engine`: `feat/` counts as an agent
  branch, and that branch numbers DMX-27 to DMX-44.

## Issue

Closes: DMX-45

## What and why

Every work type moves to the agentic level. An agent numbers the item, works on its own branch,
commits, pushes and opens the pull request, so a cloud session can do the whole step. The change is
the template answer `feature_level` and the files generated from it, a project rule in `AGENTS.md`,
an override in `project.config`, and the text of `TODO.md` and the README. The merge stays with a
person, and CI stays the gate.

## Acceptance criteria

- [x] The git policy lets an agent create, commit on and push `feat/` and `chore/` branches — verified by: `scripts/check hooks`
- [x] The git policy still blocks merges, tags, force pushes and pushes to `main` and `dev` — verified by: `scripts/check hooks`
- [ ] An agent branch that numbers items passes — verified by: `scripts/check todo-ids` on `feat/DMX-15-live-engine`
- [ ] `AGENTS.md`, `docs/process/workflow.md`, `TODO.md` and the README name the same rules — verified by: review

## How it was verified

- [x] `scripts/check all` passes locally on Windows (310 tests, 152 tagged `safety`, 248 hook cases)
- Not verified / known gaps: `todo-ids` on `feat/DMX-15-live-engine` runs after the merge of `dev`
  into that branch.

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: `.claude/hooks/git-policy.sh`, `.copier-answers.yml`,
  `AGENTS.md`, `check.config`, `project.config`, `tests/hooks/cases.tsv`; label `guardrail-change`
- `git-policy.sh` and `cases.tsv` are standard files with a local change: an update of the standard
  can replace it or conflict with it until dev-standard issue 45 is done.
- `todo-ids` does not stop two branches from taking the same number; the rule in `AGENTS.md` asks
  the agent to look at the open branches first.
- Database or API contract change? no
- Rollback: revert
