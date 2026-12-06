# Spike DMX-11: option C of ADR 0003 with a simulated interface

- **Date**: 2026-12-06
- **System**: Fedora 44, kernel 7.2.11, AMD Ryzen AI 7 350 (16 threads), Rust 1.100.0, serial2 0.2.39
- **Interface**: simulated, a pseudo terminal pair; the `device` process answers `G` to block
  writes and `B1` like the DMX4ALL interface and logs the time each arrives
- **Run**: `cargo build --release --offline && ./target/release/dmx11-spike run 10`

## Set-up

Four processes, as in option C: `host` sends a requested frame of 64 channels at 44 Hz over TCP on
localhost; `output` owns the port, checks each frame (stand-in: every value at most 200) and writes
it with an acknowledged block write; its output loop writes a heartbeat byte to the supervisor
after every tick; `supervisor` starts `output`, and on a closed heartbeat pipe (crash) or 250 ms of
silence (hang) ends it, waits until it has exited, opens the port and sends `B1`. A hang is
`SIGSTOP`; a stuck output loop is a loop that stops while the process lives.

The time is from the failure to `B1` arriving at the simulated interface. "Frames after B1" counts
block writes that arrived in the 300 ms after `B1`.

## Results, 10 runs per failure

| Failure | Who sends `B1` | B1 in | Min | Median | Max | Frames after B1 |
|---|---|---|---|---|---|---|
| Host crash (`SIGKILL`) | output process, on the closed connection | 10/10 | 0.3 ms | 0.6 ms | 22.7 ms | 0 |
| Host hang (`SIGSTOP`) | output process, after 250 ms silence | 10/10 | 250.3 ms | 273.0 ms | 273.5 ms | 0 |
| Host stopped (clean stop request) | output process | 10/10 | 22.8 ms | 23.2 ms | 23.5 ms | 0 |
| Output process crash (`SIGKILL`) | supervisor, after ending it and opening the port | 10/10 | 1.7 ms | 4.3 ms | 6.2 ms | 0 |
| Output process hang (`SIGSTOP`) | supervisor | 10/10 | 252.1 ms | 253.8 ms | 255.8 ms | 0 |
| Output loop stuck, process alive | supervisor | 10/10 | 251.7 ms | 253.1 ms | 255.7 ms | 0 |

A second run of all 60 gave the same picture; every supervisor `B1` was acknowledged (30/30).

Process hop host to output process (TCP on localhost, 441 messages in 10 s): median 53 µs, p99
201 µs, max 230 µs; output loop 441 ticks, 0 late. A write and acknowledgement of 64 channels on
the Mini-USB takes 18.9 ms (DMX-7), so the hop adds about 0.3 % to an update.

## Findings

- Every failure reaches `B1` well within 1 s: the longest is 273.5 ms, a host hang.
- The time is the detection silence plus at most one output tick (22.7 ms at 44 Hz): the output
  process checks for silence once per tick, which explains the two clusters of the host hang
  (about 250 ms and about 273 ms) and the 22.7 ms outlier of the host crash.
- The slow path of option C (supervisor ends the output process, waits for the exit, opens the
  port, sends `B1`) takes 2 to 6 ms beyond detection with a pseudo terminal.
- A heartbeat written by the output loop catches a stuck loop in a live process: 10/10.
- No frame reached the interface after `B1` in any run.
- The process hop costs well under 1 ms per update and caused no late tick.

## What this does not show

- The FTDI driver: how long Linux and Windows take to end a process with a pending write to the
  Mini-USB and free the port. A pseudo terminal has no such wait; this needs the Mini-USB.
- Windows: the spike uses `SIGSTOP`, `kill` and `/proc`; a Windows port needs `TerminateProcess`
  and another way to hang a process.
- A hang inside a kernel wait (a write that does not return); `SIGSTOP` stands in for a hang in
  user code.
- Load: the runs had an idle machine; the 3D view and audio of the host were not running.
- That the lights go dark: needs a fixture on the Mini-USB.
