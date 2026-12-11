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
| 2026-12-11 | Every key can be the blackout key, also one with a meaning in text fields or the system (Ctrl+C, Ctrl+V, Ctrl+Z) | the operator's choice counts more than the key's other use | owner |
| 2026-12-11 | One click on the Blackout button switches blackout off, without a question; a hard blackout asks for confirmation before it goes off. The hard blackout is a venue setting and comes with the venue settings window | blackout off is a normal action; a venue can ask for more | owner |

## Spec

[`specs/003-DMX-16-ui-shell/`](../../specs/003-DMX-16-ui-shell/spec.md), written with
`/speckit-specify` before the code. The criteria below are its input.

## Open questions

- None.

## Next

- Owner: `scripts/setup` vendors the open rule sets, so that sast and canary run in
  `scripts/check all` too; both skip on this machine.
- Owner, T038 on Windows: the US1 check (an own window's title bar; docked, stacked, floating
  and own-window panels and the main window back after a restart), the US2 check with a copy
  of `crates/venue/tests/data/saved-on-linux/papa-kamer` (open and save as through the folder
  dialog, fields at a scaled display, the save question on close), the US3 check (Escape in a
  text field, a dialog and an own window; zone protection question, warning and restart; a
  chosen blackout key after a restart), FR-017 with the network off.
- Owner, guardrails: when `crates/output`, `apps/output` and `apps/supervisor` come, their
  package names match the `--exclude` names in `ARCH_CMD`, or `ARCH_CMD` follows them.
- Then the PR, with the label `test-change`, and the `/quality-review` output from the session
  handover (`docs/handover/DMX-16.md`, not in git) pasted into it.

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
- 2026-12-10: T034 to T037 built: one app at a time (`studio.lock`, `studio.wake`, 4 tests seen
  failing first), "Show frame time" (1 UI test, 3 unit tests). T037: `cargo tree -p ui -p
  studio -e normal` lists no `output`, `safety`, `serial2` or `serialport`; `Controls` changes
  only on the operator's action and no rule in `crates/ui` acts on it. T039 in part:
  `scripts/check all` passes format, lint, test (293 tests), safety (82), architecture,
  complexity, fuzz, build, licences and Vale; complexity found `StudioUi::show` and one
  test over the limit, both split.
- 2026-12-11: owner, on Fedora: the patch list text does not all show. Its columns ran past the
  panel's edge behind a sideways scroll bar shown only on hover; the problems list the same.
  Both fit their panel: the patch list shortens long texts and stacks in a narrow panel, the
  problems list wraps the reason. New test `text_stays_inside_its_panel` (every text, every
  panel, every size and scale), seen failing first; the problems test scrolls to its row.
- 2026-12-11: owner: one set of rules for every panel instead of a test per state. The panel
  wrapper holds the rules; `panel_content.rs` is one sweep of every panel over widths, scales
  and a crowded venue (15 s), replacing its three tests and keeping their rules. Four planted
  faults each fail it. Test change: the PR needs the label `test-change`.
- 2026-12-11: the old faults put back from git (the patch list table, the problems rows, fields
  at egui's width and fields that stop short) each fail the sweep. `/quality-review`: needs
  changes. Fixed: the sweep also checks text that starts past the panel's edge (a planted
  label at x 3022 fails it); a test adds a fixture to a group, saves and reloads (it fails with
  the add path removed); `crates/ui` drops the unused `thiserror`; the PR body names the open
  checks, the sandbox failures and the guardrail change. The rest is under Next.
- 2026-12-11: coverage 94.0 % (`crates/ui` 95.1 %, `apps/studio` 90.8 % without `main.rs`).
  Owner: every key can be the blackout key; one click switches blackout off; the hard
  blackout with a confirmation is a venue setting for the venue settings window. Owner:
  `ARCH_CMD` fails when `cargo tree` fails, and lets only `output` and `supervisor` reach
  `serial2` and `serialport`.
- 2026-12-11: `scripts/check all` from RustRover outside the sandbox: every stage passes, sast
  and canary skip. The check run configurations use `/bin/bash` (Fedora) instead of Git Bash;
  "scripts/check all" sets `LLVM_COV` and `LLVM_PROFDATA` for Fedora's LLVM tools.
- 2026-12-11: owner: `deny.toml` has a `[licenses]` allow list (research.md R-10) and
  `SECURITY_NATIVE_CMD` runs `cargo deny check ... licenses`, so Rust licences are checked.
  `cargo deny check advisories bans sources licenses` passes on this branch; with `MIT` left
  out of the list, 81 crates are rejected.
- 2026-12-11: T038 in part, scripted on Fedora with the release build: FR-019, a second start
  ends with the message and the first keeps running; FR-017, the app starts and runs with only
  `lo` (`unshare --map-current-user --net`).
- 2026-12-11: owner, on Fedora: the layout comes back after a restart (FR-005, SC-001); save as
  and the blackout and zone protection controls work; a second start ends with the message,
  and the running window does not come to the front. FR-006 (monitor off) waits for Windows.
  `.run/run-studio.run.xml` runs `cargo run -p studio --release`.
- 2026-12-11: owner, on Fedora: "Show frame time" shows 165 fps in the title; with the network
  off, a venue opens, takes an edit and saves (FR-017 on Fedora).
- 2026-12-11: owner, on the venue laptop (Fedora): SC-002 (main window with the last venue
  within 2 s), SC-003 (address change and save under 30 s) and SC-005 (panels move, dock and
  resize without stutter, 165 fps in the title) pass. Owner: the file-manager copy
  `crates/venue/tests/data/saved-on-linux/papa-kamer (Copy)` stays in git until the owner
  removes it; no test uses it. A `DMX-?` item in `TODO.md` covers end-to-end UI tests.
- 2026-12-11: FR-019 on GNOME: winit 0.30 ignores `ViewportCommand::Focus` on Wayland
  (`focus_window` is empty), so a second start changed nothing on screen. The wake sends
  `RequestUserAttention` too (`single_instance::bring_forward`), with a unit test seen failing
  against the Focus-only version first.
- 2026-12-11: owner, on Fedora (GNOME, Wayland) with the release build: a second start brings
  the running window to the front, without a notice (FR-019 on Fedora).

## Issue

Closes: DMX-16

## What and why

The desktop host `apps/studio` and the UI crate `crates/ui`: an own window frame, panels that
dock, stack, float and open as own windows, and the layout kept between starts. A venue opens,
its fixtures are edited in the patch list and the fixture properties, and it saves through
`crates/venue`; load problems show in a problems list. The top bar holds blackout and zone
protection, with a blackout key the operator chooses. One app runs at a time: a second start
brings the first to the front. Every panel draws through one wrapper that keeps its content
inside the panel, and one test sweeps every panel over sizes, scales and a crowded venue.
Nothing here reaches the hardware: the UI holds the controls as state for the engine (DMX-15).

## Acceptance criteria

- [ ] Docking, floating windows and forms work on Fedora (Wayland) and Windows — verified by: by
  hand, first task of the item
- [x] At the first start the patch list, the fixture properties and the live controls are open —
  verified by: UI test
- [x] Open windows, their docking and their positions come back after a restart; a missing or
  broken layout file gives the first-start layout — verified by: UI test
- [x] Open, edit and save a venue; load problems are shown — verified by: UI test
- [x] Zone protection off is visible at all times and asks for confirmation — verified by: UI test
- [x] Blackout is one key and one always visible button; the operator chooses the key, Escape by
  default — verified by: UI test
- [ ] The app starts and runs without a network (ASR-8) — verified by: by hand with the network off
- [x] The UI never depends on the output crate — verified by: `ARCH_CMD`

## How it was verified

- [x] `scripts/check all` passes locally, on Fedora outside the agent's sandbox (run from
  RustRover, 2026-12-11): every stage passes, sast and canary skip (rule sets not vendored)
- [ ] Manual check: owner uses the app on Fedora and Windows
- Not verified / known gaps:
  - FR-019 on Fedora, scripted: with the release build running, a second start prints "DMX
    Studio is already running" and ends with exit 0 within 2 ms; the first keeps running. By
    hand (owner, GNOME on Wayland): the running window comes to the front. winit ignores
    `Focus` on Wayland; the attention request of the wake brings it forward.
  - FR-017 on Fedora, scripted: in a network namespace with only `lo`, the release build starts
    and runs 6 s without an error. By hand (owner): with the network off, a venue opens, takes an
    edit and saves.
  - Owner checks of quickstart.md (T038) are open: FR-017 with the network off on Windows;
    the US1, US2 and US3 checks on
    Windows (FR-005 and SC-001 restore there).
  - Coverage: 94.0 % of all lines, and the changed lines against `dev` pass the 80 % gate;
    `crates/ui` 95.1 %; `apps/studio` 90.8 % without `main.rs`, which runs only with a
    window (69.9 % with it).
  - `scripts/check all`: 296 tests and 82 safety tests; security-native, dependencies (no
    advisory, no malicious package), licences (trivy, HIGH and CRITICAL), config,
    quality-canary (6 planted cases caught) and hooks (248 cases) pass. sast and canary skip
    until `scripts/setup` vendors their rule sets.
  - Dragging a tab is proven by the owner's T007 check on Fedora and Windows; the UI test moves
    tabs through egui_dock's calls, not by drag.
  - The panel sweep draws two states, no venue and a crowded venue with every fixture selected;
    a panel's view with a venue and no selection is covered by the other UI tests only.
  - The hard blackout, which asks for confirmation before blackout goes off, is a venue setting
    and is not built: it comes with the venue settings window (owner, 2026-12-11). Until then
    one click on the Blackout button switches blackout off.
  - Every key can be the blackout key, also Ctrl+C, Ctrl+V or Ctrl+Z; chosen as the blackout
    key, such a key does not work in text fields (owner, 2026-12-11).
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

- Touches guardrail files (.guardrails)? yes: `project.config` `ARCH_CMD`, the owner's
  changes of 2026-12-08 and 2026-12-11 (FR-018). It fails when `ui` or `studio` depends on
  `output` or `safety`, when a package other than `output` and `supervisor` depends on
  `serial2` or `serialport`, and when `cargo tree` itself fails (`pipefail`; the earlier line
  passed then). Checked passing on this branch, failing on a planted dependency and failing on
  a `cargo tree` error. Until `output` and `supervisor` exist, cargo warns that the excluded
  packages are not found.
- Database or API contract change? no
- Rollback: revert
