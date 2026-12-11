# Research: Desktop UI shell (DMX-16)

- **Issue**: DMX-16
- **Date**: 2026-12-08
- **Sources**: `docs/decisions/0002-choose-the-stack.md`, `docs/research/stack-ui.md` (spike DMX-9);
  `scripts/verify-package crates` for every crate below, 2026-12-08; the sources of eframe 0.38.0,
  egui 0.38.0 and egui-winit 0.38.0 from crates.io, read 2026-12-08; the egui examples
  `custom_window_frame` and `multiple_viewports` and the docs of egui_dock and egui_kittest
  (through Context7, 2026-12-08); a scratch project that resolves and builds the crates below on
  Fedora, 2026-12-08.

## R-1: Versions

**Decision**: egui, eframe and egui_kittest 0.38.0 (released 2026-12-01); egui_dock 0.23.0
(released 2026-12-02); rfd 0.18.0 (released 2026-11-07). All pinned with `=`.

**Rationale**: ADR 0002 pins egui to an exact version and upgrades one release at a time. The
research verified 0.37.0 on 2026-11-26; 0.38.0 is the release after it, and egui_dock 0.23.0 is
the release built on egui 0.38 (one `egui` in the resolved lock file). Starting on the newest pair
saves an upgrade before the first merge.

**Alternatives**: egui 0.37.0 with egui_dock 0.22.0: verified earlier, but one release behind
before any code exists.

## R-2: eframe features

**Decision**: `default-features = false`, features `glow`, `wayland`, `x11`, `default_fonts`,
`accesskit`, `clipboard`, `persistence`.

**Rationale**: eframe 0.38 renders through wgpu by default (feature `wgpu` in its default set).
wgpu is the newer path: one API over Vulkan, Metal, DirectX 12 and WebGPU, with compute shaders.
ADR 0002 chose glow (OpenGL 3.3 / WebGL2) for these reasons:

- it is the renderer DMX-9 measured on Linux, Windows, in Firefox and on Android;
- the 3D view (DMX-17) draws with OpenGL calls, as egui's `custom_3d_glow` example does, and the
  same code runs on the desktop and in the browser through WebGL2;
- OpenGL 3.3 runs on old Intel graphics in a venue laptop where Vulkan or DirectX 12 drivers can
  be missing;
- a smaller build: the browser download was 1.1 MB compressed (DMX-9), and wgpu adds its shader
  compiler and backends.

The choice is per build feature; a switch to wgpu later is a new decision, measured like DMX-9. `persistence` lets eframe store and restore the main window
(position, size, maximised) and clamp it onto a connected monitor
(`egui_winit::WindowSettings::clamp_position_to_monitors`), which FR-006 needs and which egui does
not offer for windows the app positions itself. `NativeOptions::persistence_path` puts eframe's
file into the app's settings folder. `accesskit` is needed by egui_kittest and screen readers.
`system_fonts` stays off: the default fonts cover English (FR assumption), and nothing is loaded
from the system at start (SC-002).

## R-3: Docking and separate system windows (FR-002, FR-003)

**Decision**: egui_dock's `DockState<Panel>` holds the docked panels, the tab groups and the
floating windows inside the main window. A separate system window is the app's own code: the tab
menu has "Move to own window", which takes the panel out of the dock and shows it each frame with
`Context::show_viewport_immediate`; closing that window docks the panel back in its first-start
place.

**Rationale**: egui_dock's floating windows (`DockState::detach_tab`, `Surface::Window`) are
egui windows inside the main viewport; they cannot leave the main window. egui viewports are
native windows (example `multiple_viewports`). Immediate viewports keep each panel's code in one
place, with the same `&mut` state as the docked panels; deferred viewports would need shared state
behind a lock.

**Alternatives**: one dock area per system window (a second `DockState` inside the new viewport):
more code, and dragging between windows is not supported by egui_dock; left for a later item when
the owner wants it.

**Risk**: docking and many windows are untested in egui (ADR 0002). Task 1 of the build checks
docking, floating, separate windows and the own title bar on Fedora (Wayland) and Windows before
the panels are built; a failure reopens C-4.

## R-4: Layout file and placement (FR-005, FR-006)

**Decision**: two files in the settings folder: eframe's file for the main window (R-2), and
`layout.json`, written by the app: format version, the serialised `DockState<Panel>` (egui_dock
feature `serde`), the separate windows with size and position, and the path of the last venue. The
app reads `layout.json` with a 1 MiB limit and strict parsing; any failure gives the first-start
layout and one notice. Panels are stored by name; an unknown name is dropped before the dock state
is built. A separate window whose monitor is unknown after it opens (`ViewportInfo::monitor_size`
is `None`) moves onto the main window.

**Settings folder**: Windows `%APPDATA%\DMX Studio`, Linux `$XDG_CONFIG_HOME/dmx-studio`, else
`~/.config/dmx-studio`. Read from the environment with `std`; no crate. Venue data keeps the data
folder of `docs/research/venue-storage-layout.md`.

**Rationale**: the layout is per user and per computer, never in the venue folder (FR-005). JSON
with `serde_json` is already a workspace dependency. A newer `format_version` reads as unknown,
like a broken file (edge case).

**Alternatives**: store the dock state inside eframe's storage file: it is read without a size
limit and in RON, and a broken file is handled by eframe, not with the notice the spec asks for.

**Wayland**: the system places windows; `OuterPosition` has no effect. The app restores sizes and
docking there, and positions where the system allows (spec edge case).

## R-5: One app at a time (FR-019)

**Decision**: at start the app opens `studio.lock` in the settings folder and calls
`File::try_lock` (std, stable since Rust 1.89; toolchain 1.100). When the lock is held, the second
start writes `studio.wake` and ends with exit code 0. The first app watches the time stamp of
`studio.wake` from a small thread every 250 ms and sends `ViewportCommand::Focus` and a repaint.
The system frees the lock when the process ends, also after a crash.

**Rationale**: no socket, no port and no new crate (constitution VI and VIII); `std` covers
Windows and Linux. Polling one file time stamp four times a second costs nothing measurable.

**Alternatives**: a local socket (`interprocess` crate): a new dependency for one message; a
localhost TCP port: a listening service, which constitution VIII keeps for the control surface.

**Limit**: winit 0.30 ignores `Focus` on Wayland (`focus_window` is empty there). The wake sends
`RequestUserAttention` too: winit activates the window with an xdg-activation token of its own,
and GNOME brings the window to the front (owner check on Fedora, 2026-12-11). Windows and X11 take
`Focus`.

## R-6: Folder picker (FR-008)

**Decision**: rfd 0.18.0 with its default features (`xdg-portal`, `wayland`): the system folder
dialog through the desktop portal on Linux and the Windows dialog on Windows. Three more packages
in the lock file.

**Rationale**: the operator gets the dialog of the system, with its bookmarks and recent folders.
`crates/ui` asks for a folder through a `Dialogs` trait; `apps/studio` implements it with rfd, and
the UI tests use a fake.

**Alternatives**: egui-file-dialog 0.17.0 (MIT, 2026-12-07): drawn in egui, no system bookmarks;
a typed path: slow for the operator (SC-003).

## R-7: Blackout key (FR-014)

**Decision**: the operator chooses the key (FR-020, owner 2026-12-08); the default is Escape. The
app takes the key at the start of every frame, before any panel, so a text field never sees it;
with the default, Escape never closes a dialog or ends text editing in this app. The key switches
blackout on; switching it off is the button, a deliberate action.

The View menu has "Blackout key…": the next key press becomes the key. A key that typing needs (a
letter, digit, Space, Enter, Tab, Backspace, Delete, an arrow) is refused without Ctrl or Alt,
since taking it before the panels would break typing. The choice is stored in `settings.json` in
the settings folder (data-model.md); a missing or unreadable file gives Escape.

**Rationale**: Escape is reachable on every laptop without Fn and sits in the corner where a hand
finds it without looking. A keyboard without a comfortable Escape, or an operator used to another
console, gets another key.

**Alternatives**: F12 or Pause: Pause is missing on most laptops, and F-keys often need Fn.
Space: needed in text fields.

## R-8: Blackout and zone protection as state (FR-016)

**Decision**: `crates/ui` holds `Controls { blackout: bool, zone_protection: bool }` in the
session; the shell reads and sets it; no code acts on it until the engine exists (DMX-15), which
takes the struct over. Zone protection is never stored, so every start has it on (FR-015).

**Rationale**: the safety rules live on the output side (constitution VII, ADR 0003). An engine
crate with only two flags would be a speculative crate (constitution VI).

## R-9: UI tests

**Decision**: egui_kittest 0.38.0 without the `wgpu` and `snapshot` features: tests drive
`crates/ui` headless through AccessKit, find widgets by label, click, type and press keys. Every
input widget gets an accessible name (the harness checks it). Tests for FR-014 and FR-015 have
`safety` in their names (`scripts/check safety`).

**Rationale**: headless tests run in CI on Linux without a GPU; snapshots would need wgpu and
image files.

## R-10: Licences

The scratch project resolves 383 crates. Licences: MIT, Apache-2.0, Zlib, BSD-2 and BSD-3,
ISC, BSL-1.0, Unicode-3.0, Unlicense, 0BSD; where a copyleft licence appears it is one choice of an
`OR` (`Apache-2.0 OR GPL-2.0-only`, `MIT OR Apache-2.0 OR LGPL-2.1-or-later`).
`epaint_default_fonts` is `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`, the fonts egui
ships.

**Checks run on 2026-12-08:**

- `scripts/check licenses` (trivy) passes on the repository, and on the scratch project too.
  Neither result proves anything: trivy reports the `Cargo.lock` as "not scanned", because a Rust
  lock file carries no licences. No crate of the workspace is licence-checked today.
- `cargo deny check licenses` on the scratch project, with an allow list of the licences above
  plus `OFL-1.1` and `Ubuntu-font-1.0`: every dependency passes; only the unlicensed scratch crate
  itself fails.

**For the owner** (guardrail files): a `[licenses]` section in `deny.toml` and `licenses` in
`SECURITY_NATIVE_CMD`, so CI checks Rust licences. Draft:

```toml
[licenses]
allow = ["MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause",
         "BSD-3-Clause", "ISC", "Zlib", "BSL-1.0", "Unicode-3.0", "Unlicense", "0BSD",
         "OFL-1.1", "Ubuntu-font-1.0"]
confidence-threshold = 0.9

[licenses.private]
ignore = true   # the workspace crates are unpublished and carry no licence field
```

`SECURITY_NATIVE_CMD="… cargo deny check advisories bans sources licenses"`.
