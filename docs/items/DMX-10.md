# DMX-10: FTDI latency timer at 1 ms

## Goal

The output holds 44 Hz without manual driver settings, or tells the operator why it cannot.

## Scope

- In: reading and setting the latency timer when the port opens, on Windows and Linux; the message
  when that fails.
- Out: other interfaces, pipelined writes.

## Research

- [Output note, spike DMX-7](../research/stack-output-engine-safety.md): at 16 ms an acknowledgement
  takes a 16 ms step and 44 Hz reaches about 41.7 Hz at 39 channels; at 1 ms 44 Hz holds up to 64.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-11-30 | The dongle code handles the timer | both systems default to 16 ms | owner |
| 2026-12-01 | Type feature, with a spec | it adds product code | owner |
| 2026-12-01 | Build as much as possible without the Mini-USB | it is not at hand | owner |
| 2026-12-01 | The item stays open for the Mini-USB criteria | no separate hardware item | owner |
| 2026-12-01 | The timer code belongs to this item | not part of another output item | owner |

## Spec

`specs/<nnn>-ftdi-latency-timer/` with Issue DMX-10, written with `/speckit-specify` before the code.
The criteria below are its input.

## Open questions

- Order: the timer code needs `crates/output`, which has no item yet. Build it with that feature or after it?
- Windows: registry value, FTDI D2XX, or a message only? Rights and the portable build (ASR-9) decide.
- Linux: the sysfs value needs write rights; a udev rule, or a message only?

## Next

- Waits for the output code. Its spec starts once `crates/output` exists (DMX-14).

## Log

- 2026-12-01: criteria drafted.
- 2026-12-01: type changed from chore to feature; criteria split into those with and without the Mini-USB.

## Issue

Closes: DMX-10

## What and why

## Acceptance criteria

- [ ] The output reads the timer when it opens the port, on Windows and Linux — verified by: test against a fake
- [ ] A value above 1 ms is set to 1 ms where the rights allow it — verified by: test against a fake
- [ ] Without the rights the operator sees the value, the effect and the fix, and the output keeps running — verified by: test
- [ ] At 16 ms the rate drops as ASR-1 says and nothing stalls — verified by: test with a slow fake port
- [ ] Mini-USB: the real timer is read, and set from 16 ms to 1 ms after a replug — verified by: by hand on Fedora and Windows
- [ ] Mini-USB: at 1 ms, 44 Hz holds with 39 and 64 changed channels and 0 overruns over 30 s — verified by: measurement on both systems

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: Mini-USB on Fedora and Windows
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert; the driver setting stays as it is
