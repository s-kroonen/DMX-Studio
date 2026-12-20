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

## R-2: Transport of the link **(owner)**

- **Decision (proposed)**: TCP on the loopback address (`127.0.0.1`) with `std::net`; the output
  process listens on a fixed port from its command line (default 47615), refuses a peer address
  that is not loopback, and accepts one host at a time. A host proves itself with a token: the
  output process writes 32 random bytes from `getrandom` to a token file in the user's local data
  folder at start (Linux: mode `0600`; Windows: the per-user `%LOCALAPPDATA%`, whose default access
  is the user only), and the first message of a host carries it.
- **Reason**: the link changes state (blackout release, zone protection off), so constitution VIII
  asks for authentication even on the local machine; loopback keeps it off the network (FR-024).
  `std::net` works the same on Windows and Linux without a new crate; the token costs one
  dependency that is already in `Cargo.lock` for the tests.
- **Alternatives**: named pipes on Windows and Unix sockets on Linux with operating-system
  permissions (no token, but a second code path per system or the `interprocess` crate); loopback
  without a token (any local program could switch zone protection off); stdin and stdout of a
  child process (only when the host starts the output process, which is a later choice).

## R-3: Message format and limits

- **Decision**: each message is a 4-byte length (little endian), a 1-byte kind and a payload.
  Kinds from the host: `Hello` (version, token), `Venue` (the venue parts as JSON, at most
  `MAX_FILE_BYTES`, 16 MiB), `Request` (512 slot bytes, exactly), `Blackout` (stage), `Release`,
  `ZoneProtection` (venue or fixture identifier, on or off), `Bye`. Kinds from the output process:
  `Welcome`, `Refused` (the message kind and a reason code), `VenueProblems` (count and codes),
  `Status` (rate in use, blackout stage, overruns). A length above the limit of its kind, an
  unknown kind, a wrong payload size or JSON that does not parse is refused before use (FR-021).
  `VenueParts` gets `Serialize` and `Deserialize` in `crates/venue`; the output process builds the
  venue with `Venue::build`, so the venue check runs there again.
- **Reason**: the request is the hot path, 44 times a second: a fixed 517-byte message, read into
  a buffer allocated once. The venue is rare and large; JSON reuses the serde code and the limits
  of the venue files (DMX-12). The fuzz test of `link::read` covers every kind.
- **Alternatives**: JSON for every message (an allocation per request); a binary venue format (a
  second format to keep in step with the files).

## R-4: Threads and timing

- **Decision**: the engine runs one thread (`std::thread`) that sleeps to the next due time with
  `std::thread::sleep` and computes the request; the link writer sends from that thread. The output
  process runs two threads: the link reader, which copies each request into a slot shared with the
  output thread (a `Mutex<[u8; 512]>` and its time, allocated once), and the output thread, which
  calls `OutputLoop::request` and `OutputLoop::tick` at the rate in use. The fault rules stay in
  `OutputLoop`: no request for 250 ms leads to blackout at the venue's fault stage (DMX-14 FR-022);
  a closed link stops the requests, so a killed or silent host reaches the same rule.
- **Reason**: AGENTS.md section 7 asks for an output loop on its own thread without an async
  runtime; DMX-7 measured wake jitter up to 0.42 ms with `sleep` on both systems. The shared slot
  keeps the output thread free of socket waits.
- **Alternatives**: an async runtime (forbidden for the output loop, a new dependency); a channel
  per request (`std::sync::mpsc` allocates per message on its unbounded side).

## R-5: Rate control and changed channels

- **Decision**: the output thread measures how long each tick takes. When a tick ends after the
  next due time, the period doubles, up to 1 s (1 Hz); after 44 ticks in a row that end before the
  due time of the faster rate, the period halves, back to the setting. The rate in use goes to the
  host in `Status`, and the engine computes at that rate (FR-012). The changed channels are found
  in the output process by comparing each checked frame with the last one sent; the simulator
  records the changed slots with each frame, so a test can see which channels went out. The
  DMX4ALL driver writes only those slots in its own item.
- **Reason**: ASR-1 places the drop where the acknowledgements fall behind, and that is the output
  side. Doubling and halving give a few clear rates to test; a slow simulator (DMX-14 `Mode::Slow`)
  drives the test.
- **Alternatives**: the host lowers the rate from round-trip times (it cannot see the interface);
  a proportional controller (harder to test, no gain at a handful of rates).
- **Safety note**: `OutputLoop` and `Simulator` are safety code (`crates/output`); the change is
  limited to the record of changed slots and needs the owner's review (SC-007).

## R-6: Priority layers and targets

- **Decision**: a fixed array of layers; each holds per fixture and channel an optional value and
  a change number. A value set on a group is stored once for the group and expanded to its members
  at every venue change and at every set; the slot table is rebuilt only then, so the update loop
  copies a ready table (FR-005, FR-011). Per slot, the highest layer with a value wins; within a
  layer, the higher change number. Live control is layer 0; a test layer 1 proves the order
  (FR-006). A function maps to channels through the profile; pan and tilt take 16 bits and split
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
  (FR-013, FR-019). The step uses the period of the rate in use, never more than one period after a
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
  update with 50 fixtures (SC-001, SC-004, SC-005). `PERF_CMD` in `project.config` runs it; the
  limits come from the owner after the measurement.
- **Reason**: the jitter limit and the CPU budget wait for numbers (ASR-1, ASR-7).
