# Who can open the DMX interface port while another process holds it, and how fast is it freed

- **Issue**: DMX-11
- **Date**: 2026-12-05
- **Question**: When the host crashes or hangs while it holds the serial port of the DMX4ALL interface, can a second process open the port and send blackout, on Windows and on Linux, and what does the operating system do with the port of a process that is ended?
- **Time-box**: 4h
- **Status**: answered
- **Sources**: learn.microsoft.com/windows/win32/devio/communications-resource-handles (read 2026-12-05); learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess (read 2026-12-05); learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew (read 2026-12-05); serial2 0.2.39 source, `src/sys/unix/mod.rs` and `src/sys/windows/mod.rs` (read 2026-12-05); spike DMX-11, `spikes/dmx11/FINDINGS.md` on `spike/DMX-11-port-owner-hang` (Fedora, 2026-12-06); [stack-output-engine-safety.md](stack-output-engine-safety.md)
- **Verified**: no package added; serial2 0.2.39 is the version verified in [stack-output-engine-safety.md](stack-output-engine-safety.md) (2026-11-26)
- **Re-check by**: 2027-03-05

## Findings

- Windows opens a communications resource for exclusive access only: "The fdwShareMode parameter must be zero, opening the resource for exclusive access", and "If the specified resource is currently being used by another process, CreateFile fails." A hung host that holds the port blocks every other process from it. ([communications resource handles](https://learn.microsoft.com/windows/win32/devio/communications-resource-handles), read 2026-12-05) (confidence: high)
- `TerminateProcess` "is asynchronous; it initiates termination and returns immediately"; it "requests cancellation of all pending I/O. The terminated process cannot exit until all pending I/O has been completed or canceled." The port is free only after the ended process has exited; waiting on the process handle shows when. ([TerminateProcess](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess), read 2026-12-05) (confidence: high)
- How long the FTDI driver takes to cancel a pending write on Windows is not documented. ASSUMPTION: well under 1 s; the spike measures it.
- serial2 0.2.39 opens a port on Linux with `O_NONBLOCK | O_NOCTTY` and without `TIOCEXCL`. A second process can open the same `tty` device while the host holds it, and both can write; their bytes can interleave inside a DMX4ALL block. (serial2 source, read 2026-12-05) (confidence: high)
- serial2 0.2.39 opens a port on Windows through `std::fs::OpenOptions` with `FILE_FLAG_OVERLAPPED`; the exclusive rule of the driver applies whatever share mode the call passes. (serial2 source, read 2026-12-05) (confidence: medium: the share mode passed is the Rust standard library default, the refusal comes from the communications driver)
- On Linux, `SIGKILL` cannot be caught or ignored; a process inside an uninterruptible kernel wait exits only when that wait ends. ASSUMPTION: a write to the `ftdi_sio` driver ends on `SIGKILL`, so a killed host frees the port within milliseconds; the spike measures it.
- The DMX4ALL interface generates the DMX signal itself and holds the last value of every slot; blackout is the device command `B1`, which any process that opens the port can send. ([stack-output-engine-safety.md](stack-output-engine-safety.md)) (confidence: high)
- Whether the DMX4ALL Mini-USB has a timeout or watchdog that darkens its output when the computer stops sending is not known (open point of [stack-output-engine-safety.md](stack-output-engine-safety.md)).
- ASSUMPTION: the USB bus powers the Mini-USB. A pulled USB cable stops the DMX signal. Each fixture then applies its own behaviour on signal loss (hold the last values or go dark, set in the fixture menu).
- Spike DMX-11 (option C, simulated interface on a pseudo terminal, Fedora 44, 10 runs per failure, 2026-12-06): every failure reaches `B1` within 1 s, longest 273.5 ms; no frame reaches the interface after `B1`. ([FINDINGS.md](https://github.com/s-kroonen/DMX-Studio/blob/spike/DMX-11-port-owner-hang/spikes/dmx11/FINDINGS.md)) (confidence: high for the simulated interface)

  | Failure | Sends `B1` | Median | Longest |
  |---|---|---|---|
  | Host crash | output process | 0.6 ms | 22.7 ms |
  | Host hang | output process | 273.0 ms | 273.5 ms |
  | Host stopped | output process | 23.2 ms | 23.5 ms |
  | Output process crash | supervisor | 4.3 ms | 6.2 ms |
  | Output process hang | supervisor | 253.8 ms | 255.8 ms |
  | Output loop stuck, process alive | supervisor | 253.1 ms | 255.7 ms |

- The time is the detection silence (250 ms) plus at most one output tick (22.7 ms at 44 Hz). Ending the output process, waiting for its exit, opening the port and sending `B1` adds 2 to 6 ms with a pseudo terminal. (spike DMX-11) (confidence: high)
- A heartbeat written by the output loop catches a stuck loop in a live process, 10 of 10 runs. (spike DMX-11) (confidence: high)
- The hop from host to output process over TCP on localhost costs a median 53 µs and at most 230 µs; 441 output ticks at 44 Hz ran with 0 late. (spike DMX-11) (confidence: high)

## Options and trade-offs

See [ADR 0003](../decisions/0003-supervisor-and-port-ownership.md): the supervisor ends the host
and then opens the port (A), the supervisor owns the port and relays frames (B), or an output
process owns the port and the safety check (C).

## Recommendation

On Windows a process that is not the port owner can reach the interface only after the owner has
exited, so every option needs the owner to exit or to be the process that watches. On Linux a
second process can always open the port, which makes Linux more permissive than Windows: the
design treats both as exclusive and ends the owner before another process writes.

## Open points

- Time from `TerminateProcess` or `SIGKILL` to a free port with a pending FTDI write, per system: needs the Mini-USB.
- The spike on Windows: `TerminateProcess` and a way to hang a process in place of `SIGSTOP`.
- A hang inside a kernel wait, and the times under the load of the 3D view and audio.
- A timeout or watchdog in the DMX4ALL firmware (manufacturer documentation or a test with the Mini-USB).
- Power source of the Mini-USB and the signal-loss setting of each fixture in use.
