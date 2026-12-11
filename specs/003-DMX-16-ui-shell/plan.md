# Implementation Plan: Desktop UI shell

**Branch**: `feat/DMX-16-ui-shell` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md) | **Issue**: DMX-16 (`docs/items/DMX-16.md`)

**Input**: Feature specification from `specs/003-DMX-16-ui-shell/spec.md`

## Summary

A new library crate `crates/ui` holds the workspace: the app's own title bar, a top bar with
blackout and zone protection, the dock (egui_dock) with the patch list, fixture properties, live
controls and problems panels, panels in separate system windows (egui viewports), the stored
layout, and the session that opens, edits and saves a venue through `crates/venue`. A new binary
`apps/studio` starts it with eframe and glow, allows one running app at a time, and gives the
system folder dialog. Docking, windows and the title bar are checked on Fedora and Windows as the
first task, before the panels are built (ADR 0002).

## Technical Context *(from the stack decision, not chosen here; dev-standard preset)*

**Stack decision**: `docs/decisions/0002-choose-the-stack.md` (status: accepted)
**Language/Version**: Rust, edition 2024, toolchain from `rust-toolchain.toml` (1.100.0)
**Primary Dependencies**: egui and eframe with glow, egui_dock for docking (ADR 0002, C-4);
`venue` (DMX-12) for the model and storage
**Storage**: venue folders through `crates/venue`; `layout.json` and eframe's window file in the
user's settings folder ([research.md](research.md) R-4)
**Testing**: `cargo test --all-targets --locked` (`TEST_CMD`); UI tests headless with egui_kittest
(R-9); `scripts/check safety` for the tests named `safety`; coverage 80 % changed and total
**Target Platform**: host on Windows (venue laptop) and Fedora Linux (Wayland, development)
**Performance Goals / Constraints**: SC-002 main window within 2 s; SC-005 60 fps or the monitor
rate with 10 panels; a venue rebuild after each edit stays under 1 ms for a 200-fixture venue
(DMX-12 estimate)

**New dependencies for this feature** (`scripts/verify-package crates <name>`, 2026-12-08; the
UI crates resolve together with one `egui` and build on Fedora in a scratch project):

| Crate | Version | Kind | Where | Why | Licence |
|---|---|---|---|---|---|
| `egui` | =0.38.0 | normal | `crates/ui` | the UI toolkit (ADR 0002) | MIT OR Apache-2.0 |
| `egui_dock` (feature `serde`) | =0.23.0 | normal | `crates/ui` | docking, tabs, floating; stored layout (R-3, R-4) | MIT |
| `eframe` (no default features; `glow`, `wayland`, `x11`, `default_fonts`, `accesskit`, `clipboard`, `persistence`) | =0.38.0 | normal | `apps/studio` | window, glow renderer, main window kept between starts (R-2) | MIT OR Apache-2.0 |
| `rfd` | =0.18.0 | normal | `apps/studio` | the system folder dialog (R-6) | MIT |
| `anyhow` | 1.0.105 | normal | `apps/studio` | error context in the binary (AGENTS.md section 7: libraries `thiserror`, binaries `anyhow`) | MIT OR Apache-2.0 |
| `egui_kittest` | =0.38.0 | dev | `crates/ui` | headless UI tests (R-9) | MIT OR Apache-2.0 |

Existing workspace crates reused: `serde`, `serde_json` (DMX-12 versions);
`tempfile` as a dev dependency. Transitive: about 380 crates (winit, glutin, accesskit, zbus on
Linux); licences in R-10: they pass `cargo deny check licenses` with the draft allow list.

**Needs a new decision record?** No: egui, eframe with glow and egui_dock are ADR 0002's choice;
rfd and the settings folder are recorded in research.md. A failure of task 1 (docking or windows)
reopens C-4 in a new record.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Spec before code | spec with a Proof row per FR and SC, issue DMX-16, plan before code | pass |
| II. Humans decide | ai-assist: the owner commits; guardrail changes (`ARCH_CMD`, Rust licences) are the owner's | pass |
| III. Proven | UI tests for FR-002 to FR-016 headless; title bar, own windows, network-off, start time and frame rate as named manual checks on both systems | pass |
| IV. Secure by default | typed values parsed, then checked by the venue model; `layout.json` size-limited and strictly parsed; folder writes only through `venue::save` | pass |
| V. Transparent AI use | no watermarks | pass |
| VI. Small and simple | one library crate, one binary, six crates.io dependencies, no engine crate for two flags (R-8), no socket for the single instance (R-5) | pass |
| VII. Physical safety | the UI holds blackout and zone protection as state only; no safety rule in the UI (FR-016); no path to the output (FR-018); the safety tests cover visibility and the confirmation; the owner reviews every line | pass |
| VIII. Control surface | no API, no listening socket (R-5) | not applicable |

Re-check after Phase 1: unchanged, pass. With the default blackout key, Escape never closes a
dialog in this app; dialogs close with their buttons (R-7).

## Guardrails & Security Check *(dev-standard preset)*

- [x] No change to guardrail files by the agent. Owner changes:
  - done 2026-12-08: `project.config` `ARCH_CMD` also fails when `ui` or `studio` depends on
    `output`, `safety`, `serial2` or `serialport` (FR-018);
  - done 2026-12-11: `ARCH_CMD` fails when `cargo tree` fails (`pipefail`), and lets only the
    packages `output` and `supervisor` depend on `serial2` or `serialport`;
  - open: Rust licences are not checked. `scripts/check licenses` (trivy) does not scan a
    `Cargo.lock`, and `deny.toml` has no `[licenses]` section. Draft section and the
    `SECURITY_NATIVE_CMD` change in [research.md](research.md) R-10; the planned crates pass it.
- [x] Every input from the Security & Data section has a validation step: typed fields parse
  first (data-model.md "Fixture edits"), then `Venue::build` checks them; venue folders through
  `venue::load` with its limits; `layout.json` (1 MiB) and `settings.json` (64 KiB) with size
  limits and strict parsing, any failure their defaults; a chosen blackout key is checked against
  the typing keys (FR-020)
- [x] Every dangerous operation has a guard and a test: venue writes only through `venue::save`
  (its tests, plus a UI test for a read-only folder); `layout.json` written through a temporary
  file and a rename; no hardware path (FR-018)
- [x] No secret or personal data: test venues are the folders in `crates/venue/tests/data`; tests
  write into `tempfile` folders, never into the real settings folder
- [x] `scripts/check all` is part of the verification steps ([quickstart.md](quickstart.md))

## Project Structure

### Documentation (this feature)

```text
specs/003-DMX-16-ui-shell/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/ui-crate.md
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml               # members gain "apps/*"
crates/ui/
├── Cargo.toml
├── src/
│   ├── lib.rs           # StudioUi, Dialogs, FolderPurpose (contracts/ui-crate.md)
│   ├── controls.rs      # Controls: blackout, zone protection (R-8)
│   ├── session.rs       # Session: open, new, edit, save, changed mark, selection, load problems
│   ├── layout.rs        # layout.json: read with limit, write, first-start layout, unknown panels
│   ├── settings.rs      # settings.json: the blackout key, its typing-key rule (FR-020)
│   ├── dock.rs          # Panel, the egui_dock TabViewer, the panel menu
│   ├── own_windows.rs   # panels in separate system windows (R-3), placement rule (R-4)
│   ├── shell/
│   │   ├── title_bar.rs # own title bar: drag, minimise, maximise, close, edge resize (FR-001)
│   │   ├── top_bar.rs   # blackout button, zone protection switch and warning (FR-014, FR-015)
│   │   ├── menu.rs      # File (new, open, save, save as), View (panels, frame time, blackout key)
│   │   └── ask.rs       # save, discard or cancel; zone protection confirmation; key capture
│   └── panels/
│       ├── patch_list.rs
│       ├── fixture_properties.rs
│       ├── live_controls.rs
│       └── problems.rs
└── tests/
    ├── common/mod.rs    # harness with a fake Dialogs and a copied test venue
    ├── layout.rs        # FR-004 to FR-007
    ├── venue_editing.rs # FR-008 to FR-012
    └── safety_controls.rs  # FR-014, FR-015, FR-020 (test names contain `safety`), FR-013
apps/studio/
├── Cargo.toml
├── src/
│   ├── main.rs          # eframe start (contracts/ui-crate.md "apps/studio")
│   ├── settings_dir.rs  # the settings folder per system (R-4)
│   ├── single_instance.rs  # studio.lock and studio.wake (R-5), with its tests (FR-019)
│   └── dialogs.rs       # Dialogs through rfd (R-6)
```

"Own window" in this plan and the tasks is the spec's separate system window (FR-003).

**Structure Decision**: `crates/ui` and `apps/studio`, as AGENTS.md section 8 names them. The
crate holds everything testable without a window; the binary holds only what needs the system
(window, dialogs, lock). `crates/ui` does not depend on eframe, so the web client (C-6) can reuse
it later.

### Order of the build

1. **Window and docking check** (ADR 0002 risk): `apps/studio` with the title bar, the dock with
   four placeholder panels, floating and own windows, and layout restore. The owner runs it on
   Fedora (Wayland) and Windows. A failure stops the item and reopens C-4.
2. Layout file, first-start layout, panel menu (US1).
3. Session, patch list, fixture properties, problems, file menu, save question (US2).
4. Top bar with blackout and zone protection, the blackout key and its setting, live controls
   panel (US3).
5. Single instance, frame time display, manual checks, `scripts/check all`.

## Complexity Tracking

No violations.

## Departures during build *(dev-standard preset)*

- **`StudioUi::show` takes the root `egui::Ui`.** eframe 0.38's `App::ui` hands the app a `Ui`,
  and panels show inside a `Ui`; the contract's `&egui::Context` is replaced.
- **egui feature `default_fonts` in `crates/ui`.** The headless tests have no fonts otherwise;
  eframe enables the same feature in the app.
- **Window buttons drawn with lines.** egui 0.38's bundled fonts (Ubuntu-Light and a small icon
  font) have no window symbols; the emoji fonts are an extra feature and a larger binary. Each
  button carries its accessible name and hover text.
- **Accessible names checked by `tests/common` instead of the harness.** egui_dock's dividers
  between docked panels have no name, and egui_kittest's own check has no way to leave a widget
  out. `common::settle` runs the same check (`unnamed_widgets`) without the dividers, so every
  widget of this app stays checked.
- **serde 1.0.229 → 1.0.230 in `Cargo.lock`.** 1.0.229 is yanked (2026-12-08), and
  `cargo deny check advisories` fails on it, on `dev` as well; the manifests allow 1.0.230.
- **`layout.json` stores its own dock tree, not egui_dock's serde form** (T013). egui_dock's form
  holds private fields (focus index, window state) that a hand-edited file can set out of range,
  and its tree has no public check. The app's tree is rebuilt through egui_dock's split calls, so
  every loaded dock is one egui_dock built itself. The egui_dock feature `serde` is dropped.
- **More public API in `crates/ui`**: `take_layout_bytes` (the write after an own-window
  change, T016), `open_panel` (View menu and tests) and `LAYOUT_LIMIT` (the studio's read limit).
- **`apps/studio/src/stored_files.rs`**: the limited read and the write through a temporary file
  and a rename, with unit tests; `tempfile` is the studio's dev dependency from T016 on.
- **The monitor rule of R-4 is tested in `own_windows.rs`**, where the rule is, not in
  `layout.rs` as T011 lists: the rule needs the open window's place, which the layout file does
  not have.
- **Own-window size from `viewport_rect`.** Wayland reports no window position, and egui-winit
  then leaves `inner_rect` empty as well; the viewport's own rectangle gives the size on every
  system.
- **The View menu brings an open panel to the front** (tab or own window) and opens a closed one
  in its first-start place; closing an own window is what docks its panel again.
- **A minimum-size pass after each frame** (`dock::keep_min_sizes`): egui_dock's own limit is
  one distance for both directions and applies only while dragging. The pass keeps each tab
  group at 240 × 160 where the window allows, and gives each part its share of the minimum
  where it does not; a change asks for one more frame.
- **`persistence_path` is the path of `app.ron`, not the settings folder.** eframe 0.38's
  documentation calls it a folder, but `create_storage_with_file` opens the value as the file;
  with the folder, eframe failed to write and the main window's place was never stored (found in
  the owner's US1 check on Fedora, 2026-12-10).
- **A failed layout write is reported on the console only.** The app has no place for a notice
  after it closes; a write during the run (own-window change) has the same path.
- **`StudioUi::move_to_own_window` and `own_windows` are public.** The tab menu and the tests
  move panels through them.
- **`Session` keeps no `parts` field apart from the venue** (T020). The edit copy is
  `venue.parts()`: an edit clones it, changes it and builds the venue again, so the two never
  differ. Load problems are the problems of the load that a build of the loaded parts does not
  give again, compared by level, item and reason (a loaded problem also names its file).
- **Session messages wait in the session** (`take_notices`) until the workspace shows them; the
  session tests run without a window.
- **Save as writes `<chosen folder>/<venue identifier>`** (T024), and a new venue's first save
  does the same. The folder dialog picks the place, such as `Documents`; saving straight into
  the chosen folder would refuse every folder that holds other files.
- **A new venue starts from a name** typed in a small window; the identifier is
  `venue::Id::clean` of the name.
- **Every notice shows, a line each, with its own Dismiss button**; one line at a time hid a
  failed save behind the start notice.
- **The problems of a fixture show under its fields** in the fixture properties, not next to a
  single field: a venue problem names the fixture, not the field. A value that does not parse
  shows next to its field.
- **Labels in the fixture properties**: the profile list is "Fixture profile" and a group check
  box is "Member of <group>", so they differ from the patch list's column header and group
  column.
- **A missing last venue stays the last venue**: a drive that is not plugged in at the start
  opens again at the next start.
- **The folder dialog runs on a thread of its own** (`apps/studio/src/dialogs.rs`), and
  `Dialogs` asks and answers in two calls. rfd's desktop portal on Linux waits for the answer;
  on the drawing thread that wait stopped the app (owner's US2 check on Fedora, 2026-12-10).
  While the dialog is open, a window covers the workspace and the app looks for the answer
  every 100 ms.
- **Every panel keeps one set of layout rules, checked by one sweep**
  (`crates/ui/tests/panel_content.rs`). The owner's checks on Fedora found the profile list
  wrapping a letter per line, fields past the panel's edge, and the patch list's columns past
  the edge behind a sideways scroll bar that egui shows only on hover. A test per state misses
  the next state, so the rules sit in one place and one test sweeps them:
  - `panels::show` draws every panel, docked, floating and in an own window. The panel fills
    its rect, scrolls up and down only, and text ends in "…" at the edge unless it is a message
    the operator reads whole, which wraps (`panels::message`).
  - The sweep draws every panel of `Panel::ALL` alone at window widths 260 to 1600 points on
    displays of 1, 1.5 and 2 pixels per point, with no venue and with a crowded venue (40
    fixtures with names wider than a screen, long ids and group names, a problem per fixture,
    every fixture selected). A panel's content sees only its rect, so the widths stand for
    every arrangement. Rules: no text past the right edge (the text inside a field is left
    out: the field clips it), every control one row high, fields end at the panel's edge, a
    scroll bar along the right edge and none sideways, and the mouse wheel reaches the last
    line. A new panel joins through `Panel::ALL`; a new rule is one function in `check`.
  - Four planted faults each fail the sweep: a sideways scroll area, a panel that shrinks to
    its content, a panel without a scroll area, a label that extends past the edge.
  - The patch list sizes its columns to the panel: the address and the "No output" mark keep
    their width, and name, profile and groups shorten, the widest first, with the whole text on
    hover. Below 64 points for each of those three, every fixture takes two lines.
  - A problem is a row of one line with its level and item, to select, and its reason wrapped
    under it, whole.
  - Each field row has the labels at the width of the longest and the field over the rest; a
    panel too narrow for both puts the label above the field. Panel content sets no minimum
    size of its own; the dock keeps the minimum (`keep_min_sizes`).
- **Only Escape and the F keys are free as a blackout key on their own** (T030). FR-020 lists
  letters, digits, Space, Enter, Tab, Backspace, Delete and the arrows; Home, End, Page Up and
  Down and the punctuation keys move or type in a text field as well, so every other key needs
  Ctrl or Alt.
- **The blackout key is matched by the app, not by `consume_key`.** egui's `consume_key`
  ignores extra Shift and Alt and compares Ctrl by platform. The app takes every press of the
  key from the frame's input where Ctrl (or Cmd) and Alt match exactly and Shift is held when
  the key has it, in the main window and in every own window (an own window has its own
  keyboard input).
- **Floating panels stay inside the dock area** (`DockArea::window_bounds`): a floating panel
  over the top bar took the click meant for zone protection (`safety_zone_protection_warning_
  visible_while_off`). The UI tests click the blackout button in every arrangement.
- **An own window can cover the top bar** when the operator moves it there: it is a system
  window, and no app keeps those apart. The own window takes the blackout key. In the test
  harness an own window is drawn inside the main window, so the arrangement with an own
  window checks the key instead of a click.
- **The live controls list one line per fixture** ("Beamz at 1/29"), so their text differs from
  the patch list's cells.
- **A failed write of `settings.json` is reported on the console**, like `layout.json`; the next
  start then has Escape and says so.
- **`studio.wake` holds the time stamp as text** (T035), with the process id: R-5 reads the
  file's time stamp, which some file systems keep to the second or coarser. The first app
  compares the text.
- **The frame time redraws every frame while it is on** (T036): egui draws only after input, so
  a time between idle frames says nothing about drawing.
- **`StudioUi::show` and `edit_each_field_then_save_and_reload` are split into helpers**
  (T039): `scripts/check complexity` (cognitive complexity 15) found both at 16. The test keeps
  every step and assertion; its saved-venue checks are in `assert_saved_edits`.
- **`Session::add_fixture` and `remove_selected`** hold the rules of data-model.md "Fixture
  edits", with unit tests; `Session::select` drops the field errors when another fixture comes
  first.
- **`crates/ui` has no `thiserror`** (T040): the crate defines no error type of its own; its
  errors come from `venue` and `std::io`. `/quality-review` found the dependency unused.
