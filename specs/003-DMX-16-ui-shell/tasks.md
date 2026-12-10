---

description: "Tasks for DMX-16, desktop UI shell"
---

# Tasks: Desktop UI shell

**Input**: Design documents from `specs/003-DMX-16-ui-shell/`
**Issue**: DMX-16 (`docs/items/DMX-16.md`)

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/ui-crate.md](contracts/ui-crate.md),
[quickstart.md](quickstart.md)

**Tests**: requested. The spec's Proof table names a test for every requirement that a test can
prove; a test is written first and seen failing before its implementation (constitution III).
Tests whose name contains `safety` are the ones `scripts/check safety` counts. UI tests run
headless through egui_kittest (research R-9) and use `tempfile` folders, never the real settings
folder.

**Organization**: grouped by user story; paths are under `crates/ui/` and `apps/studio/`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story from spec.md (US1 to US3)

---

## Phase 1: Setup

**Purpose**: the two new workspace members and their dependencies

- [X] T001 Add `"apps/*"` to `members` in `Cargo.toml`; create `crates/ui/Cargo.toml` (workspace package fields and lints; `egui =0.38.0`, `egui_dock =0.23.0` with feature `serde`, `venue` by path, `serde`, `serde_json`, `thiserror` at the DMX-12 versions; dev: `egui_kittest =0.38.0`, `tempfile`) and `apps/studio/Cargo.toml` (`ui` by path, `eframe =0.38.0` with `default-features = false` and the features of research R-2, `rfd =0.18.0`, `anyhow 1.0.105`); run `scripts/verify-package crates <name> <version>` for each new crate (and `anyhow`, new to the workspace) and record the output in the handover
- [X] T002 Declare the modules of the plan's structure in `crates/ui/src/lib.rs` (`controls`, `session`, `layout`, `settings`, `dock`, `own_windows`, `shell`, `panels`) and `apps/studio/src/main.rs` (`settings_dir`, `single_instance`, `dialogs`), each an empty file, so `cargo build --locked` passes; commit the updated `Cargo.lock`
- [X] T003 Run `scripts/check fast` (formats, clippy, `ARCH_CMD` now that `ui` and `studio` exist) and `cargo deny check advisories bans sources`; list any duplicate-version warnings from `bans` in the handover

---

## Phase 2: Foundational

**Purpose**: the window and docking check of ADR 0002, then the types every story uses

**⚠️ CRITICAL**: no user story work starts before this phase is done; a failure of T007 stops the
item and reopens C-4

- [X] T004 [P] Implement `Panel` (names and first-start places of data-model.md "Panel") and an empty `TabViewer` that shows each panel's name in `crates/ui/src/dock.rs`
- [X] T005 [P] Implement the own title bar in `crates/ui/src/shell/title_bar.rs`: drag to move (`ViewportCommand::StartDrag`), double click to maximise and restore, minimise, maximise and restore, close (routed through `StudioUi::may_close`), resize at every edge and corner (`ViewportCommand::BeginResize`); every button with an accessible name (FR-001)
- [X] T006 Implement `StudioUi::new` and `StudioUi::show` in `crates/ui/src/lib.rs` with the title bar, an empty top bar and an egui_dock `DockArea` over the four placeholder panels; "Move to own window" in the tab menu and the own-window loop of research R-3 in `crates/ui/src/own_windows.rs`; `apps/studio/src/main.rs` starts eframe with glow, `with_decorations(false)` and minimum inner size 640 × 400 (contracts/ui-crate.md "apps/studio")
- [X] T007 Window and docking check, by the owner on Fedora (Wayland) and Windows, with `cargo run -p studio`: the quickstart rows FR-001 and FR-002, FR-003 (dock, tab, float, own window on the second monitor, title bar actions, edge resize, Windows snapping). Record the result per system in the handover and `docs/items/DMX-16.md`
- [X] T008 [P] Implement `Controls` (data-model.md "Controls": `blackout` false, `zone_protection` true at every start) in `crates/ui/src/controls.rs`
- [X] T009 [P] Implement the settings folder per system (contracts/ui-crate.md "Settings folder"; `APPDATA`, `XDG_CONFIG_HOME`, `HOME`) with unit tests over each environment case in `apps/studio/src/settings_dir.rs`
- [X] T010 Create the shared test harness in `crates/ui/tests/common/mod.rs`: a `StudioUi` inside an `egui_kittest::Harness`, a fake `Dialogs` that returns queued folders, and a copy of `crates/venue/tests/data/saved-on-linux/papa-kamer` in a `tempfile` folder

**Checkpoint**: the shell runs on both systems; stories can start

---

## Phase 3: User Story 1 - Arrange the workspace once (Priority: P1) 🎯 MVP

**Goal**: first-start layout, docking, own windows, and the same arrangement after a restart

**Independent Test**: start without a stored layout, check the first-start panels, move and dock
panels, restart, and compare

### Tests for User Story 1

- [X] T011 [P] [US1] Unit tests in `crates/ui/src/layout.rs` (FR-006): a missing file, a file that is not JSON, a file over 1 MiB, `format_version` 2, and an unknown field each give the first-start layout and one notice; an unknown panel name is dropped and the rest comes back; an own window whose monitor is unknown moves onto the main window
- [X] T012 [P] [US1] UI tests in `crates/ui/tests/layout.rs`: `first_start_opens_patch_list_properties_and_live_controls` (FR-004; the two venue cases moved to T019, they need the session of T020); `layout_round_trip` with docked, stacked, floating and own-window panels, through `layout_bytes` and a new `StudioUi` (FR-005); `closed_panel_comes_back_from_the_view_menu` for each panel (FR-007); `dock_stack_float_and_dock_again` through `StudioUi::dock_mut` (contracts/ui-crate.md; FR-002); `panels_keep_their_minimum_size` at 640 × 400

### Implementation for User Story 1

- [X] T013 [US1] Implement `layout.json` (data-model.md "Layout", "OwnWindow"): read with the 1 MiB limit and strict parsing, panels by name, unknown names dropped, any failure the first-start layout with a notice; `layout_bytes` in `crates/ui/src/layout.rs`
- [X] T014 [US1] Implement the first-start layout (data-model.md "Panel" places), the 240 × 160 minimum size of every panel, and the View menu that opens a closed panel in its first-start place in `crates/ui/src/dock.rs` and `crates/ui/src/shell/menu.rs`
- [X] T015 [US1] Store own windows with size and position, restore them, and apply the placement rule of research R-4 in `crates/ui/src/own_windows.rs`; closing an own window docks its panel back
- [X] T016 [US1] In `apps/studio/src/main.rs`: read `layout.json` from the settings folder, set `persist_window` and `persistence_path` (research R-2), and write `layout.json` on close and after a panel moves into or out of an own window, through a temporary file and a rename
- [X] T017 [US1] Show notices (layout reset, last venue missing, backup made) once, in a line under the top bar, in `crates/ui/src/lib.rs`

**Checkpoint**: US1 works on its own: the owner arranges panels, restarts, and finds them again

---

## Phase 4: User Story 2 - Open, edit and save a venue (Priority: P1)

**Goal**: the session over `crates/venue`: open, new, edit, save, save as, problems, changed mark

**Independent Test**: open a venue, change a fixture's address and name, save, open it again and
compare; open a venue with a broken file and read the problems

### Tests for User Story 2

- [ ] T018 [P] [US2] Unit tests in `crates/ui/src/session.rs` (data-model.md "Session" state changes): open sets `parts` and clears `changed`; a `Refused` open keeps the earlier venue; every edit rebuilds the venue and sets `changed`; `load_problems` keeps file problems after an edit; save reloads and clears `changed`; a failed save keeps `changed` and names the step and folder; a new `<name>.backup-<seconds>` sibling after a save gives a notice; a new venue has the 8 m × 6 m × 3 m room and no zones
- [ ] T019 [P] [US2] UI tests in `crates/ui/tests/venue_editing.rs`: `first_start_with_a_venue_with_problems_opens_the_problems_list` and `opening_a_venue_with_problems_opens_the_problems_list` with that panel closed first (FR-004, US2 scenario 6; moved from T012); `open_create_save_and_save_as` through the fake `Dialogs`, and the last venue reopens in a new `StudioUi` (FR-008); `patch_list_shows_every_fixture_and_marks_no_output` (FR-009); `edit_each_field_then_save_and_reload` over every field of data-model.md "Fixture edits", plus add and remove a fixture and change a group (FR-010); `letters_in_an_address_show_a_field_error`; `problems_list_and_selecting_a_problem_selects_its_fixture` with a venue whose `fixtures.json` is damaged (FR-011); `close_open_another_and_new_ask_save_discard_or_cancel` (FR-012); `failed_save_keeps_changes`, saving as into a folder whose parent is a regular file (fails for every user; a read-only folder still writes when the tests run as root)

### Implementation for User Story 2

- [ ] T020 [US2] Implement `Session` (data-model.md "Session": open, new, edit, save, save as, load problems, backup notice, field errors) in `crates/ui/src/session.rs`
- [ ] T021 [P] [US2] Implement the patch list (name, profile, address, groups, no-output mark; click and Ctrl-click select) in `crates/ui/src/panels/patch_list.rs`
- [ ] T022 [P] [US2] Implement the fixture properties (every field of data-model.md "Fixture edits", group check boxes, add and remove fixture; problems next to their field) in `crates/ui/src/panels/fixture_properties.rs`
- [ ] T023 [P] [US2] Implement the problems list (level, reason, item; selecting a fixture problem selects the fixture) in `crates/ui/src/panels/problems.rs`
- [ ] T024 [US2] Implement the File menu (new, open, save, save as) and the save, discard or cancel question for close and open in `crates/ui/src/shell/menu.rs` and `crates/ui/src/shell/ask.rs`; `may_close` in `crates/ui/src/lib.rs`; the changed mark in the title bar
- [ ] T025 [US2] Reopen the last venue of the layout in `StudioUi::new`, with a notice naming the folder when it is missing or refused (FR-008, edge case), in `crates/ui/src/lib.rs`; implement `Dialogs` with `rfd::FileDialog::pick_folder` in `apps/studio/src/dialogs.rs`

**Checkpoint**: US1 and US2 work; a venue is edited without touching JSON by hand

---

## Phase 5: User Story 3 - Blackout and zone protection always in sight (Priority: P2)

**Goal**: the top bar with blackout and zone protection, the blackout key and its setting, the
live controls panel

**Independent Test**: close, move and float every panel; the blackout button and the zone
protection state stay visible; the blackout key works with focus in a text field

### Tests for User Story 3

- [ ] T026 [P] [US3] UI tests in `crates/ui/tests/safety_controls.rs` (FR-014, SC-004): `safety_blackout_button_visible_in_every_arrangement` (every panel closed, each panel alone, floating, in an own window, and the window at 640 × 400); `safety_blackout_key_from_every_panel_and_a_text_field`; `safety_blackout_key_only_switches_on`
- [ ] T027 [P] [US3] UI tests in `crates/ui/tests/safety_controls.rs` (FR-015): `safety_zone_protection_on_at_every_start` (also after a `StudioUi` whose protection was off); `safety_zone_protection_off_asks_confirmation` (no changes it); `safety_zone_protection_warning_visible_while_off` in every arrangement of T026
- [ ] T028 [P] [US3] Tests for FR-020: UI tests `safety_chosen_blackout_key_works` and `safety_typing_key_is_refused_as_blackout_key` in `crates/ui/tests/safety_controls.rs`; unit tests in `crates/ui/src/settings.rs`: a missing file, a broken file, a file over 64 KiB, `format_version` 2 and a stored typing key each give Escape (`safety_broken_settings_give_escape`)
- [ ] T029 [P] [US3] UI test `live_controls_show_the_selection` in `crates/ui/tests/safety_controls.rs` (FR-013): the panel lists the selected fixtures and has no control that changes a value

### Implementation for User Story 3

- [ ] T030 [US3] Implement `settings.json` (data-model.md "Settings": blackout key, typing-key rule, size limit, strict parsing, defaults) and `take_settings_bytes` in `crates/ui/src/settings.rs`; `apps/studio/src/main.rs` reads it at start and writes it through a temporary file and a rename
- [ ] T031 [US3] Implement the top bar in `crates/ui/src/shell/top_bar.rs`: the blackout button (on and off) and state, the zone protection switch with the confirmation in `crates/ui/src/shell/ask.rs`, and the warning while it is off; drawn outside the dock so no arrangement hides it (FR-014, FR-015)
- [ ] T032 [US3] Take the blackout key at the start of `StudioUi::show`, before any panel or own window, with `consume_key` (research R-7); "Blackout key…" in the View menu captures the next key press and refuses typing keys (FR-020)
- [ ] T033 [P] [US3] Implement the live controls panel (the selected fixtures with name and address; a line that live control follows with the engine, DMX-15) in `crates/ui/src/panels/live_controls.rs`

**Checkpoint**: all three stories work; `scripts/check safety` lists and passes the `safety` tests

---

## Phase 6: Polish & Cross-Cutting

**Purpose**: one app at a time, frame time, manual checks, and the definition of done

- [ ] T034 [P] Tests for FR-019 as unit tests in `apps/studio/src/single_instance.rs` (a program crate has no library for a `tests/` file to use), in a `tempfile` settings folder: a second claim in the same settings folder fails while the first holds it, writes `studio.wake`, and the watcher of the first sees the new time stamp; a claim after the first is dropped succeeds
- [ ] T035 Implement the single-instance claim and the wake watcher (research R-5) in `apps/studio/src/single_instance.rs`; the second start prints "DMX Studio is already running" and exits with code 0; the first sends `ViewportCommand::Focus`
- [ ] T036 [P] Add "Show frame time" to the View menu, shown in the title bar (SC-005), in `crates/ui/src/shell/menu.rs` and `crates/ui/src/shell/title_bar.rs`
- [ ] T037 Review for FR-016 and FR-018: no rule in `crates/ui` acts on `Controls`; `cargo tree -p ui -p studio -e normal` lists no `output`, `safety`, `serial2` or `serialport`; record both in the handover
- [ ] T038 Manual checks of quickstart.md by the owner on Fedora (Wayland) and Windows: FR-001, FR-003, FR-005 and SC-001, FR-006 with the second monitor off, FR-017 with the network off, FR-019, SC-002, SC-003 and SC-005 on the venue laptop; results in the handover and `docs/items/DMX-16.md`
- [ ] T039 Run `scripts/check all` and `scripts/check safety`; coverage of `crates/ui` and `apps/studio` at least 80 % (code that only runs with a window, such as `main.rs`, is listed in the handover)
- [ ] T040 Update `docs/items/DMX-16.md` (Next, Log, How it was verified) and record every departure from the plan in plan.md "Departures during build"; write the handover (`/handover`) and run `/quality-review`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none
- **Foundational (Phase 2)**: after Setup; T007 is a gate: a failure stops the item
- **US1 (Phase 3)**: after Foundational
- **US2 (Phase 4)**: after Foundational; uses the dock of T006, not the layout file of US1
- **US3 (Phase 5)**: after Foundational; T026 uses own windows (T015) for one arrangement, so
  that case waits for US1
- **Polish (Phase 6)**: after the stories it checks; T034 and T035 only need Setup

### Within Each User Story

- Tests first, seen failing, then the implementation
- `Session` (T020) before the panels and menus that use it (T021 to T025)
- `settings.rs` (T030) before the key capture (T032)

### Parallel Opportunities

- T004, T005, T008 and T009 in Phase 2
- The tests of a story ([P]) together
- T021, T022 and T023 once T020 is done
- T033 next to T030 to T032; T034 and T036 at any time after Setup

---

## Parallel Example: User Story 2

```bash
# After T020 (Session):
Task: "Implement the patch list in crates/ui/src/panels/patch_list.rs"
Task: "Implement the fixture properties in crates/ui/src/panels/fixture_properties.rs"
Task: "Implement the problems list in crates/ui/src/panels/problems.rs"
```

---

## Implementation Strategy

### MVP First

1. Setup and Foundational, with the owner's window and docking check (T007)
2. US1: the workspace comes back after a restart
3. Stop and check on both systems

### Incremental Delivery

1. US1: arranging the workspace
2. US2: venue editing (the reason the venue model gets a screen)
3. US3: blackout and zone protection in sight, the key setting
4. Polish: one app at a time, manual checks, `scripts/check all`

## Notes

- ai-assist: the agent writes in the working tree; the owner reviews and commits, and every
  commit updates "Next" in `docs/items/DMX-16.md` (AGENTS.md section 7).
- A test that must change after it passed is named in the handover (label `test-change`).
