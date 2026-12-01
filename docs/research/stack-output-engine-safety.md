# Stack research: DMX output, show engine and safety enforcement

- **Concern**: C-1, C-2, C-3 (drivers: QA-1, QA-2, QA-4, QA-8, ASR-1, ASR-2, ASR-3, ASR-4, ASR-7)
- **Issue**: DMX-4
- **Date**: 2026-11-26
- **Question**: Which language (C#/.NET, Rust, Dart) best drives the DMX4ALL interface at up to 44 Hz with low jitter, merges show sources into one frame, and enforces one safety check with a safe state on failure?
- **Time-box**: 1 day
- **Status**: answered
- **Sources**: spike DMX-7, `spikes/dmx7/FINDINGS.md` on `spike/DMX-7-dongle-throughput` (Linux 2026-11-26, Windows 2026-11-27); github.com/dotnet/runtime `src/libraries/System.IO.Ports/src/System/IO/Ports` (Unix and Windows sources, read 2026-11-26); github.com/serialport/serialport-rs README (read 2026-11-26); github.com/alexheretic/spin-sleep README (read 2026-11-26); v1 `docs/DMX4ALL_PROTOCOL.md`, github.com/s-kroonen/DMX-Controller (read 2026-11-26); [stack-toolability.md](stack-toolability.md)
- **Verified**: `scripts/verify-package`, 2026-11-26: nuget System.IO.Ports 11.0.0 (MIT, 2026-11-10); nuget RJCP.SerialPortStream 3.0.5 (MS-PL, 2026-03-26); nuget System.Management 11.0.0 (MIT, 2026-11-10); crates serialport 4.10.1 (MPL-2.0, 2026-09-08); crates tokio-serial 5.5.0 (MIT, 2026-06-15); crates serial2 0.2.39 (BSD-2-Clause OR Apache-2.0, 2026-10-26); pub libserialport 0.3.0+1 (LGPL-3.0, 2022-08-27); pub flutter_libserialport 0.6.0 (MIT, 2025-08-01); nuget Microsoft.Extensions.TimeProvider.Testing 11.0.1 (MIT, 2026-11-21); nuget TngTech.ArchUnitNET 0.13.5 (Apache-2.0, 2026-10-26); nuget NetArchTest.Rules 1.3.2 (licence not stated, last release 2021-05-23); crates spin_sleep 1.3.3 (Apache-2.0, 2025-09-06); crates tokio 1.54.1 (MIT, 2026-10-21); crates mock_instant 0.6.1 (0BSD, 2026-06-08); pub fake_async 1.3.3 (Apache-2.0, 2025-01-28)
- **Re-check by**: 2027-02-24

## Question

The output sends changed channels to the DMX4ALL interface at a configurable rate up to 44 Hz and
lowers the rate when acknowledgements fall behind (ASR-1). Live control, cues, effects and sound
merge into one frame (ASR-7). Every value passes one safety check on the output side, and a
failure leads to blackout (ASR-3, ASR-4). Which language does this best?

## Previous version (remakes)

v1 used Python with pyserial: acknowledged block writes of changed runs, a slow full refresh of
the low channels, blackout release on connect, a read-back endpoint. The aim path ran a ray/box
test against safety zones. Throughput, jitter and failure behaviour were never measured; whether
every output path passed the safety check was never proven.

## Options

| Option | Package(s) verified (version, last release, licence, checked on) | Notes |
|---|---|---|
| .NET | System.IO.Ports 11.0.0; System.Management 11.0.0; TimeProvider.Testing 11.0.1; ArchUnitNET 0.13.5 (2026-11-26) | Serial from Microsoft on Windows and Unix |
| Rust | serialport 4.10.1 (MPL-2.0) or serial2 0.2.39; spin_sleep 1.3.3; tokio 1.54.1; mock_instant 0.6.1 (2026-11-26) | No garbage collector; crate graph as boundary |
| Dart | flutter_libserialport 0.6.0 over libserialport (LGPL-3.0); fake_async 1.3.3 (2026-11-26) | Only while Flutter stays in the comparison |

## Criteria and weights (agreed with the owner before scoring)

Agreed 2026-11-26.

| Concern | Criterion | Weight | Source (QA-…) |
|---|---|---|---|
| C-1 | Serial library maturity on Windows and Linux | 3 | QA-4 |
| C-1 | Control over timing and acknowledgements | 3 | QA-1, ASR-1 |
| C-1 | Port discovery and reconnect (FTDI VID/PID, hot-plug) | 2 | QA-4 |
| C-1 | Testable without hardware (simulator, fake port) | 2 | ASR-10 |
| C-2 | Timer precision and jitter on Windows and Linux | 3 | QA-1, ASR-1 |
| C-2 | Predictable latency (no long garbage-collection pauses) | 3 | QA-1, ASR-2 |
| C-2 | Concurrency model for UI, engine, audio and network | 2 | QA-8 |
| C-2 | Testability of timing (fake clock) | 2 | ASR-10 |
| C-3 | Compile-time guarantees that no other path reaches the hardware | 3 | QA-2, ASR-3 |
| C-3 | Failure handling (crash of a show source, lost port, watchdog) | 3 | QA-2, ASR-4 |
| C-3 | Safety tests in the gates (`scripts/check safety`) | 2 | constitution VII |
| C-3 | Architecture test support (`ARCH_CMD`) | 2 | ASR-3 |

## Scores

Scores 1–5; each concern out of 50.

Scored from documentation on 2026-11-26, re-scored with the DMX-7 measurements on 2026-11-27
(changed sub-scores marked with an arrow).

| Option | C-1 | C-2 | C-3 | Reason |
|---|---|---|---|---|
| Rust | **46** (4→5, 5, 4, 4) | **46** (4→5, 5, 4, 4) | **45** (5, 4, 5, 4) | serial2 holds 44 Hz with acknowledged writes on Linux and Windows without a fault (DMX-7); serialport-rs, which asks for Windows maintainers, is not needed; `thread::sleep` plus a short spin wakes within 0.42 ms on Linux and 0.09 ms on Windows; no GC; a crate that is the only owner of the port, with a checked-frame type, makes other paths a compile error; safety tests verified in the profile |
| .NET | **41** (5, 4, 3, 4) | **35** (3→2, 3, 5, 5) | **42** (4, 4, 4, 5) | System.IO.Ports holds 44 Hz on Linux, with write and acknowledgement as fast as Rust; on Windows `Thread.Sleep` follows the 15.6 ms timer tick and the loop misses about half of its deadlines in both wait modes (DMX-7); a fix through `timeBeginPeriod` or a high-resolution waitable timer is not measured; no GC ran in the tests, allocation pressure not measured; `GetPortNames` gives names only (ASSUMPTION: VID/PID through WMI and sysfs); FakeTimeProvider; assembly boundaries and ArchUnitNET |
| Dart | **29** (2, 3, 4, 3) | **29** (2, 3, 3, 4) | **28** (2, 4, 3, 2) | Not re-scored (dropped by the owner, 2026-11-26). Serial through a C library (LGPL-3.0, last release 2022) over FFI; event-loop timers (ASSUMPTION: millisecond precision); library privacy is the only boundary |

Sub-scores in brackets follow the criteria order of the table above.

## Spike results (DMX-7)

Measured on the DMX4ALL Mini-USB (firmware V3.36) with probes in Rust (serial2 0.2.39) and .NET
(System.IO.Ports 11.0.0) on Fedora Linux 44 and Windows 11; details in `spikes/dmx7/FINDINGS.md`
on the spike branch.

| Measurement | Linux | Windows |
|---|---|---|
| Write + acknowledgement, FTDI latency timer 16 ms (default) | 16 ms up to 39 channels, 32 ms at 64, 48 at 128, 80 at 255 | same |
| Write + acknowledgement, latency timer 1 ms | wire time plus about 1 ms: 12.0 ms at 39 channels, 18.9 ms at 64, 68.9 ms at 255 | same |
| Rust loop at 44 Hz, 39 and 64 channels, timer 1 ms | 44.0 Hz, 0 overruns | 44.0 Hz, 0 overruns |
| .NET loop at 44 Hz, 39 channels, timer 1 ms | 44.0 Hz, 0 overruns, no GC | 42.8 Hz, about half the deadlines missed, wake late by up to 14 ms, no GC |
| Visual sweep of a moving head, 44 Hz, 16-bit pan | smooth in both languages | smooth in both languages |

- The 38400-baud line limits throughput: about 80 changed channels per update at 44 Hz, a full
  universe (512 channels) in about 140 ms. The output engine sends changed channels only and lowers
  the rate when the frame grows (ASR-1 holds for live use of one venue: the v1 venue uses 39
  channels).
- The FTDI latency timer (16 ms by default) rounds every acknowledgement up to a 16 ms step; at
  44 Hz it costs a frame in two. The host sets or checks it at start (Device Manager on Windows,
  sysfs on Linux, or FTDI D2XX `FT_SetLatencyTimer`): a stack-independent task for the output layer.
- `N?` answers `047` after power-up and `162` after a block that ended at slot 162: it reports the
  highest slot written, not a frame size limit (ASSUMPTION from two readings).

## Toolability (dev-standard gates)

Rust: `SAFETY_TEST_CMD` filters tests named `safety` (verified 2026-11-24). .NET: `Category=Safety`
(profile unverified). Dart: `--tags safety` (profile unverified). `ARCH_CMD`: ArchUnitNET for .NET;
for Rust the workspace crate graph does most of the work, with `cargo deny` bans for dependencies
(ASSUMPTION: no dedicated architecture test needed).

## Evidence

- The DMX4ALL interface "generates the DMX512 signal itself and holds the last value of every slot". After a crash of the process that holds the port, the lights stay in their last state. — [v1 `docs/DMX4ALL_PROTOCOL.md`, read 2026-11-26] (high)
- Blackout is a device command (`B1`); any process that opens the port can send it. — [same] (high)
- At 38400 baud 8N1 about 3,840 bytes per second pass; at 44 Hz that is about 87 bytes per update, including the 4-byte block header and the acknowledgement. — [spike DMX-7, measured 2026-11-26: 44 Hz holds up to 64 channels per update, 128 channels reach 27.9 Hz] (high)
- System.IO.Ports ships Unix sources (`SerialPort.Unix.cs`, `SerialStream.Unix.cs`) next to the Windows ones. — [github.com/dotnet/runtime, read 2026-11-26] (high)
- serialport-rs provides "blocking I/O interface and port enumeration on POSIX and Windows"; Linux enumeration relies on libudev; the README asks for maintainers, especially for Windows. — [serialport-rs README, read 2026-11-26] (high)
- spin_sleep exists because "`thread::sleep` isn't always very accurate, and this accuracy varies on platform and state". — [spin-sleep README, read 2026-11-26] (high)
- The default Windows timer resolution is about 15.6 ms unless raised, which is coarser than a 22.7 ms update period needs. — [spike DMX-7, Windows 2026-11-27: the .NET loop wakes up to 14 ms late with `Thread.Sleep`; Rust's `thread::sleep` uses a high-resolution waitable timer and wakes within 0.09 ms] (high)
- NetArchTest.Rules had its last release in 2021; ArchUnitNET is active. — [verify-package nuget, 2026-11-26] (high)

## Evidence against the leading option

The .NET miss on Windows comes from the default timer tick, not from the serial path: write and
acknowledgement match Rust, and raising the timer resolution or a high-resolution waitable timer
is the usual fix (not measured). With that fix, C-2 for .NET returns to about 38. The DMX-7 loops
allocate little; an engine that merges cues, effects and sound allocates more, and neither
language was measured under that load. serial2 0.2.x is a 0.x crate with one main maintainer
(ASSUMPTION from the version line). The compile-time guarantee for C-3 holds only if the
architecture keeps the port inside one crate; .NET reaches most of it with assembly boundaries
and ArchUnitNET.

## Spike needed?

Done: DMX-7 (see "Spike results"). A .NET rerun with a raised timer resolution is left out (owner,
2026-11-30): a fix raises C-2 to about 38 and leaves the order of the options unchanged. The limit for ASR-1 sits in the interface and the FTDI latency
timer, the same for every language. A second question for the stack layer, not the language: a
supervisor that blacks out the interface when the main process dies (ASR-11).

## Recommendation (confidence: high)

**Rust** for the output, the engine and safety enforcement (46, 46, 45): the measured loop holds
44 Hz on both systems once the FTDI latency timer is at 1 ms; at the 16 ms default it reaches
about 41.7 Hz at 39 channels, with half the updates late. **.NET** is adequate (41, 35, 42) once the Windows timer
resolution is raised, which the spike did not prove. **Dart** is weak for all three. Whatever the
language, ASR-11 needs a supervisor outside the main process, because the interface holds its
last values: it reopens the port and sends blackout when the main process stops.

## Open questions

- Does the NanoDMX hold last values the same way, and does it offer a timeout or watchdog?
- ASR-11 with a hung host: the host still holds the port and Windows opens serial ports exclusively
  (ASSUMPTION: not tested). Either the supervisor ends the host before it opens the port, or the
  supervisor owns the port. Decided in the safety design, before output code.
- Pipelined writes (next block before the acknowledgement) and the engine under allocation load.
- Setting the FTDI latency timer from the application on both systems (output layer, DMX-5).
