# 0002: Choose the stack

- **Status**: accepted
- **Date**: 2026-11-27
- **Deciders**: s-kroonen
- **Issue**: DMX-4

## Context and problem

DMX Studio has no code yet. It drives lights that can hurt people (constitution VII), runs a
44 Hz output loop next to a 3D room view and sound analysis, serves a browser client and an API,
and has one maintainer (QA-9). The stack decides how well each of those holds; most of it is a
one-way door. Without a decision no feature can start, and the stack layer of dev-standard (gates,
SAST rules, canaries) has no language to set up.

The research per concern is in `docs/research/stack-*.md`; three spikes measured what documents
could not answer: the DMX4ALL interface (DMX-7), audio loopback (DMX-8) and the 3D room view
(DMX-9), on Fedora Linux and Windows 11.

## Decision drivers

- **QA-1, ASR-1, ASR-2**: output at up to 44 Hz with low jitter, change to light within 50 ms.
- **QA-2, ASR-3, ASR-4, ASR-11**: one safety check on the output side, blackout within 1 s on
  failure, a supervisor outside the main process.
- **QA-3, ASR-5**: host on Windows and Linux, browser client from the host, Android later, one
  repository.
- **QA-7, ASR-6**: control surface on localhost by default, pairing and authentication, origin
  checks (constitution VIII).
- **QA-8, ASR-7**: one universe addressable, changed channels at the full rate (owner,
  2026-11-27); 3D view at ≥ 30 fps with 50 fixtures.
- **QA-9, ASR-10**: one maintainer; one language unless a second brings more than it costs (owner,
  2026-11-26); every dev-standard gate on every part.
- Owner's languages: Rust, C#/.NET, Dart/Flutter; Dart/Flutter and MAUI dropped by the owner
  (2026-11-26); JavaScript accepted only as a supporting language inside a web UI.

## Options considered

Most of these points are judged from documentation; the spikes moved the output, audio and UI scores.
The UI scores of A and C tie (63 each). Totals of the weighted scores, out of 515 (sums in
[stack-toolability.md](../research/stack-toolability.md), fallback section):

| Option | Total | Measured strength | Measured weakness |
|---|---|---|---|
| A: Rust only (egui UI) | **455** | 44 Hz output on both systems with the FTDI latency timer at 1 ms; audio 2.7 ms (Linux, PipeWire) and 22 ms (Windows); one 3D implementation on desktop and in the browser | control surface assembled from crates (C-7: 43 of 55); egui is 0.x and immediate mode |
| G: Rust engine + .NET host | about 451 | engine as A, control surface as C | two languages, two gate sets, a process contract; gains nothing over A once egui carries the UI |
| C: .NET only (Avalonia UI) | 427 | ASP.NET Core for the control surface; Avalonia desktop UX and maturity | misses half its 44 Hz deadlines on Windows with the default timer; 3D in the browser needs a second implementation in JavaScript; slower audio path |
| N4: .NET with Blazor and three.js | not totalled | v1's 3D approach | weak desktop shell (Photino, MAUI on Linux experimental) |
| B/F: Dart/Flutter, Rust + Flutter | 26 on toolability | — | dropped by the owner |

### Option A: Rust only

- Good: the output loop holds 44 Hz with 0 overruns and wake jitter ≤ 0.42 ms on Linux and
  Windows with the FTDI latency timer at 1 ms (at the 16 ms default half the updates are late, DMX-7); no garbage collector next to the loop; a crate that alone owns
  the port turns other paths to the hardware into compile errors (ASR-3); cpal captures loopback
  on both systems, 2.7 ms on Linux with its PipeWire host, 18.7 ms through the PulseAudio layer (DMX-8); egui renders and picks the room
  with one implementation on Linux, Windows and in Firefox, 1.1 MB compressed (DMX-9); dev-standard
  Rust profile verified except coverage, custom SAST rules 6/6 on the canary.
- Bad: authentication, pairing and origin checks are assembled from axum and tower crates, not a
  framework package (C-7); egui is 0.x with breaking releases, immediate mode makes a forms-heavy
  UI more work, docking and many windows untested; on GNOME Wayland the window frame is drawn by
  the application; Android runs on an emulator and a phone, with a winit lifecycle defect (DMX-9).

### Option G: Rust engine + .NET host

- Good: each side where it scored best; the process boundary fits the supervisor (ASR-11).
- Bad: two toolchains and gate sets, a contract between processes, every feature that crosses the
  boundary costs twice; with egui carrying the UI it scores below A.

### Option C: .NET only

- Good: ASP.NET Core ships OpenAPI, authentication, host filtering, SignalR and the official MCP
  SDK (C-7: 55 of 55); Avalonia has XAML, data binding, docking and the system window frame.
- Bad: on Windows `Thread.Sleep` follows the 15.6 ms timer tick and the 44 Hz loop misses about
  half its deadlines (DMX-7; a fix through the timer resolution is not measured);
  `OpenGlControlBase` does not run in the browser, so the 3D view needs a WebGL and JavaScript
  version next to the desktop one, 5.3 MB compressed and interpreted (DMX-9); audio 28 to 30 ms on
  Windows, about 21 ms on Linux through the PulseAudio layer (DMX-8); the dev-standard .NET profile never ran end to end.

## Decision

Chosen: **Option A, Rust only**, because it is the only option that meets the timing (QA-1,
ASR-1), safety (ASR-3) and one-implementation UI (QA-3, ASR-5, QA-9) drivers as measured, in one
language. Per concern:

| Concern | Choice | Notes |
|---|---|---|
| C-1 output | serial2 over the FTDI virtual COM port, DMX4ALL acknowledged block writes of changed channels | the host sets or checks the FTDI latency timer at 1 ms at start; 38400 baud carries about 80 changed channels per update at 44 Hz |
| C-2 engine | Rust on its own thread, sleep plus a short spin to the deadline, rate lowered when acknowledgements fall behind | no async runtime in the loop |
| C-3 safety | one crate owns the port and accepts only checked frames; safety tests named `safety` | supervisor (ASR-11): a separate Rust binary that sends blackout when the main process stops answering; a hung host still holds the port, so port ownership is decided in the safety design before output code |
| C-4, C-5 desktop UI and 3D | egui with eframe, glow (OpenGL 3.3 / WebGL2) for the 3D view, egui_dock for docking | window frame drawn in egui on every platform (owner, 2026-11-27) |
| C-6 remote clients | the same eframe app compiled to WebAssembly and served by the host; Android through eframe later | Android runs on a phone (DMX-9); the winit lifecycle defect is handled before that slice |
| C-7 control surface | axum, utoipa for OpenAPI, WebSocket for live updates, tower-http for host and origin checks, rmcp for the MCP server | pairing and authentication built in the project against `docs/security/control-surface.md`, with tests and DAST |
| C-8 audio | cpal: PipeWire host on Linux, WASAPI loopback on Windows; realfft; beat detection written for the project | buffer size set explicitly |
| C-9 storage | serde with strict loading (unknown fields rejected), schemars and jsonschema; JSON or TOML decided in the first storage spec | migrations by hand |
| C-10 maths | glam or nalgebra, levenberg-marquardt for calibration | |
| C-11 packaging | Velopack for the Windows installer and portable build; cargo-dist or cargo-packager for Linux | decided in the packaging slice |
| C-12 toolability | dev-standard Rust profile (`stack=rust`) | coverage stage to prove in CI |
| C-13 later libraries | rhai or mlua (scripting), midir (MIDI), rosc (OSC), per slice | Ableton Link licence checked before that slice |

## Reversibility

- **Door**: one-way for the language and the UI toolkit (C-2, C-3, C-4, C-5, C-6, C-12); two-way
  for the parts kept behind a boundary (C-1 output, C-7 protocol, C-8 audio, C-9 format with
  migrations, C-10, C-11, C-13).
- **How to undo it**: a change of language is a rewrite. The boundaries keep the cost down where
  it is most likely: the output, safety and engine crates do not depend on the UI, so a UI in
  another toolkit or language can sit on top of them as option G (Rust engine, .NET host) without
  touching the safety path. A change of UI toolkit inside Rust replaces the UI crates only. The
  route back for each one-way part is a research note and a spike first, as for this record.

## Evidence

- [quality-attributes.md](../product/quality-attributes.md): quality attributes, ASRs and concerns
- [stack-output-engine-safety.md](../research/stack-output-engine-safety.md): C-1, C-2, C-3, spike DMX-7 results
- [stack-audio.md](../research/stack-audio.md): C-8, spike DMX-8 results
- [stack-ui.md](../research/stack-ui.md): C-4, C-5, C-6, spike DMX-9 results
- [stack-api-storage-libraries.md](../research/stack-api-storage-libraries.md): C-7, C-9, C-10, C-11, C-13
- [stack-toolability.md](../research/stack-toolability.md): C-12, totals, fallback G
- [Assessment decision](../../.specify/assessments/dmx-studio/decision.md) and [vision](../product/vision.md)
- Spike code and raw results: branches `spike/DMX-7-dongle-throughput`, `spike/DMX-8-audio-loopback`
  and `spike/DMX-9-3d-view` (`spikes/*/FINDINGS.md`); the branches stay on the remote while tests on them
  are open (owner, 2026-11-30).

## Consequences

- Good: one language, one gate set and one toolchain; the timing and safety drivers hold on the
  measured hardware; one 3D implementation for desktop and browser; the supervisor and the output
  crate share code.
- Bad, and how it is handled:
  - The control surface is assembled (C-7): authentication, pairing and origin checks get their own
    spec against `docs/security/control-surface.md`, tests per requirement and DAST before the
    surface is exposed beyond localhost.
  - egui 0.x breaks between releases: the version is pinned and upgraded on purpose, one release
    at a time.
  - Docking, many windows and forms are untested in egui: the first UI feature checks them and
    reopens C-4 if they fail.
  - eframe on Android is proven for the 3D view and touch only: text input, USB host and the winit
    destroy defect are checked before the Android slice (Next tier).
  - The window frame is code the project owns.
  - A hung host holds the serial port (ASR-11): the safety design decides whether the supervisor ends
    the host first or owns the port, and a test proves it on Windows and Linux.
- Follow-up after acceptance:
  - `CONSTITUTION.md` Project Constraints through `/speckit-constitution`, then
    `scripts/sync-constitution`;
  - `AGENTS.md` sections 7 and 8 (owner: guardrail file);
  - stack layer (DMX-5): `copier update --trust --data stack=rust`, then
    `scripts/check quality-canary` and `scripts/check canary` pass before the first feature;
  - keep the spike branches on the remote while tests on them are open (owner, 2026-11-30);
  - items for `TODO.md`: the supervisor process (ASR-11), the FTDI latency timer at start, the
    control-surface security spec (C-7).
