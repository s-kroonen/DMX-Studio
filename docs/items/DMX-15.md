# DMX-15: Engine: live control of fixtures and groups

## Goal

Live values for fixtures and groups become output frames at 44 Hz, on their own thread.

## Scope

- In: `crates/engine`: selection, live values, priority layers, groups, edit and show mode, update
  loop; `apps/output`: the output process with the safety check and the simulator, the local link
  to the host; integration tests of both processes.
- Out: cues, programs, effects, sound; the DMX4ALL driver, the supervisor, fixture defaults (DMX-32).

## Research

- [Output, engine and safety](../research/stack-output-engine-safety.md): C-2, spike DMX-7.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | Movement in small steps is an option, off by default | steps can slow or roughen movement on a slow interface | owner |
| 2026-12-20 | Per channel the highest priority layer wins; within a layer the last change wins | cues and programs come later and need a priority over live control or under it | owner |
| 2026-12-20 | A channel no layer sets holds its profile default; fixture defaults stay DMX-32 | smallest change, venue format unchanged | owner |
| 2026-12-20 | The output process (`apps/output`) and its link to the host are part of this item | integration tests prove the engine and the safety check together | owner |
| 2026-12-20 | The link: loopback TCP, a mutual challenge with a secret made at every start, host and read-only watcher roles, the universe number in every request | a fixed token is readable and replayable; later watchers need a door without control; many universes need no redesign | owner |
| 2026-12-23 | The rate follows the measured tick time: 1.1 × the longest of the last 8, between the setting and 1 s, lower by at most 10 % per second | halving would stop near 5.5 Hz where the Mini-USB carries about 6.5 Hz | owner |
| 2026-12-23 | A clean stop (`Bye`) gives a normal blackout that the next host lifts | the heads keep their aim; nothing failed | owner |
| 2026-12-23 | A host connection that closes without `Bye` gives the fault-stage blackout at the next update | a killed host is dark within one update, not after 250 ms | owner |
| 2026-12-28 | The control-surface requirements apply to the link: pairing by user account (CS-2), a pause of 1 s after a failed challenge (CS-6), a readable secret per start (CS-7) | the link can release a blackout and switch zone protection off; a lockout would let any local program shut the studio out | owner |
| 2026-12-28 | Show mode also refuses a change of the rate | the rate is setup, and the engine contract lists it there | owner, with the analysis fixes |
| 2026-12-31 | The output thread ticks when a request arrives, and on its own timer without one | a live change reaches its frame within one update period (SC-003), not two | owner |
| 2026-12-31 | The build stops at T026 for the owner's review of `crates/output` | a fault there reaches every later story | owner |
| 2026-12-31 | T026 approved: `OutputLoop::source_stopped` and `Simulator::changed_slots` | reviewed at the stop | owner |
| 2026-12-31 | `ctutils` 0.4.9 and `cmov` 0.5.4 in `Cargo.lock` | `hmac` 0.13.0 needs them | owner |
| 2026-12-31 | DMX-46 is fixed before T005, in `OutputLoop::tick` | a new host can send `Release` before its first `Request` (T030) | owner |

## Spec

`specs/004-DMX-15-live-engine/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- ASR-1 jitter limit and ASR-7 CPU budget have no number yet; this item measures both.
- The order of the layers of cues and programs: decided with those items.

## Next

- Owner: allow the line `steps: false` in the test builder `crates/output/tests/common/mod.rs`. The
  field `steps` and user story 4 (T006, T008, T044 to T046, the steps in T038) are built and
  tested in a clone outside the repository and go in after that.
- Agent, then: the steps rows of the Proof table (T052), T054 to T056, the pull request into `dev`.
- Owner: two findings of `scripts/check sast` need an entry in `docs/security-exceptions.md` and an
  inline `nosemgrep`, as E-003 has: `args-os` in `apps/output/src/main.rs` (the command line of the
  output process, checked in `args.rs`, without the program name) and `current-exe` in
  `apps/output/tests/common/mod.rs` (a test starts itself again as the host, research R-9).
- Owner: the label `test-change`, for the 4 ignored tests (`fuzz_read` and 3 measurements).
- Owner: the label `large-change` on the pull request (more than 800 lines).
- Owner: T049, `PERF_CMD` and `FUZZ_CMD` in `project.config`, and `crates/link` and the package
  `output-process` in the project map of `AGENTS.md` (plan, Guardrails); T050, E-004 in
  `docs/security-exceptions.md`; T055, the line-by-line review.
- Owner: T051 and T053 on Fedora, Windows and the venue laptop; a cloud session cannot run them.
- Owner, with the review of the plan: the limits of 0.9 and 1.5 periods in research R-4.
- Owner: `scripts/repo-settings apply`, so that the ruleset on `main` and `dev` requires signed
  commits (`verify` reports `rule missing: required_signatures`).

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-20: DMX-14 merged (PR 14). Checks on `dev` at `956d3cb`: `scripts/check all` passes
  (310 tests, 152 tagged `safety`; sast and canary skipped, DMX-38); `scripts/check
  standard-version` passes (v0.4.1); `scripts/repo-settings verify` fails on the missing
  `required_signatures` rule, while GitHub verifies the signatures of `956d3cb`, `15e13d2` and
  `bd6a521`. In `TODO.md` on the owner's request: DMX-14 `done`, DMX-15 `doing`, the open items
  numbered DMX-27 to DMX-44, and `docs/items/draft-standard-gaps.md` renamed to
  `docs/items/DMX-27.md`.
- 2026-12-20: spec drafted in `specs/004-DMX-15-live-engine/` (FR-001 to FR-019, SC-001 to
  SC-007); three questions wait for the owner.
- 2026-12-20: owner answered the three questions (Choices); the output process and the
  integration tests joined the item (FR-020 to FR-024, user story 6).
- 2026-12-20: `ARCH_CMD` applied by the owner (DMX-34, `5f27e32`) with the package names
  `output-process` and `supervisor`. Plan, research (R-1 to R-10), data model, contracts and
  quickstart written; `getrandom` 0.4.3 checked with `scripts/verify-package`. Three choices wait
  for the owner.
- 2026-12-20: owner chose the secured link (Choices): spec FR-024 to FR-028, SC-008 and user
  story 6 scenarios 8 to 10; research R-2 and R-3, data model, link contract, plan and quickstart
  brought in line. `hmac` 0.13.0 checked with `scripts/verify-package` and against `digest` 0.11.3
  in `Cargo.lock`.
- 2026-12-23: owner chose the measured rate rule, a normal blackout on a clean stop and the
  fault-stage blackout at the next update when the host's connection closes (Choices). Research
  R-4 and R-5, spec FR-022, data model (`Status` carries the period in microseconds), contracts
  and plan brought in line; `OutputLoop::source_stopped` added to the planned changes of
  `crates/output` for the owner's review.
- 2026-12-23: tasks written (T001 to T055): setup, foundation, US1, US6 before US2 and US3
  because their simulator proofs run through the output process, then US4, US5 and the polish.
- 2026-12-28: `/speckit-analyze` gave 18 findings (1 critical, 4 high); all fixed in the spec,
  plan, research, data model, contracts and tasks (T001 to T056, FR-029 new). The output process
  gets a library target, the venue goes out at connect in US6, and the control-surface
  requirements are mapped to the link. SC-003 waits for the owner.
- 2026-12-31: owner chose the tick on a request (Choices); research R-4, the plan, T031 and T039
  brought in line. `dev` with DMX-45 merged into the branch: feature work is agentic.
- 2026-12-31: T001 to T004, built in a cloud session on `claude/cool-einstein-340dc1`, made from
  `cde475b`: the packages `engine`, `link` and `output-process` with empty modules. `Cargo.lock`
  gains the three packages, `hmac` 0.13.0, `ctutils` 0.4.9 and `cmov` 0.5.4.
  `scripts/check architecture` passes: `safety` only under `output` and `output-process`, `output`
  only under `output-process`, no `serial2` or `serialport`; `engine` links `link` and `venue`,
  `link` links `venue`.
- 2026-12-31: T021 and T026. `crates/output/tests/stop_safety.rs` fails before T026: it does not
  compile (E0599, no `source_stopped` and no `changed_slots`), and with empty bodies 3 of its 4
  tests fail; the fourth guards that a clean stop never weakens a blackout. All 4 pass with T026,
  and the existing tests of `crates/output` pass unchanged. A probe found DMX-46, which `dev` has
  as well.
- 2026-12-31: checks in the cloud session (Linux), one `scripts/check all` and then `coverage` again:
  every stage passes (314 tests, 156 tagged `safety`, coverage 95.9 %). `coverage` failed in the
  first run for want of `cargo-llvm-cov` and passes with it installed. The malicious-packages scan
  did not run (`api.osv.dev` is blocked there); CI runs it. Windows was not checked.
- 2026-12-31: owner approved T026, the two packages and the rule of DMX-46 (Choices). DMX-46 fixed
  on this branch: `docs/items/DMX-46.md`.
- 2026-12-31: the link (T007, T011, T012, T018 to T020, T027 to T029), built in one go because
  the reader, the challenge and the listener share their tests. `VenueParts` has its JSON form;
  the field `steps` of T006 and T008 is open (Next). `fuzz_read` ran for 8 s without a finding.
- 2026-12-31: the engine without steps (T005, T009, T010, T013 to T017, T034, T036, T037, T047,
  T048): targets, layers, blackout, modes and pace, with 33 tests. The update thread compiles and
  has its tests with the output process.
- 2026-12-31: the output process (T022 to T025, T030 to T033, T035, T039 to T043): connection
  threads, output thread, rate rule, records file, and the end-to-end tests with two processes. A
  release at a low rate showed values of up to one period ago; the engine sends the current request
  right before each release, with a test that fails without it.
- 2026-12-31: timing in the cloud container (4 cores, release mode, not a target machine): 0
  overruns in 30 s with 512 changing channels, lateness 99th percentile 0.361 ms and longest 3.2 ms,
  update below 0.001 ms and a set on a group of 50 fixtures 0.008 ms (medians), a request over the link 0.138 ms
  with 1 universe and 0.095 ms with 16 (medians).
- 2026-12-31: Proof table with the test names and the link section of the control-surface
  document (T052, steps rows open). `cargo clippy` for `x86_64-pc-windows-gnu` passes for `link`,
  `engine` and `output-process`; no test ran on Windows.
- 2027-01-01: `scripts/check all` in the cloud session: every stage passes (432 tests, 216 tagged
  `safety`) but `sast`, and the malicious-packages scan did not run (`api.osv.dev` is blocked).
  `sast` had 5 findings: 3 temporary folders in tests are fixed, 2 wait for the owner (Next).
  `pr-size` and `test-integrity` fail until the owner sets their labels.

## Issue

Closes: DMX-15

## What and why

## Acceptance criteria

- [ ] Colour, dimmer, strobe, pan/tilt and custom channels work for a fixture, a selection and a group — verified by: unit tests
- [ ] Blackout wins over every source — verified by: test tagged `safety`
- [ ] With steps on, a pan/tilt change goes out below the head's slowest speed along the checked path; off is the default — verified by: test tagged `safety`
- [ ] With steps off, a move that can touch a zone follows the DMX-14 rule for moves without steps — verified by: test tagged `safety`
- [ ] Only changed channels go out, and a slow output lowers the rate (ASR-1) — verified by: tests with the simulator
- [ ] 44 Hz with 512 changing channels gives 0 overruns over 30 s on the simulator — verified by: benchmark on Fedora and Windows
- [ ] The loop allocates nothing per frame — verified by: test with a counting allocator
- [ ] Show mode refuses setup changes in the engine — verified by: unit test
- [ ] A higher priority layer wins per channel, the last change within a layer — verified by: unit tests
- [ ] The output process checks every request and blacks out within 1 s when the host crashes, hangs or closes the link — verified by: integration tests tagged `safety` with two processes
- [ ] A message on the link that is broken or out of range is refused — verified by: tests tagged `safety` and a fuzz test
- [ ] Only a client that passes the mutual challenge connects, and a watcher cannot change state — verified by: tests tagged `safety`

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: measurement on Fedora and Windows
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
