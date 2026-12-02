# DMX-16: Desktop UI: windows, fixtures and live control

## Goal

The operator starts the app, opens a venue, selects lights and controls them on the simulator.

## Scope

- In: `crates/ui`, `apps/studio`: own window frame, docking, patch list, live controls, blackout, output view.
- Out: 3D view, browser client, UI levels.

## Research

- [UI](../research/stack-ui.md): C-4 to C-6, spike DMX-9.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|

## Spec

`specs/<nnn>-ui-shell/`, written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- Layout: which panels are open at first start?
- Docking and many windows are untested with egui; this item tests them first and reports before the rest.

## Next

- The docking, windows and forms test can start after DMX-5, on Windows and Fedora. The rest waits for DMX-15.

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.

## Issue

Closes: DMX-16

## What and why

## Acceptance criteria

- [ ] Docking, floating windows and forms work on Fedora (Wayland) and Windows — verified by: by hand, first task of the item
- [ ] Open, edit and save a venue — verified by: UI test
- [ ] Select fixtures and groups and change every role; the output view shows it — verified by: UI test
- [ ] Zone protection off is visible at all times and asks for confirmation — verified by: UI test
- [ ] Blackout is one key and one always visible button — verified by: UI test
- [ ] A blocked value shows its reason — verified by: UI test
- [ ] Show mode disables setup — verified by: UI test
- [ ] The app starts and runs without a network (ASR-8) — verified by: by hand with the network off
- [ ] The UI depends on the engine, never on the output crate — verified by: `ARCH_CMD`

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: owner uses the app on Fedora and Windows
- Not verified / known gaps:

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
