# DMX-16: Desktop UI shell: windows, docking and the venue

## Goal

The operator starts the app, finds the panels where they were last time, opens a venue, edits its
fixtures and saves it. Live control on the simulator follows in its own item after the engine
(DMX-15).

## Scope

- In: `crates/ui`, `apps/studio`: own window frame, docking and floating windows, the layout kept
  between starts, the patch list, the fixture properties, a live controls panel without output,
  a blackout key and button, open, edit and save a venue through `crates/venue`.
- Out: live control on the simulator, the output view, blocked-value reasons and show mode (the
  `TODO.md` item "Desktop UI: live control on the simulator", after DMX-15); 3D view (DMX-17);
  browser client; UI levels.

## Research

- [UI](../research/stack-ui.md): C-4 to C-6, spike DMX-9.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-08 | This round builds the shell and venue editing as real code, without a docking spike first | docking and windows are tested as the first task of the shell | owner |
| 2026-12-08 | At the first start the patch list, the fixture properties and the live controls are open | the panels for setting up and trying a venue | owner |
| 2026-12-08 | The app restores the open windows, their docking and their positions from the last run, as a code editor does | the operator arranges the screen once | owner |
| 2026-12-08 | Floating panels also open as separate system windows, for a second monitor | the venue laptop can drive a second screen | owner |
| 2026-12-08 | A second start brings the running app to the front; one app runs at a time | never a second engine or output process | owner |
| 2026-12-08 | The item is split: live control, the output view, blocked-value reasons and show mode move to their own item after DMX-15 | the shell and venue editing can merge before the engine exists | owner |
| 2026-12-10 | The blackout key works in every state of the app, also while a dialog is open; the blackout button behind a dialog's backdrop stays as it is | blackout is a safety action and the key is the way that always works | owner |
| 2026-12-10 | The blackout key choice and the zone protection switch sit in the View menu and the top bar until the venue and program settings windows exist, then move there | the settings windows are later work | owner |
| 2026-12-10 | The panel layout is good for the basic panels; wireframes for the full layout (3D view, warnings) are their own item | the 3D view will take much of the screen | owner |

## Spec

[`specs/003-DMX-16-ui-shell/`](../../specs/003-DMX-16-ui-shell/spec.md), written with
`/speckit-specify` before the code. The criteria below are its input.

## Open questions

- None.

## Next

- `/speckit-implement` continues with T034 (Polish). US3 passes on Fedora (2026-12-10).
- Owner, on Windows: the US3 check: Escape in a text field, a dialog and an own window; zone
  protection question, warning and restart; a chosen blackout key after a restart.
- Owner, on Windows: the US2 check with `cargo run -p studio` and a copy of
  `crates/venue/tests/data/saved-on-linux/papa-kamer`: open and save as through the folder
  dialog (no freeze), fields inside the fixture properties at a scaled display, the save
  question on close.
- Owner, on Windows: the US1 check with `cargo run -p studio`: an own window's title bar, and
  docked, stacked, floating and own-window panels and the main window back after a restart, own
  windows at their stored position (Wayland places them itself).
- Owner, open: the Rust licence check in `deny.toml` and `SECURITY_NATIVE_CMD` (draft in
  `specs/003-DMX-16-ui-shell/research.md` R-10).

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-08: criteria reviewed by the owner: shell and venue first, first-start panels, layout
  kept between starts; live control and the output view split off to their own item.
- 2026-12-08: spec written; owner: separate system windows in this item, one app at a time.
- 2026-12-08: plan written: egui, eframe and egui_kittest 0.38.0, egui_dock 0.23.0, rfd 0.18.0,
  verified and built together on Fedora; window and docking check first.
- 2026-12-08: owner: the blackout key is a setting, default Escape (FR-020); `ARCH_CMD` covers
  the UI crates. The trivy licence check does not scan `Cargo.lock`; `cargo deny` passes the
  planned crates with a draft allow list.
- 2026-12-08: tasks written: 40 tasks; `anyhow` added to the plan for the binary.
- 2026-12-09: `/speckit-analyze`: 10 findings fixed in spec, plan, data model, contract and tasks
  (problems list on every open, new venue asks to save, last venue opened by `StudioUi`, test
  access to the dock, single-instance tests inside the program crate).
- 2026-12-09: T001 to T006 and T008 to T010 built: `crates/ui` and `apps/studio`, own title bar,
  dock with placeholder panels, own windows, settings folder, test harness; serde 1.0.230 in the
  lock file (1.0.229 is yanked). Waits for the owner's window check (T007).
- 2026-12-09: T007 on Fedora (Wayland), owner: pass. Title bar move, edge and corner resize,
  minimise, maximise and restore, close, double-click and half-screen snapping work; docking
  splits, stacks, floats, docks back and moves dividers; an own window opens, and closing it docks
  the panel back; no flicker. Windows open. Owner: a light mode later, as its own item.
- 2026-12-10: T007 on Windows 11, owner: pass, the same as on Fedora. Every title bar action,
  edge and corner resize, snapping, docking, floating and the own window on the second monitor
  work; no flicker. The settings folder test failed on Windows (a path without a drive letter is
  relative there) and uses a folder that is absolute on the host. Owner: the icons (own window,
  taskbar and others) later, as their own item.
- 2026-12-10: T011 to T017 built (US1): `layout.json` with its own dock tree (egui_dock's serde
  form has fields a file can set out of range), read with the 1 MiB limit, written on close and
  after an own-window change through a temporary file and a rename; View menu; 240 × 160 kept per
  panel; own windows restored with size and position; the notice line. The two venue cases of
  T012 move to T019. A missing layout at a first start also shows the notice (FR-006).
- 2026-12-10: US1 on Fedora, owner: restore, View menu, minimum size and the broken-file notice
  work. Fixed after the check: eframe's main-window file was never written (`persistence_path`
  is the file, not the folder), and own windows draw the app's title bar instead of the
  system's. On Wayland an own window opens where the system places it, not at its stored place.
- 2026-12-10: T018 and T020 built: `Session` (open, new, edit, save, load problems, backup
  notice), 9 unit tests, seen failing against a stub first.
- 2026-12-10: T019 and T021 to T025 built (US2): patch list, fixture properties, problems list,
  File menu, save question, new venue name, last venue at start; 11 UI tests, seen failing
  before the panels existed.
- 2026-12-10: US2 on Fedora, owner: works; the folder dialog froze the app, and the profile list
  and fields of the fixture properties did not fit the panel. Fixed: the dialog on a thread of
  its own; profile list in the grid, fields as wide as the panel, problem rows on one line. A UI
  test over every panel at three window sizes keeps controls at one row and fields at full
  width. Second check: the fields ran past the panel's edge; fixed (egui_dock's scroll area
  off, rows instead of a grid, long profile names cut), and the test also runs at 1.5 and 2
  pixels per point and fails on a field past the edge.
- 2026-12-10: US2 on Fedora, owner, third run: fields fit their panel, the folder dialog does not
  freeze the app.
- 2026-12-10: T026 to T033 built (US3): top bar with blackout and zone protection, the blackout
  key in every window, its choice in `settings.json`, the live controls; 9 UI tests and 5 unit
  tests, seen failing first. The tests found a floating panel covering the top bar; floating
  panels stay inside the dock area.
- 2026-12-10: US3 on Fedora, owner: pass. The blackout key from a text field, a dialog and an own
  window; F2 and Ctrl+B as the key, also after a restart; the zone protection warning, and on
  again after a restart. Owner choices: the key works in every state; the places of the key
  choice and the switch are temporary; layout wireframes as their own item.

## Issue

Closes: DMX-16

## What and why

## Acceptance criteria

- [ ] Docking, floating windows and forms work on Fedora (Wayland) and Windows — verified by: by
  hand, first task of the item
- [ ] At the first start the patch list, the fixture properties and the live controls are open —
  verified by: UI test
- [ ] Open windows, their docking and their positions come back after a restart; a missing or
  broken layout file gives the first-start layout — verified by: UI test
- [ ] Open, edit and save a venue; load problems are shown — verified by: UI test
- [ ] Zone protection off is visible at all times and asks for confirmation — verified by: UI test
- [ ] Blackout is one key and one always visible button; the operator chooses the key, Escape by
  default — verified by: UI test
- [ ] The app starts and runs without a network (ASR-8) — verified by: by hand with the network off
- [ ] The UI never depends on the output crate — verified by: `ARCH_CMD`

## How it was verified

- [ ] `scripts/check all` passes locally
- [ ] Manual check: owner uses the app on Fedora and Windows
- Not verified / known gaps:
  - The blackout key choice (View menu) and the zone protection switch (top bar) are in their
    places until the venue and program settings windows exist (owner, 2026-12-10).
  - While a dialog is open, its backdrop blocks a click on the blackout button; the blackout key
    works in every state (owner's choice, 2026-12-10).
  - An own window that the operator moves over the top bar covers it; the own window takes the
    blackout key.
  - The layout fits the basic panels; the full layout with the 3D view and the way warnings
    show waits for wireframes (`DMX-?` in `TODO.md`).
  - The look (light mode, title bars, own windows) is its own item (`DMX-?` in `TODO.md`).

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? no
- Database or API contract change? no
- Rollback: revert
