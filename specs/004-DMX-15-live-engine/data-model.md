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
| `Layers` | fixed array of layers (`LIVE = 0`, `TEST = 1` in tests only); the next change number | a group value is stored once and expanded to the members at every set and venue change |
| `SlotTable` | `[u8; 512]`, rebuilt on a set, a clear and a venue change | a slot no layer sets holds the profile channel default (FR-007); slots of no fixture are 0 |
| `Steps` | per head: pan and tilt last sent (16 bit), target, step per period per axis | on only with `steps` in the venue; the step is what the slower axis covers in one period (R-7) |
| `Mode` | `Edit`, `Show` | `Show` refuses setup calls (FR-016); starts at `Edit`, not saved |
| `Rate` | setting 1 to 44 Hz (default 44), rate in use from `Status` | a setting outside 1 to 44 is refused |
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

| Message | Direction | Payload | Limit |
|---|---|---|---|
| `Hello` | host → output | version `u16`, token 32 bytes | exactly 34 bytes; first message, else the link closes |
| `Venue` | host → output | `VenueParts` as JSON | 1 to 16 MiB (`MAX_FILE_BYTES`) |
| `Request` | host → output | 512 slot bytes | exactly 512 bytes |
| `Blackout` | host → output | stage `u8` (0 normal, 1 hard) | exactly 1 byte, value 0 or 1 |
| `Release` | host → output | none | 0 bytes |
| `ZoneProtection` | host → output | scope (venue or fixture id as UTF-8, at most 256 bytes), on `u8` | 2 to 258 bytes |
| `Bye` | host → output | none | 0 bytes |
| `Welcome` | output → host | version `u16` | 2 bytes |
| `Refused` | output → host | kind of the refused message `u8`, reason `u8` | 2 bytes |
| `VenueProblems` | output → host | count `u32`, then up to 64 problem codes `u16` | at most 132 bytes |
| `Status` | output → host | rate in use `u8` Hz, blackout `u8` (none, normal, hard), overruns `u32` | 6 bytes |

Every message: length `u32` little endian (kind and payload), kind `u8`, payload. A length above
the limit of its kind is refused before the payload is read; the link then closes, because the
reader cannot find the next message. A payload that fails its own check is refused and the link
stays open.

## Output process (`apps/output`)

| Type | Fields | Rules |
|---|---|---|
| `Shared` | `Mutex<{ slots: [u8; 512], at: Millis, fresh: bool }>` | written by the link reader, read by the output thread; allocated once |
| `RateRule` | setting, period in use, ticks on time | late tick: period × 2 up to 1 s; 44 ticks on time: period ÷ 2 down to the setting (R-5) |
| `HostState` | `None`, `Connected(peer)` | a second `Hello` while connected is refused; a closed link returns to `None` |
| `Record line` | time, kind (`frame` or `device_blackout`), changed slots, the 512 values | one line per record, flushed (R-9) |
