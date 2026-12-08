# Quickstart: validate the desktop UI shell (DMX-16)

Prerequisites: Rust toolchain from `rust-toolchain.toml`; `bash scripts/setup` run once. On
Fedora, the OpenGL, Wayland and X11 development libraries that eframe links (the DMX-9 spike
built with them).

| Step | Command | Expected |
|---|---|---|
| UI and unit tests | `cargo test -p ui -p studio --locked` | all pass headless, no window opens |
| Safety tests | `scripts/check safety` | the blackout and zone protection tests (names contain `safety`) are listed and pass |
| Crate graph | `scripts/check fast` (runs `ARCH_CMD`) | pass; `cargo tree -p ui -e normal` lists no `output`, `safety`, `serial2` or `serialport` |
| Licences | `cargo deny check licenses` (after the owner adds the `[licenses]` section, research R-10) | pass |
| Everything CI runs | `scripts/check all` | pass |

## Manual checks, on Fedora (Wayland) and Windows

Start with `cargo run -p studio --release`. To test a first start, move the settings folder
(contracts/ui-crate.md) aside.

| Check | Steps | Expected |
|---|---|---|
| FR-001 | move by the title bar, resize at each edge and corner, minimise, maximise, restore, close; on Windows also snap to a screen half | each works; the close asks to save when the venue changed |
| FR-002, FR-003 | dock a panel at each edge, stack two as tabs, float one, dock it again; "Move to own window" and drag that window to the second monitor | each works; closing the own window docks the panel back |
| FR-005, SC-001 | arrange docked, stacked, floating and own windows, maximise or resize the main window, close, start again | the same panels in the same places and sizes; on Wayland the own windows keep size, not position |
| FR-006 | disconnect the second monitor, start | the own window opens on the main window |
| FR-017 | network off (flight mode or cable out), start, open a venue, edit, save | everything works |
| FR-019 | start the app a second time | the second start ends; the running app comes to the front (on GNOME it may show "DMX Studio is ready" instead) |
| SC-002 | on the venue laptop, start with the last venue stored, time to the drawn main window | under 2 s |
| SC-003 | from an open venue: select a fixture, change its address, save; time it | under 30 s |
| SC-005 | open 10 panels (tabs and floating), drag and resize; switch on "Show frame time" in the View menu and watch the title bar | 60 fps or the monitor rate on the venue laptop |

Test venue: `crates/venue/tests/data/saved-on-linux/papa-kamer` (copy it first: a save changes the
folder, and `tests/saved_folders.rs` compares those files).

Data model: [data-model.md](data-model.md). API and files: [contracts/ui-crate.md](contracts/ui-crate.md).
