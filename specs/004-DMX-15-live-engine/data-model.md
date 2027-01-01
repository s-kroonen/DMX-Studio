# Data model: Engine: live control of fixtures and groups

Phase 1 of [plan.md](plan.md). Names are the planned ones.

## Venue format addition (`crates/venue`)

| Field | Where | Type | Default | Check |
|---|---|---|---|---|
| `steps` | `venue.json`, `SafetySettings` | `bool` | `false`, also for a file without it | none beyond the type (FR-013, FR-019) |

`VenueParts` gains `Serialize` and `Deserialize` with `deny_unknown_fields`, for the `Venue` message
of the link (R-3). Its JSON is the same shape as the parts of the venue files.

## Engine (`crates/engine`)

| Type | Fields | Rules |
|---|---|---|
| `Target` | `Fixture(Id)`, `Selection`, `Group(Id)` | an unknown fixture or group is refused (FR-018); an empty selection or group changes nothing and says so |
| `Selection` | set of fixture `Id`s, not saved | changed by `select`, `deselect`, `clear_selection` |
| `Function` | `Dimmer`, `Shutter`, `Strobe`, `Red`, `Green`, `Blue`, `White`, `Amber`, `Uv`, `ColorWheel`, `Pan`, `Tilt`, any other `venue::Function`, `Custom(label)`, `Channel(n)` | `Pan` and `Tilt` take 0 to 65535, every other 0 to 255; outside is refused (FR-004, FR-018) |
| `LiveValue` | target, function, value | stored in the live layer |
| `Layer` | per fixture and profile channel: `Option<(u16, change: u64)>` | per slot the highest layer with a value wins, then the higher change number (FR-006) |
| `Layers` | fixed array of layers (`LIVE = 0`; `TEST = 1` only with the feature `test-layer`); the next change number | a group value is stored once and expanded to the members at every set and venue change |
| `SlotTable` | `[u8; 512]`, rebuilt on a set, a clear and a venue change | a slot no layer sets holds the profile channel default (FR-007); slots of no fixture are 0 |
| `Steps` | per head: pan and tilt last sent (16 bit), target, step per period per axis | on only with `steps` in the venue; the step is what the slower axis covers in one period (R-7) |
| `Mode` | `Edit`, `Show` | `Show` refuses setup calls (FR-016); starts at `Edit`, not saved |
| `Rate` | setting 1 to 44 Hz (default 44), period in use from `Status` | a setting outside 1 to 44 is refused |
| `Lateness` | fixed histogram: 1 µs buckets up to 50 ms, overflow count, max | allocated once (SC-004) |
| `Refused` | `ShowMode`, `UnknownTarget`, `OutOfRange`, `NoSuchFunction`, `Rate` | with the subject named; earlier values stay |
| `Skipped` | the fixtures of a target without the function | returned by every set (FR-003) |

### State: the engine's blackout

`Lit` → `blackout(stage)` → `Dark(stage)` → `release()` → `Lit`. In `Dark`, sets and clears still
change the layers (FR-009); the engine sends `Blackout` once and keeps sending requests, so the
output process sees it alive. The output process holds the latch (DMX-14 FR-023).

### Steps per update

```text
step_deg   = min(pan_deg_per_s, tilt_deg_per_s) × period_s     (profile with a head speed)
step_deg   = full_range_deg × period_s / (default_wait_ms / 1000)   (without)
step_units = step_deg × 65535 / range_deg of each axis
next       = last + clamp(target − last, −step_units, +step_units)   per axis
```

## Link (`crates/link`)

### Challenge (FR-025, FR-026)

```text
output → client  Challenge  server_nonce[32]
client → output  Answer     role u8, client_nonce[32],
                            HMAC-SHA-256(secret, "dmx-link/1 client" ‖ role ‖ server_nonce ‖ client_nonce)
output → client  Proof      HMAC-SHA-256(secret, "dmx-link/1 server" ‖ server_nonce ‖ client_nonce)
```

The output process compares the answer in constant time (`hmac` `verify_slice`), the client the
proof. A wrong answer, a role other than 0 (host) or 1 (watcher), a second host, a fifth watcher,
or no answer within 1 s of the challenge: `Refused`, then the connection closes. After a wrong
answer or no answer the listener waits 1 s before the next accept (FR-029). Nonces come from
`getrandom`; the secret never appears in a message, a log line or a report.

### Messages

| Message | Direction | Role | Payload | Limit |
|---|---|---|---|---|
| `Challenge` | output → client | any | server nonce | exactly 32 bytes; first message |
| `Answer` | client → output | any | role `u8`, client nonce, HMAC | exactly 65 bytes; first message of the client |
| `Proof` | output → client | any | HMAC | exactly 32 bytes |
| `Venue` | host → output | host | `VenueParts` as JSON | 1 byte to 16 MiB (`MAX_FILE_BYTES`) |
| `Request` | host → output | host | universe `u16`, 512 slot bytes | exactly 514 bytes; universe 1 only in this item |
| `Blackout` | host → output | host | stage `u8` (0 normal, 1 hard) | exactly 1 byte, value 0 or 1 |
| `Release` | host → output | host | none | 0 bytes |
| `ZoneProtection` | host → output | host | on `u8`, scope (venue as empty, or a fixture id as UTF-8 of at most 256 bytes) | 1 to 257 bytes |
| `Bye` | host → output | host | none | 0 bytes |
| `Refused` | output → client | any | kind of the refused message `u8`, reason `u8` | 2 bytes |
| `VenueProblems` | output → host | host | count `u32`, then up to 64 problem codes `u16` | at most 132 bytes |
| `Status` | output → client | any | period in use `u32` µs, blackout `u8` (none, normal, hard), overruns `u32` | 9 bytes |
| `Frame` | output → watcher | watcher | universe `u16`, 512 checked values | exactly 514 bytes |

Every message: length `u32` little endian (kind and payload), kind `u8`, payload. A length above
the limit of its kind is refused before the payload is read; the connection then closes, because
the reader cannot find the next message. A payload that fails its own check, or a kind the role may
not send, is refused and the connection stays open.

### Secret file (FR-027)

| System | Path | Permissions | At start |
|---|---|---|---|
| Linux | `$XDG_RUNTIME_DIR/dmx-studio/link.secret` | folder 0700, file 0600 | wider permissions or another owner: refuse to start; no `XDG_RUNTIME_DIR`: refuse to start |
| Windows | `%LOCALAPPDATA%\DMX-Studio\link.secret` | the default access of `%LOCALAPPDATA%` | not checked in code (accepted risk) |

The file holds 32 bytes, written to a new file and moved into place, so a reader never sees half a
secret.

## Output process (`apps/output`)

| Type | Fields | Rules |
|---|---|---|
| `Shared` | per universe a `Mutex<{ slots: [u8; 512], at: Millis, fresh: bool }>`; universe 1 only in this item | written by the link reader, read by the output thread; allocated once |
| `Clients` | the host slot and 4 watcher slots, each with its role and a queue of one update | a watcher that has not taken the last update gets the next one in its place |
| `RateRule` | setting period, period in use, ring of the last 8 tick times, time of the last lowering | target = 1.1 × longest of the 8, between the setting and 1 s; higher at once, lower by at most 10 % per second (R-5) |
| `StopReason` | `Bye`, `Closed`, `Silent` | `Bye`: normal blackout, lifted by the next host's first request; `Closed` and `Silent`: the venue's fault stage (R-4) |
| `HostState` | `None`, `Connected(peer)` | a second host is refused at its `Answer`; a closed connection returns to `None` |
| `Record line` | time, kind (`frame` or `device_blackout`), changed slots, the 512 values | one line per record, flushed (R-9) |
