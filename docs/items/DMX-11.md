# DMX-11: Safety design, supervisor and port ownership

## Goal

An accepted design says who owns the serial port and how the lights go dark within 1 s when the host
crashes, hangs or is stopped (QA-2, ASR-4, ASR-11).

## Scope

- In: the design, a spike that proves it on both systems, the ADR, the safety tests it needs.
- Out: the output code. A person decides every safety choice (constitution VII).

## Research

- [Output note](../research/stack-output-engine-safety.md): the interface holds its last values after
  a crash; blackout is a device command (`B1`).
- [Port ownership](../research/safety-port-ownership.md): Windows refuses a second open of a port
  that a process holds and frees it only after the holder has exited and its pending I/O has
  ended; on Linux serial2 opens without an exclusive lock.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | 10 runs per failure and system | enough for this test | owner |
| 2026-12-01 | Build as much as possible without the Mini-USB | it is not at hand | owner |
| 2026-12-01 | The item stays open for the Mini-USB criteria | no separate hardware item | owner |
| 2026-12-06 | Option C: an output process owns the port and the safety check; a supervisor watches it | a host hang or crash reaches blackout without ending a process; the slow path remains only for the small output process | owner |

## Spec

[ADR 0003](../decisions/0003-supervisor-and-port-ownership.md) (proposed): options A, B and C, the
safe state per failure and the `safety` tests by name.

## Open questions

- Option A: the supervisor ends the host, then opens the port. Does the operating system free it in time?
- Option B: the supervisor owns the port and the host sends it frames. Cost: a process hop per update.
- What watches the supervisor, and what happens when both stop or the computer freezes?
- Is there a way to darken the lights without the computer, for the case that everything stops?

## Next

- Windows: port `spikes/dmx11/` on `spike/DMX-11-port-owner-hang` (`TerminateProcess`, a hang
  without `SIGSTOP`, no `/proc`) and run it, 10 runs per failure.
- Mini-USB, on Fedora and Windows: the spike against the real port, the time to a free port with
  a pending FTDI write, lights dark on a fixture, no overrun at 44 Hz with 64 channels.
- `ARCH_CMD` is `none` until DMX-13 sets it; it then also checks that `apps/studio` does not depend
  on `crates/output`.

## Log

- 2026-12-01: criteria drafted.
- 2026-12-01: 10 runs instead of 20; criteria split into those with and without the Mini-USB. A simulated
  port cannot show how fast a system frees the real port, or that the lights go dark.
- 2026-12-05: ADR 0003 drafted with options A, B and C before DMX-14; research note on port
  ownership. The choice waits for the owner.
- 2026-12-06: owner chose option C; the hang detection time stays at 250 ms until the spike.
  ADR 0003 accepted; the scope of DMX-14 fits the output process (owner). AGENTS.md sections 7
  and 8 describe the output process (owner). Spike of option C with a simulated interface on
  Fedora: every failure reaches `B1` within 1 s, longest 273.5 ms.

## Issue

Closes: DMX-11

## What and why

## Acceptance criteria

- [ ] An ADR compares at least options A and B and is accepted by the owner — verified by: `docs/decisions/`
- [ ] Every failure has a defined safe state: host crash, host hang, host stopped, supervisor crash, cable pulled, computer frozen — verified by: a table in the ADR; what software cannot cover is named
- [ ] The blackout command leaves within 1 s after a host crash and after a host hang — verified by: spike with a simulated interface on Windows and Linux, 10 runs each, longest time recorded
- [ ] Mini-USB: the lights are dark within 1 s after a host crash and after a host hang — verified by: spike with a fixture on Windows and Linux, 10 runs each, longest time recorded
- [ ] A frame cannot reach the interface without the safety check (ASR-3) in the chosen design — verified by: ADR, owner review
- [ ] Mini-USB: the design adds no overrun at 44 Hz with 64 changed channels — verified by: spike measurement on both systems
- [ ] The `safety` tests the output code needs are listed by name — verified by: ADR

## How it was verified

- [ ] `scripts/check all` passes locally
- [x] ADR 0003 compares options A, B and C, has the safe state per failure and the `safety` tests
  by name; accepted by the owner (2026-12-06)
- [x] Spike, simulated interface, Fedora (2026-12-06), 10 runs per failure, longest time to `B1`:
  host crash 22.7 ms, host hang 273.5 ms, host stopped 23.5 ms, output process crash 6.2 ms,
  output process hang 255.8 ms, output loop stuck 255.7 ms; 0 frames after `B1`
- [ ] Spike, simulated interface, Windows
- [ ] Manual check: spike with the Mini-USB and a fixture, on Fedora and Windows
- Not verified / known gaps: Windows; the FTDI driver (time to a free port with a pending write);
  a hang inside a kernel wait; times under the load of the 3D view and audio.

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: AGENTS.md sections 7 and 8, changed by the owner
- Database or API contract change? no
- Rollback: revert; no code depends on the design
