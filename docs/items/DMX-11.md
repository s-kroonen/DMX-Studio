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
- A hung host still holds the port. Windows opens serial ports exclusively (ASSUMPTION: not tested).

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | 10 runs per failure and system | enough for this test | owner |
| 2026-12-01 | Build as much as possible without the Mini-USB | it is not at hand | owner |
| 2026-12-01 | The item stays open for the Mini-USB criteria | no separate hardware item | owner |

## Spec

None yet: the ADR is the result.

## Open questions

- Option A: the supervisor ends the host, then opens the port. Does the operating system free it in time?
- Option B: the supervisor owns the port and the host sends it frames. Cost: a process hop per update.
- What watches the supervisor, and what happens when both stop or the computer freezes?
- Is there a way to darken the lights without the computer, for the case that everything stops?

## Next

- Waits for the Mini-USB for the hardware criteria. The design and the spike with a simulated interface can start after DMX-14.

## Log

- 2026-12-01: criteria drafted.
- 2026-12-01: 10 runs instead of 20; criteria split into those with and without the Mini-USB. A simulated
  port cannot show how fast a system frees the real port, or that the lights go dark.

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
- [ ] Manual check: spike with the Mini-USB and a fixture, on Fedora and Windows
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert; no code depends on the design
