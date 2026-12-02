# DMX-4: Decide the stack

## Goal

The languages, toolkits and libraries of DMX Studio are chosen on evidence and recorded in an
accepted decision, so that the stack layer (DMX-5) and the first feature can start.

## Scope

- In: quality attributes, concerns, research per concern, spike results, ADR 0002, project rules,
  item records (`docs/items/`).
- Out: code, the stack layer (DMX-5), the design of single features.

## Research

- [Quality attributes, ASRs and concerns](../product/quality-attributes.md)
- [Output, engine and safety](../research/stack-output-engine-safety.md): C-1 to C-3, spike DMX-7
- [Audio](../research/stack-audio.md): C-8, spike DMX-8
- [UI, 3D and clients](../research/stack-ui.md): C-4 to C-6, spike DMX-9 with Android
- [API, storage, maths, packaging](../research/stack-api-storage-libraries.md): C-7, C-9 to C-11, C-13
- [Toolability](../research/stack-toolability.md): C-12, totals, fallback
- Raw results: `spikes/*/FINDINGS.md` on the three `spike/DMX-*` branches

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-11-26 | Dart/Flutter and MAUI out | weak beyond the UI; experimental Linux backend | owner |
| 2026-11-26 | Hybrid Rust and .NET as fallback | depends on the spikes | owner |
| 2026-11-27 | Changed channels at 44 Hz, lower rate for larger frames | the 38400 baud line carries about 80 channels per update | owner |
| 2026-11-27 | Rust only, egui | [ADR 0002](../decisions/0002-choose-the-stack.md) | owner |
| 2026-11-30 | PipeWire as the Linux audio backend | 2.7 ms against 18.7 ms through the PulseAudio layer | owner |
| 2026-11-30 | No .NET timing retest, Avalonia dropped from tests | no effect on the order of the options | owner |
| 2026-12-01 | The room name in the imported venue file stays | no objection to publishing it | owner |

## Spec

None: the decision record is the result.

## Open questions

- None.

## Next

- None: merged in PR 4. The owner sets the status to `done`.

## Log

- 2026-11-27: spikes done on Linux and Windows; ADR 0002 drafted.
- 2026-11-30: ADR corrected after acceptance (FTDI timer condition, UI tie at 63, totals 455, 451 and
  427); Android spike on an emulator and a Fairphone 6.
- 2026-12-01: the criteria below are written after the work, not before it. DMX-10 is
  a feature. The first CI run of PR 4 fails on `pr-rules` (title), `licenses` (download error) and
  `guardrails` (label).

## Issue

Closes: DMX-4

## What and why

DMX Studio is built in Rust only, with egui for the desktop, browser and later Android UI. ADR 0002
records the drivers, the options and the choice per concern. The research notes hold the evidence,
with measurements from three spikes on the real hardware. The constitution and `AGENTS.md` carry the
decision into the project rules. Each item has a record in `docs/items/` that holds its research,
choices and criteria and ends in the PR text.

## Acceptance criteria

- [x] Quality attributes, ASRs and concerns are written, and every concern links a research note — verified by: `docs/product/quality-attributes.md`, C-1 to C-13
- [x] Each research note has a complete header with sources and verified packages — verified by: `scripts/check research`
- [x] Each research note has weights agreed before scoring and evidence against its leading option — verified by: owner review
- [x] The concerns marked for a spike have measured results — verified by: DMX-7 (C-1), DMX-9 (C-5), DMX-8 (C-8)
- [x] ADR 0002 records drivers, options, the choice per concern, reversibility, evidence and consequences, and is accepted — verified by: `docs/decisions/0002-choose-the-stack.md`
- [x] The decision is in the project rules — verified by: `CONSTITUTION.md` 1.0.1, `AGENTS.md` sections 7 and 8
- [x] Open work from the decision has items with criteria — verified by: `docs/items/` for DMX-5, DMX-10 and DMX-11

## How it was verified

- [x] `scripts/check all` passes locally (code stages skip: no code yet)
- [x] Manual check: DMX4ALL Mini-USB and Moving Head 1 on Fedora 44 and Windows 11; audio loopback on both; 3D view on both, in Firefox, on an Android emulator and on a Fairphone 6
- Not verified / known gaps:
  - The scores are judged, most of them from documentation; egui and Avalonia tie on the UI.
  - The control surface (C-7) has no spike.
  - egui with docking, many windows and forms is not tested.
  - Engine CPU cost and allocation load are not measured; the ASR-7 budget is open.
  - A hung host that still holds the port is not solved (DMX-11).
  - .NET with a raised Windows timer resolution is not tested.
  - Android: text input, USB host, heat and an activity destroyed by the system are not tested.

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: `AGENTS.md` sections 7 and 8 and the synced constitution copy, for the accepted decision
- Database or API contract change? no
- Rollback: revert; no code depends on the decision
