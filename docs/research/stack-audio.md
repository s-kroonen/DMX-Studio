# Stack research: audio capture and analysis

- **Concern**: C-8 (drivers: QA-1, QA-3)
- **Issue**: DMX-4
- **Date**: 2026-11-26
- **Question**: Which language (C#/.NET, Rust, Dart) captures microphone, line-in and loopback audio on Windows and Linux with low latency, and analyses band levels, beat and BPM?
- **Time-box**: 4h
- **Status**: answered
- **Sources**: spike DMX-8, `spikes/dmx8/FINDINGS.md` on `spike/DMX-8-audio-loopback` (Linux and Windows, 2026-11-27); github.com/RustAudio/cpal README and code search in `src/host` (read 2026-11-26); github.com/LSXPrime/SoundFlow README (read 2026-11-26); v1 README "Sound-to-light", github.com/s-kroonen/DMX-Controller (read 2026-11-26)
- **Verified**: `scripts/verify-package`, 2026-11-26: nuget NAudio 3.3.0 (MIT, 2026-10-19); nuget NAudio.Wasapi 22.0.0 (MIT, release date not given); nuget SoundFlow 1.4.2 (licence not stated by the registry; repository MIT, 529 stars, pushed 2026-10-22); nuget PortAudioSharp2 1.0.6 (licence not stated, 2025-10-16); nuget ManagedBass 4.0.2 (licence not stated, 2025-10-03; wraps the proprietary BASS library, ASSUMPTION); nuget FftSharp 2.2.0 (MIT, 2024-11-16); nuget MathNet.Numerics 5.0.0 (MIT, 2022-04-03); crates cpal 0.18.2 (Apache-2.0, 2026-08-16); crates rustfft 6.4.1 (MIT OR Apache-2.0, 2025-09-18); crates realfft 3.5.1 (MIT, 2026-10-26); crates pipewire 0.10.1 (MIT, 2026-08-19); crates libpulse-binding 2.30.1 (MIT OR Apache-2.0, 2025-04-19); crates aubio-rs 0.2.0 (GPL-3.0, 2021-04-30); pub fftea 1.5.0+1 (Apache-2.0, 2024-07-14); pub flutter_audio_capture 1.1.12 (MIT, 2025-12-28); pub record 7.2.0 (BSD-3-Clause, 2026-11-11)
- **Re-check by**: 2027-02-24

## Question

Sound-to-light (basic) is in the first release: input and loopback capture, level and band meters,
beat detection, BPM and tap tempo (vision). Which language does capture and analysis on Windows
and Linux?

## Previous version (remakes)

v1 captured through PyAudioWPatch (WASAPI loopback) on Windows only; Linux capture did not exist.
The analysis (auto-gain, bass/mid/high bands, beat recogniser, BPM, tap tempo) and the six effects
worked at events and are worth keeping as behaviour.

## Options

| Option | Package(s) verified (version, last release, licence, checked on) | Notes |
|---|---|---|
| .NET | NAudio 3.3.0 (Windows WASAPI, loopback); SoundFlow 1.4.2 (miniaudio, cross-platform); FftSharp 2.2.0 (2026-11-26) | SoundFlow covers both systems in DMX-8 (WASAPI loopback, Linux monitor source); NAudio not needed |
| Rust | cpal 0.18.2 (WASAPI, ALSA, PulseAudio, PipeWire, JACK); realfft 3.5.1, rustfft 6.4.1 (2026-11-26) | One capture library; beat detection written for the project (aubio-rs is GPL-3.0 and stale) |
| Dart | record 7.2.0, flutter_audio_capture 1.1.12; fftea 1.5.0+1 (2026-11-26) | Microphone capture; no desktop loopback found |

## Criteria and weights (agreed with the owner before scoring)

Agreed 2026-11-26.

| Criterion | Weight | Source (QA-…) |
|---|---|---|
| Loopback capture on Windows (WASAPI) and Linux (PipeWire or PulseAudio) | 3 | QA-3, vision |
| Low latency from sound to beat event | 3 | QA-1 |
| DSP library quality (FFT, onset or beat detection) | 2 | vision |
| Licence fits | 2 | `scripts/check licenses` |

## Scores

Scores 1–5; weighted total out of 50.

Scored from documentation on 2026-11-26, re-scored with the DMX-8 measurements on 2026-11-27
(changed scores marked with an arrow).

| Option | Loopback (3) | Latency (3) | DSP (2) | Licence (2) | Weighted total | Reason |
|---|---|---|---|---|---|---|
| Rust | 4→5 | 5 | 4 | 5 | **48** | cpal captures WASAPI loopback on Windows and the monitor source on Linux (DMX-8); tone to onset 2.7 ms on Linux with the PipeWire host at 64 frames, 22 ms on Windows shared mode; no GC; realfft active; beat detection by hand |
| .NET | 3→4 | 4→3 | 3 | 5 | **37** | SoundFlow captures both systems from one library (DMX-8); its delay stops at about 21 ms on Linux (PulseAudio protocol) and 28 to 30 ms on Windows, whatever period is requested; no GC ran; it reports the wrong backend name on both systems; FFT libraries last released 2022 and 2024 |
| Dart | 1 | 3 | 3 | 5 | **28** | Not re-scored (dropped by the owner, 2026-11-26). Packages found capture the microphone; no desktop loopback found (ASSUMPTION) |

## Spike results (DMX-8)

A probe per language plays a 20 ms 1 kHz burst every 500 ms and captures it back through loopback;
the delay runs from the output callback that writes the burst to the capture callback that sees it.
Medians, 15 s per run; details in `spikes/dmx8/FINDINGS.md` on the spike branch.

| Probe | Linux (PipeWire 1.6.9, null sink monitor) | Windows 11 (WASAPI shared mode, loopback) |
|---|---|---|
| Rust, cpal PipeWire host | 32.3 ms default, 8.2 ms at 256 frames, 4.5 ms at 128, 2.7 ms at 64 | — |
| Rust, cpal PulseAudio host | 18.7 ms at 256 and 128 frames; about 400 ms with default buffers | — |
| Rust, cpal WASAPI | — | 22.0 ms at every requested size (480-frame device period) |
| .NET, SoundFlow | 46.2 ms default, 24.8 ms at 256 frames, 21.3 ms at 64 | 28.0 to 30.0 ms on a headset, 50 ms through a virtual mixer (SteelSeries Sonar) |

- Every result except the default-buffer cases stays near or below one 44 Hz DMX frame
  (22.7 ms) once the buffer is set; only cpal's PipeWire host goes below 10 ms.
- An engine sets the buffer size explicitly: cpal's PulseAudio host defaults to a 2 s output fill
  and 170 ms capture blocks.
- cpal on Windows reports one capture overrun at the start of each run (cause open).
- A virtual mixer in the output chain adds its own delay (about 20 ms for Sonar): the venue setup
  matters more than the language there.

## Toolability (dev-standard gates)

Same as [stack-toolability.md](stack-toolability.md). The analysis code (bands, beat, BPM) is pure
computation and testable with recorded samples in every option; capture needs a manual or spike
check per platform.

## Evidence

- cpal backends: Linux ALSA with JACK, PipeWire and PulseAudio optional; Windows WASAPI with ASIO and JACK optional; ALSA development files needed to build on Linux. — [cpal README, read 2026-11-26] (high)
- cpal code search: "loopback" in `src/host/wasapi/device.rs`; "monitor" in `src/host/pulseaudio/stream.rs` and in the PipeWire host. — [github.com/RustAudio/cpal, read 2026-11-26] (medium: code presence, not behaviour)
- SoundFlow: cross-platform (Windows, macOS, Linux, Android, iOS, FreeBSD) on the miniaudio backend, with FFT spectrum analysis and level metering. — [SoundFlow README, read 2026-11-26] (high for the claim)
- aubio-rs is GPL-3.0 with its last release in 2021: not an option under the licence gate. — [verify-package crates, 2026-11-26] (high)
- v1 beat detection and band analysis were written for the project, not taken from a library. — [v1 README "Sound-to-light", read 2026-11-26] (medium)

## Evidence against the leading option

The Linux comparison mixes backends: Rust on native PipeWire (2.7 ms) against .NET on the PulseAudio
layer (21 ms). On the PulseAudio layer Rust measures 18.7 ms, so most of the gap comes from the
backend. Linux runs use a silent null sink, not a speaker output. The owner accepts PipeWire as the
Linux backend (2026-11-30). The latency gap is smaller than the Linux numbers suggest: on Windows, the venue system, Rust is
22 ms against 28 to 30 ms for .NET, under half a DMX frame apart. The low Linux numbers need cpal's
PipeWire host, which adds `pipewire-devel` and `clang` to the build. On Linux, loopback depends on
the sound server exposing a monitor source, which differs per setup. Beat detection is written for
the project in either language; the analysis cost per block is not measured.

## Spike needed?

Done: DMX-8 (see "Spike results").

## Recommendation (confidence: high)

**Rust with cpal** (48) for capture, with the PipeWire host on Linux and WASAPI on Windows, and
realfft for analysis; beat detection written for the project as in v1. **.NET with SoundFlow** (37)
works on both systems from one library, about 6 ms slower on Windows and 18 ms slower on Linux.
**Dart** lacks desktop loopback.

## Open questions

- The capture overrun at the start of each cpal run on Windows: start-up only, or steady state?
- WASAPI exclusive mode or `IAudioClient3` low-latency periods below 10 ms on Windows.
- Analysis cost per block (bands, onset, BPM) on top of the capture.
- Browser and phone microphone (Next tier): capture in the client and send levels to the host, or stream audio?
