# Stack research: UI toolkit, 3D room view and remote clients

- **Concern**: C-4, C-5, C-6 (drivers: QA-3, QA-8, QA-9, ASR-5)
- **Issue**: DMX-4
- **Date**: 2026-11-26
- **Question**: Which UI toolkit gives DMX Studio a desktop host on Windows and Linux, a 3D room view with picking, a browser client and later an Android app, in one language?
- **Time-box**: 1 day
- **Status**: answered
- **Sources**: spike DMX-9, `spikes/dmx9/FINDINGS.md` on `spike/DMX-9-3d-view` (Linux, Firefox and Windows, 2026-11-27); READMEs and repository metadata on github.com, read 2026-11-26: slint-ui/slint (README, LICENSE.md, `examples/wgpu_texture`, `docs/astro/src/content/docs/guide/platforms/web.mdx`), emilk/egui (README, `examples/custom_3d_glow`), iced-rs/iced, DioxusLabs/dioxus, tauri-apps/tauri, AvaloniaUI/Avalonia (README, `src/Avalonia.OpenGL/Controls/OpenGlControlBase.cs`, WebGL code in `src/Browser`), unoplatform/uno, JetBrains/compose-multiplatform, fabmax/kool; [stack-toolability.md](stack-toolability.md)
- **Verified**: `scripts/verify-package`, 2026-11-26: crates slint 1.19.1 (GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0, released 2026-11-24); crates egui 0.37.0, eframe 0.37.0, egui-wgpu 0.37.0, egui_kittest 0.37.0 (MIT OR Apache-2.0, 2026-10-15); crates egui_dock 0.22.0 (MIT, 2026-11-20); crates iced 0.14.0, iced_test 0.14.0 (MIT, 2025-12-07); crates dioxus 0.7.10, dioxus-desktop 0.7.10 (MIT OR Apache-2.0, 2026-07-30); crates tauri 2.12.7 (Apache-2.0 OR MIT, 2026-11-18); crates leptos 0.8.23 (MIT, 2026-10-31); crates bevy 0.20.1 (MIT OR Apache-2.0, 2026-10-28); crates bevy_egui 0.43.1 (MIT, 2026-10-10); crates wgpu 30.0.2 (MIT OR Apache-2.0, 2026-11-12); crates three-d 0.19.0 (MIT, 2026-04-17); crates i-slint-backend-testing 1.19.1 (Slint triple licence, 2026-11-24); nuget Avalonia, Avalonia.Desktop, Avalonia.Browser, Avalonia.Android, Avalonia.Headless, Dock.Avalonia 12.2.0 (MIT, 2026-11-23); nuget Uno.WinUI 7.0.65 (Apache-2.0, 2026-11-13); nuget Silk.NET 2.23.0, Silk.NET.OpenGL 2.23.0 (MIT, 2026-01-23); nuget HelixToolkit.SharpDX.Core 2.27.3 (MIT, 2025-08-27; DirectX, Windows only); nuget Avalonia.OpenGL 0.7.0 (stale package; OpenGL lives in the Avalonia core repository). Kotlin: compose-multiplatform v1.12.2 (GitHub release 2026-10-15, Apache-2.0); fabmax/kool (GitHub, pushed 2026-11-25, 599 stars)
- **Re-check by**: 2027-02-24

## Question

The host runs on Windows and Linux with many control windows, docking and keyboard shortcuts; the
room is shown and edited in 3D with picking of fixtures and surfaces; phones use a browser client
first and an Android app later; one repository and, unless another benefit outweighs it, one
language (QA-3, QA-9, ASR-5; owner 2026-11-26). JavaScript is accepted as a supporting language
for details inside a web-based UI, such as a 3D view; a backend in one language with a whole
frontend in another is not (owner, 2026-11-26).

## Previous version (remakes)

v1 used vanilla JavaScript and Three.js in a browser (vendored for offline use), floating windows
with remembered positions, a drag gizmo in 3D, and a separate phone layout from the same frontend.
The 3D view and click-to-aim were central; the frontend had no tests.

## Options

Leaders per language from [stack-toolability.md](stack-toolability.md) (Rust, .NET, Kotlin). Dart
and Rust + Flutter are out on toolability.

| Option | Package(s) verified (version, last release, licence, checked on) | Notes |
|---|---|---|
| R1: Rust, egui/eframe | egui, eframe, egui-wgpu, egui_kittest 0.37.0; egui_dock 0.22.0; three-d 0.19.0 (2026-11-26) | eframe targets Web, Linux, Mac, Windows and Android (README); immediate-mode UI |
| R2: Rust, Slint | slint 1.19.1; i-slint-backend-testing 1.19.1 (2026-11-26) | Desktop, Android, iOS, embedded; web guide in the docs; triple licence |
| R3: Rust, Dioxus or Tauri with a Rust web UI | dioxus 0.7.10; tauri 2.12.7; leptos 0.8.23 (2026-11-26) | UI in a webview (HTML and CSS); web, desktop, Android |
| R4: Rust, iced | iced, iced_test 0.14.0 (2026-11-26) | Windows, macOS, Linux and the Web (README); no Android |
| N1: .NET, Avalonia | Avalonia, Avalonia.Desktop/Browser/Android/Headless, Dock.Avalonia 12.2.0; Silk.NET 2.23.0 (2026-11-26) | Desktop, browser (WebAssembly) and Android packages from one release |
| N2: .NET, Uno Platform | Uno.WinUI 7.0.65 (2026-11-26) | Mobile, WebAssembly, desktop through Skia (README) |
| K1: Kotlin, Compose Multiplatform | compose-multiplatform v1.12.2; kool engine (GitHub, 2026-11-26) | Android, desktop; web in Beta (README) |
| F1: Dart, Flutter (owner asked to compare, 2026-11-26) | flutter_scene 0.24.6 (MIT, 2026-11-24); three_js 0.3.0 (MIT, 2026-05-02); flutter_angle 0.4.2 (MIT, 2026-08-10) (2026-11-26) | Official targets Windows, Linux, web, Android; out on toolability (26/50), compared here on UI only |
| N4: .NET Blazor UI with three.js for 3D | Microsoft.AspNetCore.Components.WebView.Maui 11.0.10 (MIT, 2026-11-11); Photino.Blazor 4.0.13 and Photino.NET 4.0.16 (Apache-2.0, last release 2025-01-23); bunit 2.15.2 (MIT, 2026-11-10); Microsoft.Playwright 1.65.1 (MIT, 2026-11-18); npm three 0.187.0, @types/three 0.187.0 (MIT, 2026-10-30) (2026-11-26) | One Razor UI served by the host to the browser; a desktop window through Photino or MAUI Blazor Hybrid; 3D in JavaScript, as in v1 |
| N3: .NET MAUI (owner asked to compare, 2026-11-26) | Microsoft.Maui.Controls 11.0.10 (MIT, 2026-11-11); Microsoft.Maui.Platforms.Linux.Gtk4 (prerelease only, registry gives no stable version); SkiaSharp.Views.Maui.Controls 4.157.0 (MIT, 2026-11-18); Microsoft.AspNetCore.Components.WebAssembly 11.0.0 (MIT, 2026-11-10); HelixToolkit.Maui and Evergine.MAUI not found (2026-11-26) | Android, iOS, Windows, macOS (README); Linux through an experimental backend; web through a separate Blazor UI |

## Criteria and weights (agreed with the owner before scoring)

Agreed 2026-11-26; the owner raised desktop UX to 3.

| Criterion | Weight | Source (QA-…) |
|---|---|---|
| One language covers Windows, Linux, browser and Android | 3 | QA-3, QA-9, ASR-5 |
| 3D room view with picking (in the toolkit or an embeddable engine) | 3 | QA-8, vision |
| Desktop UX: many floating windows, docking, shortcuts | 3 | vision "Familiarity", owner |
| Maturity and maintenance (releases, users, docs) | 2 | QA-9 |
| Licence fits (no copyleft, no paid runtime licence) | 2 | `scripts/check licenses` |
| UI testability (headless tests for the gates, e2e) | 2 | ASR-10, constitution III |

## Scores

Scores 1–5; weighted total out of 75. Scored from documentation on 2026-11-26; N1 and R1
re-scored with the DMX-9 measurements on 2026-11-27 (changed scores marked with an arrow).

| Option | One language (3) | 3D (3) | Desktop UX (3) | Maturity (2) | Licence (2) | Testability (2) | Weighted total | Reason |
|---|---|---|---|---|---|---|---|---|
| R1: egui/eframe | 4 | 5 | 4 | 3 | 5 | 4 | **63** | One codebase renders and picks on Linux, Windows and in Firefox (DMX-9), 160 fps or the monitor limit, 1.1 MB compressed download; built-in floating windows, egui_dock; on GNOME Wayland the window frame is drawn in egui (accepted by the owner for one look on every platform); 0.x releases with breaking changes; Android not tested |
| N1: Avalonia | 5→4 | 3→2 | 5 | 5 | 5 | 5 | **63** | Desktop 3D works on Linux (OpenGL) and Windows (ANGLE) with an input workaround; in the browser `OpenGlControlBase` does not run, so the 3D view is a second implementation in WebGL and JavaScript (DMX-9); 5.3 MB compressed download, interpreted .NET (2 ms geometry build against 0.03 ms), gen0 GC about once a second; docking (Dock.Avalonia), multi-window, system frame; headless test package |
| N2: Uno | 5 | 2 | 4 | 4 | 5 | 3 | **57** | All targets; Skia rendering, no 3D path found; testability not verified (ASSUMPTION) |
| K1: Compose | 4 | 3 | 3 | 4 | 5 | 4 | **56** | Web in Beta; 3D through a small engine (kool, 599 stars); no docking found |
| R2: Slint | 4 | 3 | 3 | 4 | 3 | 4 | **52** | Stable 1.x; 3D as a wgpu texture (`examples/wgpu_texture`); no docking found; royalty-free licence has conditions, GPLv3 otherwise |
| R3: Dioxus / Tauri | 4 | 4 | 3 | 3 | 5 | 2 | **53** | Webview UI; 3D through three.js in the webview (JavaScript accepted as a supporting language); headless testing not found (ASSUMPTION) |
| N4: Blazor + three.js | 4 | 5 | 3 | 3 | 5 | 5 | **62** | One Razor UI for desktop window, browser and Android (MAUI Blazor Hybrid); three.js is the 3D approach v1 proved; floating windows and docking built by hand as in v1 (ASSUMPTION: no docking library verified); desktop shell weak: Photino last released 2025-01-23, MAUI on Linux experimental; bUnit and Playwright for tests |
| R4: iced | 3 | 3 | 2 | 3 | 5 | 3 | **46** | No Android; last release 2025-12-07; no floating windows or docking found (ASSUMPTION) |
| F1: Flutter | 5 | 4 | 3 | 5 | 5 | 5 | **66** | Official Windows, Linux, web and Android targets; 3D through flutter_scene on every target (WebGL2 on the web), but on Flutter GPU, a preview API (ASSUMPTION), and one main maintainer; desktop multi-window and docking not verified (ASSUMPTION); widget tests run headless (ASSUMPTION) |
| N3: MAUI (XAML) | 2 | 2 | 3 | 3 | 5 | 3 | **43** | Linux only through an experimental backend "not officially supported by Microsoft"; the web needs a second UI in Blazor (3D there through three.js); no 3D package for MAUI XAML found, SkiaSharp is 2D. With the UI in Blazor Hybrid instead of XAML it becomes N4 |

## Spike results (DMX-9)

The same scene in both toolkits: a room of 8 m × 6 m × 3 m, 50 fixtures with translucent beam
cones rebuilt every frame (about 4,200 vertices), surface picking on the CPU, orbit and zoom.
Details in `spikes/dmx9/FINDINGS.md` on the spike branch.

| Build | Renders | fps | Frame p99 | Geometry build |
|---|---|---|---|---|
| egui, Linux desktop (165 Hz screen) | yes | 163–165 | 6.8–7.5 ms | 0.06 ms |
| egui, Firefox on Linux | yes | 164–172 | 7–10 ms | under 1 ms |
| egui, Windows 11 (60 Hz screen, WGL) | yes | 60 | 16.8–17.8 ms | 0.03–0.04 ms |
| Avalonia, Linux desktop | yes | 177–180 (frames drawn, above the screen limit) | 5.9–6.2 ms | 0.05–0.14 ms |
| Avalonia, Windows 11 (ANGLE) | yes | 60 | 16.9–17.6 ms | 0.05–0.07 ms |
| Avalonia `OpenGlControlBase`, Firefox | no: "current platform doesn't support OpenGL interop with the compositor" | — | — | — |
| Avalonia with a WebGL canvas in `NativeControlHost`, Firefox | yes | 164 | 8–10 ms | 2 ms |

- Both toolkits clear the target (30 fps with 50 fixtures) wherever they render.
- egui runs one implementation everywhere; the browser build differs only in its start function.
- Avalonia's browser path needs a JavaScript module for the WebGL draw calls, and input routed
  through Avalonia (its input layer captures the pointer), next to the OpenGL path on the desktop.
- Download: egui 4.9 MB raw, about 1.1 MB compressed; Avalonia 19.3 MB raw, 5.3 MB Brotli. The egui
  page loads faster (owner).
- Avalonia runs through XWayland: its process connects to the X11 socket and loads no Wayland
  library (checked 2026-11-30).
- egui on Android (emulator, API 37, 2026-11-30): builds without Gradle, 60 fps (emulator cap), tap
  and drag, rotation, pause and resume work; 5.5 MB arm64 APK.
- egui on a Fairphone 6 (Android 15, 120 Hz, 2026-11-30): 119.8 fps while touched (p99 9.7 ms), 60 fps
  when the phone saves power, start in 0.4 s, 73 MB. All controls, gestures, rotation and reopen work
  (owner). Heat over time is not measured. In landscape the room changes scale: the scene's camera
  fixes the vertical field of view.
- On GNOME Wayland egui gets no system frame; the owner accepts a frame drawn in egui on every
  platform (2026-11-27). It works on Linux and Windows, including snapping; custom icons later.

## Toolability (dev-standard gates)

Carried from [stack-toolability.md](stack-toolability.md): .NET 42 and Rust 43 out of 50. The .NET
profile is rendered only and unverified in dev-standard; Avalonia.Headless gives the UI tests a
place in `TEST_CMD`. egui_kittest does the same for egui.

## Evidence

- Avalonia publishes Avalonia.Desktop, Avalonia.Browser and Avalonia.Android at the same version (12.2.0, 2026-11-23), with Avalonia.Headless for tests and Dock.Avalonia for docking. — [verify-package nuget, 2026-11-26] (high)
- Avalonia's core contains `OpenGlControlBase` (`src/Avalonia.OpenGL/Controls/`) and its browser backend contains WebGL code (9 code hits in `src/Browser`). — [github.com/AvaloniaUI/Avalonia, code search, 2026-11-26] (medium: presence of code, not a working 3D scene)
- HelixToolkit.SharpDX targets DirectX and so Windows only; it does not cover Linux. — [verify-package nuget; package name, 2026-11-26] (medium)
- eframe "supports writing apps for Web, Linux, Mac, Windows, and Android"; the web demo runs in any browser with WebAssembly and WebGL. — [github.com/emilk/egui README, 2026-11-26] (high)
- egui ships a `custom_3d_glow` example of a 3D scene inside the UI; bevy_egui and three-d integrate with egui. — [github.com/emilk/egui, verify-package crates, 2026-11-26] (high)
- Slint renders a wgpu scene as a texture (`examples/wgpu_texture`); its royalty-free licence covers proprietary desktop, mobile and web apps, excludes embedded. — [github.com/slint-ui/slint, 2026-11-26] (high)
- iced lists Windows, macOS, Linux and the Web; no Android. — [github.com/iced-rs/iced README, 2026-11-26] (high)
- Compose Multiplatform lists Android, desktop and iOS, with Web in Beta. — [github.com/JetBrains/compose-multiplatform README, 2026-11-26] (high)
- Uno renders desktop through Skia and targets WebAssembly and mobile. — [github.com/unoplatform/uno README, 2026-11-26] (high)
- flutter_scene: "A complete 3D game engine for Flutter, built on Flutter GPU"; platforms "iOS, Android, macOS, Windows, Linux, and the web, where a built-in WebGL2 backend stands in for Impeller"; 1,047 stars, pushed 2026-11-26. — [github.com/bdero/flutter_scene README, 2026-11-26] (high for the claim, medium for maturity)
- three_js (Dart port of three.js) lists Android, Windows, web (WebGL2, with a script loaded from a CDN) and Linux (Ubuntu tested); 91 stars. — [github.com/Knightro63/three_js README, 2026-11-26] (high)
- .NET MAUI's README names Android, iOS, Windows and macOS. — [github.com/dotnet/maui README, 2026-11-26] (high)
- The MAUI Linux GTK4 backend comes from `dotnet/maui-labs` (243 stars): "This backend is experimental and will change between releases. It is not officially supported by Microsoft." It needs .NET 10, GTK 4 and WebKitGTK 6 for Blazor; the page lists no supported controls and says nothing on custom drawing, OpenGL, multiple windows or shortcuts. — [`learn.microsoft.com/en-us/dotnet/maui/developer-tools/platform-backends/linux-gtk4`, updated 2026-10-13, read 2026-11-26] (high)
- A MAUI host plus a Blazor web client means two UI codebases (XAML and Razor) unless the host uses Blazor Hybrid; 3D in Blazor runs through JavaScript interop to WebGL. — ASSUMPTION (medium)
- Photino wraps the system webview ("WebKit-based browser control for Windows, macOS and Linux"), Windows 10+ and Linux (tested with Ubuntu 18.04+); photino.NET 1,361 stars, last push 2026-03-26; last NuGet release 2025-01-23. — [github.com/tryphotino/photino.NET README, verify-package nuget, 2026-11-26] (high)
- three.js: 119,467 stars, pushed 2026-11-26; npm three 0.187.0 (MIT, 2026-10-30). — [github.com/mrdoob/three.js, verify-package npm, 2026-11-26] (high)
- A browser client built from the same Avalonia or egui UI downloads as a WebAssembly bundle of several megabytes; over the local network this is acceptable. — ASSUMPTION (medium)

## Evidence against the leading option

egui and Avalonia tie (63 each); the choice rests on one 3D implementation and one language with the
output engine, not on the total. Avalonia in the browser is measured without AOT. egui is immediate mode and 0.x: every release can break the
API, and a large UI with many panels, forms and lists is more work than in Avalonia's XAML with
data binding (ASSUMPTION: not built in the spike). Docking (egui_dock) and many floating windows
were not tested; the spike had one view. The window frame on GNOME Wayland is code the project
maintains. egui has no system look: it looks the same on every platform, which the owner wants,
but it does not follow system accessibility settings the way native toolkits do (ASSUMPTION).
On Android the egui scene runs on an emulator and a Fairphone 6 (2026-11-30), with one defect: winit 0.30 ignores the
activity's destroy event, so a reopen after Back hangs unless the app ends its process. Avalonia on
Android is not tested, so the Android part of the comparison is one-sided.

## Spike needed?

Done: DMX-9 (see "Spike results"). Both toolkits passed on the desktop; only egui passed in the
browser with its own 3D path.

## Recommendation (confidence: medium)

**R1: Rust with egui** (63) for the host and the browser client: one implementation of the 3D view
on Linux, Windows and in the browser, a small download, and the same language as the output engine
and audio. **N1: .NET with Avalonia** (63, a tie) is strong on the desktop but needs a second 3D
implementation in JavaScript for the browser. **N4: Blazor with three.js** (62) keeps v1's 3D
approach with a weak desktop shell. The owner dropped Dart/Flutter and MAUI (2026-11-26).
Confidence stays medium: a full UI with many windows and forms was not built in either toolkit.

## Open questions

- Many floating windows, docking (egui_dock) and text-heavy panels next to the 3D view in egui.
- Android: text input, USB host, heat over a long show; and an activity the system destroys while the
  process lives (winit 0.30 ignores it). Not needed for the first release.
- Size and start time of the browser client on a phone over the local network.
- Picking fixtures (the spike picks surfaces) and the beam look at venue scale.
