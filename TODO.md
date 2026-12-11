# TODO — DMX Studio

The issue tracker for this project. Every change belongs to one item. Agents may add items
(status `todo`) with the ID `DMX-?`; a person gives the number on `dev` (two branches
can't take the same one; CI `todo-ids` checks it). Only a person changes an item to `done` or
removes it.

From DMX-10 on, and for DMX-4 and DMX-5, each item has a record `docs/items/DMX-<n>.md` (from
`docs/items/template.md`): research, choices, spec, acceptance criteria and the PR text.
Every commit updates the "Next" section of its record, even when the next step is only a check,
so that a new session on another machine continues from the repository alone.

**Next free number: DMX-26**

| ID | Type | Title | Status | Level | Time-box | Notes |
|----|------|-------|--------|-------|----------|-------|
| DMX-1 | chore | Set up the repository from dev-standard | done | ai-assist | | day 0 |
| DMX-2 | chore | Write the product vision (`docs/product/vision.md`) | done | ai-assist | | |
| DMX-3 | chore | Assess the idea (`/speckit-assess-*`) and research the options | done | ai-assist | | before the stack |
| DMX-4 | chore | Decide the stack (`docs/decisions/0002-choose-the-stack.md`) | done | ai-assist | | `docs/items/DMX-4.md`; ADR 0002; PR 4 |
| DMX-5 | chore | Add the stack layer (`docs/process/stack-layer.md`, skill `/stack-layer`) | done | ai-assist | | `docs/items/DMX-5.md`; PR 5; `/stack-layer` again when the code grows |
| DMX-6 | chore | Review the research after the first working build (playbook step 14) | todo | ai-assist | | update the ASRs, retrospective for a remake, concerns that came up, stale notes |
| DMX-7 | chore | Spike: measure throughput and latency of the DMX4ALL Mini-USB at show load, and update-loop jitter of .NET and Rust on Windows | done | agentic | 1 day | `spike/DMX-7-dongle-throughput`; findings in `docs/research/stack-output-engine-safety.md` |
| DMX-9 | chore | Spike: 3D room view with picking in Avalonia and in egui, side by side | done | agentic | 2 days | `spike/DMX-9-3d-view`; findings in `docs/research/stack-ui.md` |
| DMX-8 | chore | Spike: audio loopback capture on Windows and Linux with cpal (Rust) and NAudio plus a Linux library (.NET) | done | agentic | 1 day | `spike/DMX-8-audio-loopback`; findings in `docs/research/stack-audio.md` |
| DMX-10 | feature | Set or check the FTDI latency timer (1 ms) when the output opens the port, on Windows and Linux | todo | ai-assist | | dongle code; at the 16 ms default half the 44 Hz updates are late (DMX-7) |
| DMX-11 | chore | Safety design: supervisor and port ownership when the host hangs (ASR-11) | done | ai-assist | | `docs/items/DMX-11.md`; ADR 0003; PR 8; hardware checks are an open item below |
| DMX-12 | feature | Venue model: fixtures, patch, groups, room, save and load | done | ai-assist | | `docs/items/DMX-12.md`; spec `specs/001-DMX-12-venue-model/`; PR 7 |
| DMX-13 | feature | Aim maths: from a point in the room to pan and tilt | done | ai-assist | | `docs/items/DMX-13.md`; spec `specs/002-DMX-13-aim-maths/`; PR 9 |
| DMX-14 | feature | Safety check and simulated output | todo | ai-assist | | `docs/items/DMX-14.md`; after the aim maths |
| DMX-15 | feature | Engine: live control of fixtures and groups | todo | ai-assist | | `docs/items/DMX-15.md`; after the safety check |
| DMX-16 | feature | Desktop UI shell: windows, docking and the venue | doing | ai-assist | | `docs/items/DMX-16.md`; `feat/DMX-16-ui-shell`; layout kept between starts |
| DMX-17 | feature | 3D room view with aiming and zones | todo | ai-assist | | `docs/items/DMX-17.md`; after the desktop UI |
| DMX-18 | feature | Route around keep-out zones | todo | ai-assist | | `docs/items/DMX-18.md`; after DMX-15 |
| DMX-19 | chore | Update dev-standard to v0.4.1 | done | ai-assist | | PR 6 |
| DMX-20 | feature | Fixture library: shared profiles, update a venue from the library | todo | ai-assist | | `docs/items/DMX-20.md`; spec not yet; after DMX-12 |
| DMX-21 | feature | Export and import: packages, choose what to take, move to another PC | todo | ai-assist | | `docs/items/DMX-21.md`; spec not yet; after DMX-20 and the desktop UI |
| DMX-22 | feature | Show files in the venue folder | todo | ai-assist | | `docs/items/DMX-22.md`; spec not yet; with the engine (DMX-15) |
| DMX-23 | fix | `serde_json` 1.0.154 fails the advisory gate (RUSTSEC-2026-0649, RUSTSEC-2026-0650) | done | agentic | | `docs/items/DMX-23.md`; PR 10 |
| DMX-24 | fix | A save after a hand-edited zone rule loses the edit and fails the fuzz gate | done | agentic | | `docs/items/DMX-24.md`; PR 11 |
| DMX-25 | chore | Update `TODO.md` and the stale item records after merges | doing | ai-assist | | recurring: each use takes this number on `chore/DMX-<n>-update-todo`; afterwards the row moves to the next free number |
| DMX-? | chore | Report the dev-standard gaps found in DMX-5 | todo | ai-assist | | `docs/items/draft-standard-gaps.md` |
| DMX-? | chore | CI checks the Windows code paths: clippy for `x86_64-pc-windows-msvc`, and the tests on `windows-latest` | todo | ai-assist | | every CI job runs on `ubuntu-latest`, so code behind `cfg(windows)` or `cfg(not(unix))` is never built in CI (found in DMX-12). Criteria: a planted clippy fault behind `cfg(windows)` fails CI; `scripts/check test` passes on a Windows runner. Workflows are guardrail files: owner change |
| DMX-? | feature | Limits for venue files from outside: total size, item counts, problem counts | todo | ai-assist | | DMX-12 quality review: a venue folder may hold 4096 files of 16 MiB, a v1 file has no count limit (`import_v1` and `Venue::build` search profiles once per fixture), and a repeated group member gives one warning each (the unknown zone rule: DMX-24). Criteria: a total byte limit per folder and count limits per item kind, with tests on large generated files; problems per item capped |
| DMX-? | chore | Hardware checks of DMX-11 and DMX-13 | todo | ai-assist | | open checks of merged items. DMX-11: port `spikes/dmx11/` (`spike/DMX-11-port-owner-hang`) to Windows and run it, 10 runs per failure; with the Mini-USB on Fedora and Windows: time to a free port with a pending FTDI write, lights dark on a fixture, no overrun at 44 Hz with 64 channels. DMX-13: the Beamz calibration of `specs/002-DMX-13-aim-maths/data-model.md` on the real head; `aim_timing` on Windows. Criteria: each result in `docs/research/safety-port-ownership.md` or `docs/items/DMX-13.md`; ADR 0003 still holds or goes back to the owner |
| DMX-? | chore | Run the skipped scans locally | todo | ai-assist | | `sast` and `canary` are skipped locally because the open rule sets are not vendored (`scripts/setup`). Criteria: `scripts/check all` with sast and canary passes on the build machine |
| DMX-? | bug | Profile check accepts contradictory values: two dark values for one channel, pan and tilt on one channel | todo | ai-assist | | DMX-12 quality review: `profile.rs` accepts two `dark` entries with different values for one channel, and does not check that pan and tilt coarse and fine channels are distinct. Safety code: a person decides the rule (constitution VII). Criteria: each case is an error and the fixtures of the profile have no output, with `safety` tests |
| DMX-? | chore | Round-trip test generates profiles, named ranges, prism zones and floor outlines | todo | ai-assist | | DMX-12 quality review: `generated_venues_come_back_equal` varies fixtures, box zones and room height; profiles and outlines come from fixed data. Criteria: the generator covers every model type, the test still passes |
| DMX-? | bug | An unknown v1 `fixture_type` imports with output on | todo | ai-assist | | DMX-12 quality review: `import_v1` maps a missing, misspelled or capitalised `fixture_type` (for example a laser as `"Laser"`) to `Kind::Other`, which has output; the laser rule (FR-017) needs `laser`. Safety code: a person decides the rule (constitution VII). Criteria: an unknown type imports with no output and a report note, with a `safety` test |
| DMX-? | chore | Profile check links a zoom channel to an angle range | todo | ai-assist | | DMX-12 quality review: `zoom_gives_an_angle_range` reads back a range the test set; a profile with a zoom channel and one beam angle passes every check (spec US1 scenario 4). Criteria: the rule written in the spec, a check with a test that fails without it |
| DMX-? | chore | Venue backups: list, keep a limited number, remove on request | todo | ai-assist | | DMX-12 keeps every earlier copy with an unreadable file as `<name>.backup-<seconds>` and never removes one, so they pile up; load removes a complete `.saving` when no earlier save exists. Criteria: a complete `.saving` without an earlier save is kept or restored; the studio lists backups and their reason; a person removes one; a retention rule decided by the owner |
| DMX-? | chore | Group content a load changes is kept or confirmed before a save | todo | ai-assist | | DMX-12 drops group members that name missing fixtures and replaces a colour that is not `#rrggbb` (warnings, FR-009); the next save writes the changed group. Criteria: the owner decides keep or confirm; a test shows hand-edited group content survives a save |
| DMX-? | feature | Desktop UI: live control on the simulator | todo | ai-assist | | split from DMX-16 (owner, 2026-12-08); after DMX-15. Criteria: select fixtures and groups and change every role, the output view shows it; a blocked value shows its reason; show mode disables setup; the UI depends on the engine, never on the output crate |
| DMX-? | feature | Desktop UI: light mode and styling | todo | ai-assist | | owner, 2026-12-09, during DMX-16; the style details the owner found in the DMX-16 checks (title bars, own windows) go here too, 2026-12-10. Criteria: a light and a dark theme, chosen in the settings and kept between starts; every panel, the title bar and the blackout and zone-protection warnings stay readable in both, with a UI test per theme |
| DMX-? | docs | Desktop UI: wireframes for the full layout | todo | ai-assist | | owner, 2026-12-10, during DMX-16: the panel layout fits the basic panels, but the 3D view will take much of the screen. Criteria: wireframes in `docs/product/` for the main window with the 3D view and the panels, the place of the safety controls (blackout, zone protection), how warnings and problems show, and where the venue and program settings windows open; the owner accepts them before the 3D view is built |
| DMX-? | chore | End-to-end UI tests: the whole app without a window, and smoke tests of the real window | todo | ai-assist | | owner, 2026-12-11, during DMX-16: the T038 checks were all by hand. Research in DMX-16: egui_kittest (in use) runs whole flows without a window in `scripts/check test` and CI; image snapshots need its `wgpu` feature (a new dependency, named in a plan); eguidev (egui 0.35) and egui-mcp (egui 0.33, Linux only) do not fit egui 0.38. Criteria: one test drives the whole app from opening a venue to a save and a reload; image snapshots of the main layout pass on CI; a smoke test starts the release build and checks the start time (SC-002 of DMX-16), the second start (FR-019) and the start without a network (FR-017) on Linux CI with a virtual display and on Windows; a planted fault fails each kind |

- **Type**: feature, bug, release, chore, docs. **Status**: todo, doing, review, done, dropped.
- **Time-box**: for research and spike items, how long they may take (`4h`, `2 days`); at the box the
  work stops and hands over, or a person extends it on purpose.
- **Level**: from the work type (AGENTS.md section 2); a bug can be set to `ai-assist` when escalated.
- Branch: `<type>/DMX-<n>-<slug>`; commit scope: `DMX-<n>`.
