# Implementation Plan: Engine: live control of fixtures and groups

**Branch**: `feat/DMX-15-live-engine` | **Date**: 2026-12-20 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-DMX-15-live-engine/spec.md`

## Summary

`crates/engine` turns live values on fixtures, selections and groups into one request of 512
slots per update, on its own thread at the rate in use. Values live in priority layers: per slot
the highest layer wins, within a layer the last change; live control is the only layer in this
item. With steps on, the engine moves pan and tilt toward their targets by what the slower axis
covers in one update. Show mode refuses every setup change. `crates/link` carries the venue and
the requests to the output process over loopback TCP with a token, in messages with fixed limits.
`apps/output` (`output-process`) checks every request with `safety::SafetyCheck`, sends it with
`output::OutputLoop` to the simulator, lowers the rate when the output falls behind and blacks out
when the host crashes, hangs or closes the link. Integration tests run the host and the output
process as two processes ([research.md](research.md)).

## Technical Context *(from the stack decision, not chosen here; dev-standard preset)*

**Stack decision**: `docs/decisions/0002-choose-the-stack.md` (status: accepted on 2026-11-27)
**Language/Version**: Rust 1.100.0 (`rust-toolchain.toml`), edition 2024, one Cargo workspace
**Primary Dependencies**: `crates/venue`, `crates/safety`, `crates/output` (output process only); `serde` and `serde_json` (already in `crates/venue`); `thiserror`; `std::net` and `std::thread` for the link and the loops
**Storage**: venue folder (DMX-12); one optional field `steps` in `venue.json` (R-7)
**Testing**: `cargo test --all-targets --locked` and `cargo test --doc --locked` (`TEST_CMD`); `scripts/check safety`; `proptest` for SC-006; `allocation-counter` for FR-011 and SC-002; integration tests with two processes (R-9); a fuzz test of `link::read` added to `FUZZ_CMD`
**Target Platform**: Windows and Linux hosts; loopback TCP behaves the same on both
**Performance Goals / Constraints**: 44 Hz with 512 changing channels and 0 overruns over 30 s on the simulator (SC-001); no allocation per update in the engine loop and the output loop (FR-011); blackout within 1 s of a host crash, hang or closed link (FR-022); jitter and engine time measured for ASR-1 and ASR-7 (SC-004, SC-005)

**New dependencies for this feature**:

- `getrandom` 0.4.3, a normal dependency of `output-process`, for the 32-byte link token (R-2;
  waits for the owner's choice 1). Checked with `scripts/verify-package crates getrandom 0.4.3` on
  2026-12-20: it exists, licence MIT or Apache-2.0, two owners, 0.4.3 released 2026-06-17 (latest
  0.4.4, 2026-12-07). Already in `Cargo.lock` through `proptest` and `tempfile`, so the lock file
  gains no new package.
- `allocation-counter` 0.8.1 becomes a dev-dependency of `crates/engine` and `output-process`; it is
  in the workspace since DMX-14 (verified there).
- `proptest` 1.12.0 becomes a dev-dependency of `crates/engine`; in the workspace since DMX-12.

**Needs a new decision record?** no. ADR 0003 option C places the safety check in the output
process; this item builds that process. The transport choice of R-2 goes into the ADR's
consequences if the owner wants a record of it.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Spec before code | spec with a Proof row per FR and SC, issue DMX-15, owner answers of 2026-12-20, plan before code | pass |
| II. Humans decide | ai-assist: the owner commits; `ARCH_CMD` applied by the owner; `PERF_CMD`, `FUZZ_CMD` and the AGENTS.md project map are listed for the owner below | pass |
| III. Proven | every FR and SC has a test, except FR-015 and SC-007 (review), SC-001, SC-004 and SC-005 (measurements) | pass |
| IV. Secure by default | engine input checked at its boundary (FR-018); every link message checked for size, kind and range before use, fuzzed (FR-021); the venue checked again in the output process | pass |
| V. Transparent AI use | no watermarks | pass |
| VI. Small and simple | three packages that ADR 0003 and the crate rules need; `std` for threads and sockets; one new dependency (`getrandom`), already in the lock file | pass |
| VII. Physical safety | every frame still comes from the safety check in the process that writes; the fault rules of `OutputLoop` stay; blackout and steps have `safety` tests; the change to `crates/output` (changed slots) and every line of blackout, steps, link and output process code get the owner's review (SC-007) | pass |
| VIII. Control surface | the link listens on loopback only and needs the token (R-2); no API in this item | pass if the owner chooses R-2 option A or B; fails without authentication |

Re-check after Phase 1: unchanged. The venue format stays at version 1: `steps` is optional.

**Owner choices on the plan** (constitution VII and VIII):

1. R-2, the transport and authentication of the link: (A) loopback TCP with a token file, as
   proposed; (B) named pipes and Unix sockets with operating-system permissions; (C) loopback TCP
   without a token (fails constitution VIII: any local program could release a blackout or switch
   zone protection off).
2. R-5, the rate rule: halve the rate when a tick ends late, double it back after 44 ticks on
   time, with 1 Hz as the floor.
3. R-4, the clean stop of the host: the host sends `Blackout` at the venue's fault stage, then
   `Bye`, before it exits (ADR 0003, "Host stopped"). Proposed; the operator sees the lights go
   dark when the studio closes.

## Guardrails & Security Check *(dev-standard preset)*

*GATE: pass before implementation; re-check before marking the plan done.*

- [x] No change to guardrail files by the agent. For the owner:
  - `project.config` `ARCH_CMD`: applied by the owner on 2026-12-20 with the package names
    `output-process` and `supervisor`.
  - `project.config` `PERF_CMD`: the timing test of R-10, once it exists (now `none`).
  - `project.config` `FUZZ_CMD`: add the fuzz test of `link::read`, for example
    `cargo test -p venue --locked --test fuzz_load -- --ignored && cargo test -p link --locked --test fuzz_read -- --ignored`.
  - `AGENTS.md` sections 7 and 8: the project map gains `crates/link` and the package name
    `output-process`; section 7 names the engine's link to the output process.
- [x] Every input from the Security & Data section has a validation step: engine calls in
  `Engine` (FR-018); link messages in `link::read` before any use (data-model.md, limits); the
  venue in `Venue::build` in the output process; the token in `Hello` before any other message
- [x] Every dangerous operation has a guard and a test: hardware output only through
  `SafetyCheck` in the output process (FR-015, FR-020, `ARCH_CMD`); the link on loopback with a
  token (FR-024, R-2); blackout and steps tests tagged `safety`
- [x] No secret or personal data: the token is made at run time and never written to the
  repository; test venues are generated
- [x] `scripts/check all` is part of the verification steps ([quickstart.md](quickstart.md))

## Project Structure

### Documentation (this feature)

```text
specs/004-DMX-15-live-engine/
├── spec.md
├── plan.md                       # this file
├── research.md                   # Phase 0: R-1 to R-10
├── data-model.md                 # Phase 1: engine, link and output process types
├── quickstart.md                 # Phase 1: how to verify
├── contracts/
│   ├── engine-crate.md           # Phase 1: public functions of crates/engine
│   └── link-protocol.md          # Phase 1: messages, limits, order
├── checklists/requirements.md
└── tasks.md                      # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
Cargo.toml                    # members = ["crates/*", "apps/*"]

crates/venue/src/
├── venue.rs                  # + Serialize, Deserialize on VenueParts; + SafetySettings.steps
└── folder/master.rs          # steps in venue.json, optional

crates/engine/
├── Cargo.toml                # venue, link, thiserror; dev: proptest, allocation-counter
├── src/
│   ├── lib.rs                # Engine: the public API (contracts/engine-crate.md)
│   ├── target.rs             # Target: fixture, selection, group; Selection
│   ├── value.rs              # Function, LiveValue, the split of 16-bit pan and tilt
│   ├── layers.rs             # Layers: per fixture and channel value and change number; slot table
│   ├── steps.rs              # Steps: per head position last sent and target (R-7)
│   ├── mode.rs               # Mode, Refused
│   └── update_loop.rs        # the thread, due times, the request per update, lateness histogram
└── tests/
    ├── targets.rs            # FR-001 to FR-005, FR-008, FR-018
    ├── layers.rs             # FR-006, FR-007
    ├── blackout_safety.rs    # FR-009 (engine side)
    ├── steps_safety.rs       # FR-013, FR-014 (engine side), SC-006
    ├── modes.rs              # FR-016, FR-017
    ├── update_loop.rs        # FR-010, FR-012 (engine side), SC-003, fake clock
    └── no_alloc.rs           # FR-011, SC-002

crates/link/
├── Cargo.toml                # venue, serde_json, thiserror
├── src/
│   ├── lib.rs                # Message, Kind, limits (contracts/link-protocol.md)
│   ├── read.rs               # read: length, kind and payload checks before use
│   ├── write.rs              # write
│   ├── client.rs             # Client: connect, hello, send, status (host side)
│   └── server.rs             # Listener: loopback only, one host, token (output side)
└── tests/
    ├── messages_safety.rs    # FR-021: refusals keep the last state
    ├── local_only.rs         # FR-024
    └── fuzz_read.rs          # ignored: random bytes into read (FUZZ_CMD)

crates/output/src/
└── simulator.rs              # + changed slots per frame record (R-5; owner review)

apps/output/                  # package output-process
├── Cargo.toml                # link, venue, safety, output, getrandom; dev: engine, allocation-counter
├── src/
│   ├── main.rs               # arguments: --port, --simulator <records file>, --token-file
│   ├── host.rs               # the link reader thread: messages into the shared slot and the check
│   ├── output_thread.rs      # ticks at the rate in use, rate rule (R-5), Status to the host
│   ├── token.rs              # token file (R-2)
│   └── records.rs            # writer thread for the simulator records file (R-9)
└── tests/
    ├── common/               # start both processes, scripted host, read records
    ├── end_to_end.rs         # FR-020, FR-023: live values, zones, steps on the records
    ├── faults_safety.rs      # FR-022: killed host, silent host, closed link, start without host
    ├── link_safety.rs        # FR-021: refused messages, second host, wrong token
    ├── rate.rs               # FR-012: changed slots, a slow simulator lowers and restores the rate
    └── timing.rs             # ignored: 30 s at 44 Hz, 512 channels (SC-001, SC-004, SC-005)
```

**Structure Decision**: two library crates and one binary. `engine` and `link` know neither
`safety` nor `output`; only `output-process` links them, as `ARCH_CMD` requires (R-1). No
`apps/studio` in this item: the integration tests run the engine in a second copy of the test
binary (R-9); the desktop host comes with DMX-16.

## Complexity Tracking

No violations.

## Departures during build *(dev-standard preset)*

- [none yet]
