# 0003: Supervisor and ownership of the interface port

- **Status**: accepted
- **Date**: 2026-12-05
- **Deciders**: s-kroonen
- **Issue**: DMX-11

## Context and problem

The DMX4ALL interface generates the DMX signal itself and holds the last value of every slot.
When the process that drives it stops sending, the lights stay as they are: a moving head keeps
its position and a strobe keeps flashing. Blackout is a device command (`B1`) that only a process
holding the port can send. QA-2 asks for blackout within 1 s after an error, a lost connection or
a stopped process; ASR-11 asks for a supervisor outside the main process to do it.

A crashed host frees the port. A hung host keeps it: on Windows no other process can open a port
that a process holds, and on Linux a second process can open it but its bytes can interleave with
those of the host ([safety-port-ownership.md](../research/safety-port-ownership.md)). Without a
decision the output code (DMX-10, DMX-14) has no owner for the port and no answer for a hung host.

## Decision drivers

- **Constitution VII, QA-2, ASR-4, ASR-11**: blackout within 1 s after a host crash, hang or stop;
  a defined safe state for every failure; a person decides every safety choice.
- **ASR-3**: no frame reaches the interface without the safety check, enforced on the side that
  talks to the hardware.
- **QA-1, ASR-1**: 44 Hz with acknowledged writes; one write and acknowledgement of 64 channels
  takes 18.9 ms with the FTDI latency timer at 1 ms (DMX-7).
- **AGENTS.md section 7**: only `crates/output` opens the port; `apps/supervisor` stays small and
  depends only on `crates/output`.
- **Platforms**: Windows and Linux behave the same towards the operator.
- **QA-9**: one maintainer; the fewest moving parts that meet the drivers.

## Hang detection, common to every option

A process can hang while its threads are alive, so a check that the process exists does not find
a hang. The watched process sends a heartbeat that the output loop itself produces after each
frame it completes (or each idle tick when nothing changes), over a local pipe or socket. The
watcher counts a hang after a set silence; the start value proposed here is 250 ms, about 11
missed updates at 44 Hz. The budget of 1 s then holds 250 ms detection, the time to end the
process and free the port (measured by the spike), opening the port and one `B1` write with its
acknowledgement (about 16 ms).

## Options considered

### Option A: the supervisor ends the host, then opens the port

The host holds the port and runs the output loop with the safety check in-process, as
AGENTS.md section 7 describes. A small supervisor watches the heartbeat. On a crash or a hang it
ends the host (`TerminateProcess` on Windows, `SIGKILL` on Linux), waits until the host has exited,
opens the port and sends `B1`.

- Good: the output loop has no process hop; the frame type from `crates/safety` reaches
  `crates/output` inside one process, so ASR-3 holds at compile time.
- Good: the supervisor holds no venue data and no safety rules; it stays small, as AGENTS.md asks.
- Good: matches the crate graph and the rules that exist.
- Bad: a hung host loses unsaved work, because the supervisor ends it. A hang is a fault in any
  case; the venue save of DMX-12 keeps the last saved venue loadable.
- Bad: the time from ending the host to a free port depends on the operating system and the FTDI
  driver; Windows cancels pending I/O before the process exits. The spike measures it.
- Bad: on Linux the port has no exclusive lock, so another program can write to it alongside the
  host. ASSUMPTION: acceptable, because the operator controls what runs on the venue laptop.

### Option B: the supervisor owns the port and relays frames

The supervisor opens the port at start and keeps it. The host runs the engine and the safety check
and sends each checked frame over a local pipe or socket; the supervisor writes it and reports the
acknowledgement. When frames and heartbeats stop, the supervisor sends `B1` itself.

- Good: no process has to be ended and no port has to be freed; blackout after a host hang costs
  only the detection time.
- Good: the host can hang or crash without the supervisor touching it.
- Bad: ASR-3 weakens. A checked frame crosses a process boundary as bytes; the supervisor cannot
  tell a checked frame from any other. The check sits in the host, not on the side that talks to
  the hardware.
- Bad: a process hop per update and the acknowledgement path through two processes; the output
  loop, rate control and acknowledgement handling move into the supervisor, which stops being
  small.
- Bad: a crash of the supervisor leaves the lights in their last state; the host must watch the
  supervisor and send `B1` itself once the port is free.

### Option C: an output process owns the port and the safety check

The port, the output loop and the safety check run in their own process (`crates/output` with
`crates/safety` and the limits and zones of the venue). The host runs the engine and the UI and
sends requested frames to the output process, which checks them before writing. A small
supervisor watches the output process as in option A.

- Good: ASR-3 holds in the strictest form: the check runs in the process that writes to the
  hardware, and nothing the host sends bypasses it.
- Good: a host hang or crash leaves the output process running; it sends `B1` when requests stop,
  as in option B, within the detection time.
- Good: the output process is smaller than the host (no UI, no 3D, no audio), so a hang is less
  likely there; for that case the supervisor ends it as in option A.
- Bad: three processes instead of two; the limits and zones have to reach the output process and
  stay in step with the venue the host edits.
- Bad: a process hop per update, as in option B.
- Bad: AGENTS.md sections 7 and 8 and the crate graph change (owner: guardrail file).

### The case no option avoids

The process that holds the port can hang in every option: the host in A, the supervisor in B, the
output process in C. On Windows no other process reaches the interface until that process is
ended and has exited, so each option keeps one slow path: detection, ending the holder, the port
coming free, then `B1`. A crash is the fast case everywhere, because the operating system frees
the port. The options differ in which process holds the port and how likely that process is to
hang, not in whether the slow path exists. In A the holder is the host, with the UI, the 3D view,
the GPU driver, audio and the API; in C it is a process with only the output loop and the safety
check.

### Comparison

| | A: supervisor ends host | B: supervisor relays | C: output process |
|---|---|---|---|
| Blackout after a host hang | detection + end host + free port + `B1` | detection + `B1` | detection + `B1` |
| ASR-3 | compile time, one process | weakened | strictest: check in the writing process |
| Processes | 2 | 2 | 3 |
| Process hop per update | no | yes | yes |
| Fits AGENTS.md section 7 | yes | no | no (owner change) |
| Unknown to measure | time to free the port | relay cost | relay cost, time to free the port |

## Safe state per failure

The supervisor is the one in each option that ends another process; the "watcher" of the
supervisor is the host in A and B and the output process in C.

| Failure | Safe state | A | B | C | What software cannot cover |
|---|---|---|---|---|---|
| Host crash | blackout within 1 s | supervisor sees the pipe close, opens the freed port, `B1` | supervisor `B1` | output process `B1` | — |
| Host hang | blackout within 1 s | supervisor ends the host after 250 ms of silence, `B1` once the port is free | supervisor `B1` | output process `B1` | a host stuck in a kernel wait that does not end (measured by the spike) |
| Host stopped (closed by the operator) | blackout, then exit | host sends `B1` before it closes the port; supervisor sees a clean exit | host asks the supervisor for `B1` | host asks the output process for `B1` | — |
| Supervisor crash | output continues only while watched | host sees the pipe close, starts the supervisor again; output stops (blackout) until it is back | host waits for the freed port and sends `B1` | output process starts the supervisor again | — |
| Cable pulled (USB or DMX) | fixtures apply their own signal-loss behaviour | output reports a lost port and stops; on reconnect the first command is `B1` | same | same | the DMX signal stops; each fixture holds or goes dark according to its own menu setting |
| Computer frozen (kernel hang, power still on) | none from software | — | — | — | the interface keeps sending the last values; only hardware can help: a watchdog in the interface (unknown, open point), a fixture setting, or an emergency stop on the power of the fixtures |

## Safety tests the output code needs

Each name contains `safety`, so `scripts/check safety` lists and runs it. The spike proves the
1 s budget; these tests keep it.

- `safety_supervisor_blacks_out_after_host_crash`
- `safety_supervisor_blacks_out_after_host_hang`
- `safety_blackout_within_one_second_after_crash_and_hang` (simulated interface, both systems)
- `safety_heartbeat_comes_from_output_loop` (a stuck output loop in a live process counts as a hang)
- `safety_host_sends_blackout_on_clean_stop`
- `safety_output_stops_while_supervisor_is_gone`
- `safety_first_command_after_reconnect_is_blackout`
- `safety_lost_port_stops_output_and_reports`
- `safety_no_frame_reaches_port_without_check` (type and crate graph, ASR-3)
- Option A only: `safety_supervisor_ends_host_before_opening_port`
- Options B and C: `safety_owner_blacks_out_when_frames_stop`
- Option C only: `safety_output_process_checks_every_requested_frame`

## Decision

Chosen: **option C, an output process owns the port and the safety check** (owner, 2026-12-06),
because:

- a host hang or crash, the likely failures, reaches blackout within the detection time, without
  ending a process or waiting for the port;
- the slow path (ending the holder of the port) remains only for a hang of the output process,
  which carries no UI, 3D view, GPU driver, audio or API;
- the safety check runs in the process that writes to the hardware, the strictest form of ASR-3.

The hang detection time stays at the proposed 250 ms until the spike measures the slow path. The
spike runs option C with a simulated interface on Windows and Linux, 10 runs per failure, and
records the longest time to `B1`, for a host failure and for an output process failure.

## Reversibility

- **Door**: one-way for the process layout once output code exists; two-way before.
- **How to undo it**: A to C moves the output loop out of the host behind a pipe, with a change to
  AGENTS.md sections 7 and 8; C to A merges it back. Both touch the output crate, the supervisor
  and every `safety` test above. Deciding before DMX-14 keeps the cost at this record.

## Evidence

- [safety-port-ownership.md](../research/safety-port-ownership.md): exclusive ports on Windows,
  `TerminateProcess` and pending I/O, serial2 on Linux.
- [stack-output-engine-safety.md](../research/stack-output-engine-safety.md): last values held,
  `B1`, write and acknowledgement times (DMX-7).
- Spike DMX-11 on Fedora, simulated interface, 10 runs per failure: every failure reaches `B1`
  within 1 s, longest 273.5 ms (host hang); the slow path adds 2 to 6 ms beyond detection; the
  process hop costs at most 230 µs ([safety-port-ownership.md](../research/safety-port-ownership.md)).
  Windows and the Mini-USB: not run.

## Consequences

- Good: every failure in the table has a defined state, and what software cannot cover is named.
- Bad, and how it is handled: a frozen computer leaves the lights in their last state; the venue
  setup sets each fixture to go dark on signal loss where the fixture allows it, and the operator
  keeps a way to cut the power of the fixtures.
- Bad, and how it is handled: three processes and a process hop per update; the spike measures
  the hop against the 44 Hz budget (QA-1).
- Follow-up:
  - AGENTS.md sections 7 and 8 (owner, guardrail file): the output process as its own binary with
    `crates/output` and `crates/safety`; the supervisor watches the output process and depends
    only on `crates/output`; the host reaches the hardware only through the output process;
  - DMX-14 (safety check and simulated output): scope against the output process;
  - the transport of limits and zones from the host to the output process, and of requested
    frames, heartbeats and acknowledgements between them;
  - spike of option C with a simulated interface after DMX-14, then with the Mini-USB;
  - a timeout or watchdog in the DMX4ALL firmware (manufacturer documentation or a test).
