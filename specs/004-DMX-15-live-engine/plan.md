# Implementation Plan: Engine: live control of fixtures and groups

**Branch**: `feat/DMX-15-live-engine` | **Date**: 2026-12-20 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-DMX-15-live-engine/spec.md`

## Summary

`crates/engine` turns live values on fixtures, selections and groups into one request of 512
slots per update, on its own thread at the period in use. Values live in priority layers: per slot
the highest layer wins, within a layer the last change; live control is the only layer in this
item. With steps on, the engine moves pan and tilt toward their targets by what the slower axis
covers in one update. Show mode refuses every setup change. `crates/link` carries the venue and
the requests to the output process over loopback TCP, in messages with fixed limits, after a
mutual challenge with a secret made at every start; each connection is a host or a read-only
watcher.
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

- `getrandom` 0.4.3, a normal dependency of `crates/link`, for the secret and the challenges
  (R-2). Checked with `scripts/verify-package crates getrandom 0.4.3` on 2026-12-20: it exists,
  licence MIT or Apache-2.0, two owners, 0.4.3 released 2026-06-17 (latest 0.4.4, 2026-12-07).
  Already in `Cargo.lock` through `proptest` and `tempfile`.
- `hmac` 0.13.0, a normal dependency of `crates/link`, for the mutual challenge (R-2). Checked with
  `scripts/verify-package crates hmac` on 2026-12-20: it exists, licence MIT or Apache-2.0, two
  owners, 0.13.0 released 2026-03-29 (latest). It needs `digest` ^0.11.2; `Cargo.lock` holds
  `digest` 0.11.3 through `sha2` 0.11.3, which becomes a normal dependency of `crates/link` too.
  `hmac` is the one new package in the lock file.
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
| IV. Secure by default | engine input checked at its boundary (FR-018); every link message checked for size, kind and range before use, fuzzed (FR-021); the venue checked again in the output process; the command line checked (T025); the Windows access list of the secret folder goes into `docs/security-exceptions.md` as E-004 by the owner | pass |
| V. Transparent AI use | no watermarks | pass |
| VI. Small and simple | three packages that ADR 0003 and the crate rules need; `std` for threads and sockets; one new package in the lock file (`hmac`), from the RustCrypto project that `sha2` comes from | pass |
| VII. Physical safety | every frame still comes from the safety check in the process that writes; the fault rules of `OutputLoop` stay; blackout and steps have `safety` tests; the change to `crates/output` (changed slots) and every line of blackout, steps, link and output process code get the owner's review (SC-007) | pass |
| VIII. Control surface | the link listens on loopback only; every connection passes a mutual challenge and is limited to its role (R-2, FR-024 to FR-027); a pause of 1 s after a failed challenge (FR-029); CS-1 to CS-9 of `docs/security/control-surface.md` mapped in the spec, with pairing by user account (CS-2) and a readable secret per start (CS-7) as owner choices; no API in this item | pass |

Re-check after Phase 1: unchanged. The venue format stays at version 1: `steps` is optional.

**Owner choices on the plan** (constitution VII and VIII):

1. R-2, the transport and authentication of the link: loopback TCP with a mutual challenge, a
   secret per start and roles. Chosen by the owner on 2026-12-20.
2. R-5, the rate rule: the measured period, 1.1 × the longest of the last 8 ticks, between the
   setting and 1 s; higher at once, lower by at most 10 % per second. Chosen by the owner on
   2026-12-23.
3. R-4, the clean stop of the host: `Bye` gives a normal blackout, so the heads keep their aim; the
   next host's first request lifts it. Chosen by the owner on 2026-12-23.
4. FR-022: blackout at the fault stage at the next update when the host's connection closes
   without `Bye`; the 250 ms stay for a host that hangs with the connection open. Chosen by the
   owner on 2026-12-23.
5. Constitution VIII for the link: the control-surface requirements apply, with pairing by user
   account (CS-2), a pause of 1 s after a failed challenge (CS-6, FR-029) and a readable secret per
   start (CS-7). Chosen by the owner on 2026-12-28.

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
  - `docs/security-exceptions.md`: E-004, the access list of the secret folder on Windows (T050).
- [x] Every input from the Security & Data section has a validation step: engine calls in
  `Engine` (FR-018); link messages in `link::read` before any use (data-model.md, limits); the
  venue in `Venue::build` in the output process; the challenge before any other message and the
  role on every message
- [x] Every dangerous operation has a guard and a test: hardware output only through
  `SafetyCheck` in the output process (FR-015, FR-020, `ARCH_CMD`); the link on loopback with a
  mutual challenge and roles (FR-024 to FR-026, R-2); blackout and steps tests tagged `safety`
- [x] No secret or personal data: the link secret is made at run time, kept in a file only the
  user can read, and never written to the repository, a log or a report (FR-027); tests use a
  secret made in the test; test venues are generated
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
├── Cargo.toml                # venue, link, thiserror; feature test-layer; dev: engine with test-layer, proptest, allocation-counter
├── src/
│   ├── lib.rs                # Engine: the public API (contracts/engine-crate.md)
│   ├── target.rs             # Target: fixture, selection, group; Selection
│   ├── value.rs              # Function, LiveValue, the split of 16-bit pan and tilt
│   ├── layers.rs             # Layers: per fixture and channel value and change number; slot table
│   ├── steps.rs              # Steps: per head position last sent and target (R-7)
│   ├── mode.rs               # Mode, Refused
│   └── update_loop.rs        # the thread, due times, the request per update, lateness histogram
└── tests/
    ├── common/               # venue builders, fake clock, strategies
    ├── targets.rs            # FR-001 to FR-005, FR-008, FR-018
    ├── layers.rs             # FR-006, FR-007
    ├── blackout_safety.rs    # FR-009 (engine side)
    ├── steps_safety.rs       # FR-013, FR-014 (engine side), SC-006
    ├── modes.rs              # FR-016, FR-017
    ├── update_loop.rs        # FR-010, FR-012 (engine side), fake clock
    └── no_alloc.rs           # FR-011, SC-002

crates/link/
├── Cargo.toml                # venue, serde_json, thiserror, hmac, sha2, getrandom
├── src/
│   ├── lib.rs                # Message, Kind, limits (contracts/link-protocol.md)
│   ├── read.rs               # read: length, kind and payload checks before use
│   ├── write.rs              # write
│   ├── auth.rs               # challenge, answer and proof; roles (R-2)
│   ├── secret.rs             # make, write and read the secret file; permission check on Linux
│   ├── client.rs             # Client: connect, challenge, send, status (host and watcher)
│   └── server.rs             # Listener: loopback only, one host, up to 4 watchers, the pause after a failed challenge
└── tests/
    ├── messages_safety.rs    # FR-021, FR-028: refusals keep the last state
    ├── auth_safety.rs        # FR-025, FR-026, FR-029: wrong secret, replay, late answer, fake output, roles, pause
    ├── secret.rs             # FR-027: new per start, permissions, never logged
    ├── local_only.rs         # FR-024
    └── fuzz_read.rs          # ignored: random bytes into read (FUZZ_CMD)

crates/output/
├── src/
│   ├── simulator.rs          # + changed slots per frame record (R-5; owner review)
│   └── output_loop.rs        # + source_stopped(stage, now) for Bye and a closed connection (R-4; owner review)
└── tests/
    └── stop_safety.rs        # source_stopped and the changed slots

apps/output/                  # package output-process
├── Cargo.toml                # library output_process, binary output-process; link, venue, safety, output; dev: engine, allocation-counter
├── src/
│   ├── lib.rs                # pub mod args, clients, output_thread, rate, records
│   ├── main.rs               # start-up only; calls the library
│   ├── args.rs               # --port, --simulator <records file>, checked before use
│   ├── clients.rs            # the connection threads: host messages into the slots and the check; watcher queues
│   ├── output_thread.rs      # ticks on a request, without one on its own timer (R-4); Status and Frame to the clients
│   ├── rate.rs               # RateRule (R-5): tick times in, period out
│   └── records.rs            # writer thread for the simulator records file (R-9)
└── tests/
    ├── common/               # start both processes, scripted host, read records
    ├── end_to_end.rs         # FR-020, FR-023: live values, zones, steps on the records
    ├── faults_safety.rs      # FR-022: killed host, closed connection, silent host, Bye, start without host
    ├── link_safety.rs        # FR-021, FR-025, FR-026: refused messages, second host, wrong secret, watcher
    ├── start.rs              # arguments, a taken port, an existing records file
    ├── rate.rs               # FR-012: changed slots, the rate rule, a slow simulator lowers and restores the rate
    ├── no_alloc.rs           # FR-011 (output thread)
    ├── latency.rs            # SC-003: engine and output thread in one process on one clock
    └── timing.rs             # ignored: 30 s at 44 Hz, 512 channels; link time with 1 and 16 universes (SC-001, SC-004, SC-005, SC-008)
```

**Structure Decision**: two library crates and one package with a library and a thin binary, so
that the tests reach the rate rule and the output thread without a second process. `engine` and `link` know neither
`safety` nor `output`; only `output-process` links them, as `ARCH_CMD` requires (R-1). No
`apps/studio` in this item: the integration tests run the engine in a second copy of the test
binary (R-9); the desktop host comes with DMX-16.

## Complexity Tracking

No violations.

## Departures during build *(dev-standard preset)*

- `Cargo.lock` gains three packages, not one: `hmac` 0.13.0 switches on the `mac` feature of
  `digest`, which needs `ctutils` 0.4.9 and that needs `cmov` 0.5.4, for the constant-time
  comparison. Checked with `scripts/verify-package` on 2026-12-31: both exist, licence MIT or
  Apache-2.0, two owners. Approved by the owner on 2026-12-31.
- The simulator gives the changed slots of a record through `Simulator::changed_slots(index)`,
  computed from the records, not through a field of `Record`: an existing test builds `Record`
  and `RecordKind::Frame` as literals and stays unchanged.
- DMX-46, a third change to `crates/output`: a release while the source is still stopped gives a
  normal blackout again (owner, 2026-12-31).
- The link and the output process come before the field `steps` (T006, T008, T044 to T046), which
  needs a line in a test builder of `crates/output`.
- The link refuses an unknown kind by closing the connection: without a kind there is no limit for
  its length, so its payload is never read. Before the challenge passed, every message but
  `Answer` closes the connection too.
- A refusal carries one of 14 reasons and a venue problem a code of item and level
  (`link::Reason`, `link::problem_code`).
- A layer keeps each value with its fixture or group and rebuilds the slot table in the order of
  the changes, in place of a value and a change number per profile channel. Clearing one fixture
  masks older group values for it alone.
- `Refused::UnknownTarget` is split into `UnknownFixture` and `UnknownGroup`; `Skipped` also counts
  the fixtures that took the value, so an empty target shows.
- A function that shares a channel (strobe in the shutter channel) spreads 0 to 255 over its range.
- The engine repeats its last request every 100 ms when the period is longer: at 1 to 4 Hz the
  output process would take the silence for a stopped host (250 ms, DMX-14 FR-022).
- Switching zone protection also changes the venue the engine holds, so the next `Venue` message
  does not switch it back.
- The output process takes `--slow-frames <count>:<ms>`: the first frames of the simulator take
  that long. `Mode::Slow` of the simulator only stamps its records later, so it cannot slow a tick.
- A request, and a zone protection switch, before the first `Venue` of a connection is refused
  (`Reason::NoVenue`): without its venue the values mean something else.
- An urgent command (blackout, release, stop) starts a tick at once; the tick after it keeps its
  distance again, so commands cannot raise the rate without bound.
- A records file line lists channels from 1; `lost <count>` marks records the writer missed. The
  test runner's `latency.rs` accepts one period plus 5 ms in the median, because the longest time
  depends on the load of the machine.
- Without a head speed the steps follow the slower axis too: the default wait gives a speed per
  axis, and the lower one counts for both.
- Steps also hold during a blackout that the output process reports, not only one of the engine.
- Near a zone the safety check holds the head until the light is dark and then sends the steps it
  held at once, so the step limit counts for the requests of the engine and for lit frames.
- A venue, and a switch of zone protection after it, waits in the output thread for the first
  request computed for that venue. Until then the last venue and its last request go on together.
- Without a request the next tick comes after 1.5 periods, or after 0.9 periods and at least 250 ms
  when that is sooner: a silent host is found within 1 s at every period.
- A stop on purpose before the first answer to the venue sends `Bye` too.
- The output process writes its error lines on a thread of its own (`notes.rs`), so a full or closed
  error stream neither holds nor ends the output thread.
