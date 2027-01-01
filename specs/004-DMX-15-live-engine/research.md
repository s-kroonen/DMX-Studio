# Research: Engine: live control of fixtures and groups

Phase 0 of [plan.md](plan.md). Each entry: decision, reason, alternatives. Entries marked
**owner** wait for a person's choice before the build (plan, Owner choices).

## R-1: Crates and processes

- **Decision**: three new packages. `crates/engine` (library): targets, priority layers, steps,
  modes, the update loop. `crates/link` (library): the messages between host and output process,
  their reader and writer with limits, the client and the server. `apps/output` (binary, package
  `output-process`): the link server, `safety::SafetyCheck` and `output::OutputLoop` with the
  simulator. The root `Cargo.toml` gets `members = ["crates/*", "apps/*"]`. `apps/studio` and
  `apps/supervisor` stay out of this item (DMX-16 and the supervisor item).
- **Reason**: the engine must not link `safety` or `output` (ASR-3, ADR 0003 option C), so the
  message types live in a crate that both sides use and that knows neither. The package name
  `output-process` avoids a clash with the library `output` and matches `ARCH_CMD`.
- **Alternatives**: message types inside `crates/engine` (the output process would then link the
  engine, the reverse of the rule); inside `crates/output` (the engine would link the output crate).
- **Dependency graph** (normal dependencies): `engine` → `venue`, `link`; `link` → `venue`;
  `output-process` → `link`, `venue`, `safety`, `output`. `ARCH_CMD` passes: `safety` only under
  `output` and `output-process`, `output` only under `output-process`.

## R-2: Transport and security of the link

- **Decision**: TCP on the loopback address with `std::net`, secured in five layers (owner,
  2026-12-20):
  1. **Local only**: the listener binds `127.0.0.1` on the port from the command line (default
     47615) and refuses a peer address that is not loopback. Another address needs a new decision
     record (FR-024).
  2. **Mutual challenge**: the output process makes a 32-byte secret at every start. On each
     connection it sends a 32-byte random challenge; the client answers with
     `HMAC-SHA-256(secret, "dmx-link/1 client" ‖ role ‖ server challenge ‖ client challenge)` and a
     challenge of its own; the output process checks the answer with a constant-time comparison
     and answers with `HMAC-SHA-256(secret, "dmx-link/1 server" ‖ both challenges)`. The secret
     never crosses the link, a recorded answer fails against the next challenge, and a program
     that holds the port in place of the output process cannot answer the host (FR-025).
  3. **Roles**: the role is inside the signed answer. Host: venue, requests, blackout, release,
     zone protection; one at a time. Watcher: `Status` and checked frames, read only; at most 4,
     each served from a queue of one update, so a slow watcher misses updates and never delays
     the output thread (FR-026).
  4. **Secret file**: Linux `$XDG_RUNTIME_DIR/dmx-studio/link.secret`, folder 0700 and file 0600,
     checked at start; wider permissions stop the start. Windows
     `%LOCALAPPDATA%\DMX-Studio\link.secret`, relying on the default access of that folder (user,
     SYSTEM, administrators). A new secret replaces the file at every start (FR-027).
  5. **Time limits**: 1 s for the whole challenge; then the connection closes, so a silent client
     never holds the host slot. After a failed challenge the listener waits 1 s before the next
     accept (FR-029); connected clients have their own threads and do not notice it.
- **Reason**: the link can release a blackout and switch zone protection off, so constitution VIII
  asks for authentication on the local machine as well. A fixed token in a file is readable and
  replayable and lets a program on the port pose as the output process; the mutual challenge
  closes replay and the fake output process, and the roles let later watchers in without control.
  TCP on loopback works the same on Windows and Linux with `std` alone, and the output process
  outlives a crash of the host, so a hard blackout stays latched in memory and a restarted host
  connects again with the secret from the file.
- **What it does not close**: a program that runs as the same user can read the secret file, as it
  can read the memory of the studio; no transport closes that. On Windows the access list of the
  folder is not checked in code (no `unsafe`); an accepted risk (E-004). A local program or a web
  page that fails the challenge on purpose can delay a new host; a connected host is unaffected.
- **Alternatives**: a lockout after several failures (any local program could shut the studio out
  for longer than the pause does); a fixed token sent in `Hello` (replayable, no proof of the output process);
  named pipes and Unix sockets with permissions (two code paths, a crate with `unsafe` on Windows,
  `rustix` for the peer's user on Linux); the child's stdin and stdout (no endpoint at all, but
  the output process cannot outlive the host and no watcher can join); TLS on loopback (a
  certificate to manage for a link that never leaves the machine).
- **Crates**: `hmac` 0.13.0 needs `digest` ^0.11.2; `Cargo.lock` holds `digest` 0.11.3 through
  `sha2` 0.11.3, which the venue crate already uses, so the two build together. `getrandom`
  0.4.3 for the secret and the challenges. Rolling HMAC by hand is not an option for safety code.

## R-3: Message format and limits

- **Decision**: each message is a 4-byte length (little endian), a 1-byte kind and a payload. The
  challenge comes first (`Challenge`, `Answer`, `Proof`); every other message before it closes the
  connection. Then from the host: `Venue` (the venue parts as JSON, at most `MAX_FILE_BYTES`,
  16 MiB), `Request` (universe `u16` and 512 slot bytes, exactly 514 bytes), `Blackout` (stage),
  `Release`, `ZoneProtection` (venue or fixture identifier, on or off), `Bye`. From the output
  process: `Refused` (the message kind and a reason code), `VenueProblems` (count and codes),
  `Status` (period in use, blackout stage, overruns), and to watchers `Frame` (universe and the 512
  checked values). A length above the limit of its kind, an unknown kind, a kind the role may not
  send, a wrong payload size or JSON that does not parse is refused before use (FR-021, FR-026).
  `VenueParts` gets `Serialize` and `Deserialize` in `crates/venue`; the output process builds the
  venue with `Venue::build`, so the venue check runs there again. `TCP_NODELAY` on both ends, so a
  small request is not held back.
- **Reason**: the request is the hot path, 44 times a second per universe: a fixed 519-byte
  message, read into a buffer allocated once. The universe number is in every request from the
  start (ASR-7); traffic grows by 514 bytes per universe and update, 1.4 MB/s at 64 universes,
  far below what loopback carries. The venue is rare and large; JSON reuses the serde code and the
  limits of the venue files (DMX-12). The fuzz test of `link::read` covers every kind.
- **Alternatives**: JSON for every message (an allocation per request); a binary venue format (a
  second format to keep in step with the files).

## R-4: Threads and timing

- **Decision**: the engine runs one thread (`std::thread`) that sleeps to the next due time with
  `std::thread::sleep` and computes the request; the link writer sends from that thread. The output
  process runs one thread per connection and the output thread. The host's connection thread copies
  each request into the slot of its universe, shared with the output thread (a `Mutex` per universe
  slot with its time, allocated once); a watcher's thread sends from its queue. The output thread
  ticks when a request arrives (owner, 2026-12-31): the connection thread wakes it through a
  `Condvar`, and it calls `OutputLoop::request` and `OutputLoop::tick`. A tick starts at the
  earliest 0.9 periods after the last start, so a host that sends too fast does not raise the
  rate, and jitter of the host does not add up. Without a request it ticks 1.5 periods after the
  last start, so the fault rules run without a host. A stop reason, a blackout and a release wake
  it as well. The fault rules stay in
  `OutputLoop`: no request for 250 ms leads to blackout at the venue's fault stage (DMX-14 FR-022).
  When the host's connection closes without `Bye` (a killed or crashed host), the connection thread
  tells the output thread at once, and the next tick sends blackout at the venue's fault stage,
  so a killed host is dark within one update, not after 250 ms; the 250 ms stay for a host that
  hangs with the connection open. A clean stop is `Bye`: the output process takes a normal
  blackout, which the first request of the next host lifts (DMX-14 FR-023, a stopped source), so
  the heads keep their aim when the studio closes; the host sends nothing else before `Bye`
  (owner, 2026-12-23). Both go through one new call, `OutputLoop::source_stopped(stage, now)`,
  which latches the blackout as the 250 ms rule does; it is a change to `crates/output` for the
  owner's review (SC-007).
- **Reason**: AGENTS.md section 7 asks for an output loop on its own thread without an async
  runtime; DMX-7 measured wake jitter up to 0.42 ms with `sleep` on both systems. The shared slot
  keeps the output thread free of socket waits. With a timer in each process, a live change waits up
  to one period in the engine and one more in the output process, about 45 ms at 44 Hz; the tick on
  a request removes the second wait (SC-003).
- **Alternatives**: the output thread on its own timer alone (SC-003 would need two periods); an
  async runtime (forbidden for the output loop, a new dependency); a channel
  per request (`std::sync::mpsc` allocates per message on its unbounded side); a clean stop at the
  fault stage (a hard blackout sends 0 on pan and tilt, and the heads swing home); a closed
  connection handled by the 250 ms rule alone (a killed host stays lit for up to 250 ms).

## R-5: Rate control and changed channels

- **Decision** (owner, 2026-12-23): the output thread measures how long each tick takes and keeps
  the last 8 in a fixed ring. After each tick it computes the target period: 1.1 × the longest of
  the 8, at least the period of the setting and at most 1 s (1 Hz). A target above the period in
  use takes effect at once; a target below it lowers the period in use by at most 10 % per second,
  so the rate climbs back without hunting. The period in use goes to the host in `Status`, in
  microseconds, and the engine computes at that period (FR-012). The changed channels are found
  in the output process by comparing each checked frame with the last one sent; the simulator
  records the changed slots with each frame, so a test can see which channels went out. The
  DMX4ALL driver writes only those slots in its own item.
- **Reason**: ASR-1 places the drop where the acknowledgements fall behind, and that is the output
  side. The measured period follows what the interface carries: with 512 changing channels on the
  Mini-USB (about 140 ms a frame, DMX-7) it settles near 154 ms, about 6.5 Hz, where halving would
  stop at 5.5 Hz. The 10 % margin keeps a tick from ending late at the edge; the slow climb keeps
  one fast tick from raising the rate. A slow simulator (DMX-14 `Mode::Slow`) drives the tests.
- **Alternatives**: halving and doubling (simpler, but up to 30 % below what the interface carries);
  the host lowers the rate from round-trip times (it cannot see the interface).
- **Safety note**: `OutputLoop` and `Simulator` are safety code (`crates/output`); the change is
  limited to the record of changed slots and needs the owner's review (SC-007).

## R-6: Priority layers and targets

- **Decision**: a fixed array of layers; each holds per fixture and channel an optional value and
  a change number. A value set on a group is stored once for the group and expanded to its members
  at every venue change and at every set; the slot table is rebuilt only then, so the update loop
  copies a ready table (FR-005, FR-011). Per slot, the highest layer with a value wins; within a
  layer, the higher change number. Live control is layer 0; a test layer 1, built only with the feature
  `test-layer` of the engine's own tests, proves the order (FR-006). A function maps to channels through the profile; pan and tilt take 16 bits and split
  into coarse and fine (FR-004).
- **Reason**: the owner's rule (2026-12-20); cues and programs add layers later without a new
  merge.
- **Alternatives**: highest value wins for intensity (rejected by the owner); expanding groups on
  every update (an allocation or a bound per update for no gain, since members change only with
  the venue).

## R-7: Steps

- **Decision**: with steps on, the engine keeps per head the pan and tilt last sent and moves each
  axis toward its target by at most the angle the slower axis covers in one period:
  `min(pan_deg_per_s, tilt_deg_per_s) × period`, turned into channel units with the pan and tilt
  range of the profile. Without a head speed, a full travel takes the fixture's default wait. The
  setting is `steps: bool` in `venue.json` (`SafetySettings`), off by default and for older files
  (FR-013, FR-019). The step uses the period in use, never more than one period after a
  clock step back.
- **Reason**: the safety check then sees short moves and keeps the beam lit where the path is
  clear (DMX-14 FR-008, FR-009). The slower axis bounds both, so the head keeps up on both.
- **Alternatives**: steps in the output process (the check would judge moves it made itself;
  steps belong to the engine, DMX-14 assumption).

## R-8: Modes and refusals

- **Decision**: `Mode::Edit` and `Mode::Show` in the engine; every setup call returns
  `Refused::ShowMode` in show mode; live values, clear, blackout and release work in both. The mode
  starts at edit and is not saved.
- **Reason**: the vision and FR-016; the server side enforcement of the v1 app (C-7) worked.

## R-9: Integration tests with two processes

- **Decision**: the tests live in `apps/output/tests/`. Each starts the `output-process` binary
  (`CARGO_BIN_EXE_output-process`) with `--simulator <records file>` and a free port, and starts
  the host as a second process: the test binary runs itself again (`std::env::current_exe`) with
  an environment variable that makes it run the engine with a scripted session. A killed host is
  `Child::kill`; a hung host stops sending and keeps the link open. The simulator writes each
  record as one line to the records file and flushes it; the test reads the file. The engine is a
  dev-dependency of `output-process`, so `ARCH_CMD` (normal dependencies) stays as it is.
- **Reason**: a real second process proves a crash and a hang as the operator sees them; no extra
  binary and no unstable Cargo features. The records file is written by a writer thread fed by a
  bounded `std::sync::mpsc::sync_channel`, whose sends do not allocate.
- **Alternatives**: a test-only host binary in another package (Cargo cannot point a test at the
  binary of another package on stable); one process with two threads (proves no crash or hang).

## R-10: Measurements

- **Decision**: a timing test (ignored by default, release mode) runs the engine and the output
  process for 30 s at 44 Hz with 512 changing channels and prints overruns, the 99th percentile and
  the maximum lateness from a fixed histogram of 1 µs buckets up to 50 ms, and the engine time per
  update with 50 fixtures (SC-001, SC-004, SC-005), and the time of one request over the link
  with 1 and with 16 universes per update (SC-008). `PERF_CMD` in `project.config` runs it; the
  limits come from the owner after the measurement.
- **Reason**: the jitter limit and the CPU budget wait for numbers (ASR-1, ASR-7).
