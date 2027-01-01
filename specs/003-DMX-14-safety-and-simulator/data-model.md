# Data model: Safety check and simulated output (DMX-14)

Decisions behind each part: [research.md](research.md). Format changes keep version 1; every new
field is optional and left out of the file when it has its default (R-11).

## Venue format additions (`crates/venue`)

### `venue.json`: `safety` (optional)

| Field | Type | Default | Rules |
|---|---|---|---|
| `zone_protection` | bool | `true` | switched off only from the host; off: no zone rule acts on any fixture; the venue check warns (FR-017) |
| `fault_blackout` | `hard` or `normal` | `hard` | the stage a fault uses (FR-022) |

In memory: `VenueParts.safety: SafetySettings`, saved and loaded with the master file.

### Profile channel: `limit` (optional)

| Field | Type | Rules |
|---|---|---|
| `limit.min`, `limit.max` | 0 to 255 | `min <= max`; otherwise a profile error, its fixtures have no output |

### Profile: `motion` and `dimmer_response_ms` (optional)

| Field | Type | Rules |
|---|---|---|
| `motion.pan_deg_per_s`, `motion.tilt_deg_per_s` | number | finite, above 0; the slowest speed of the head at any speed-channel value (R-3); only on a profile with that axis |
| `dimmer_response_ms` | integer | 0 to 10,000; the time from the dark value to a dark light |

New profile checks:
- a program channel with no off value (R-9): error;
- a limit on a program channel, in the profile or the fixture, that excludes its off value:
  error, the fixture has no output (owner, 2026-12-10);
- a dark value of a `dimmer` or `shutter` channel that is not 0: warning "hard blackout
  sends 0 on this channel, which may not be dark" (R-10).

### Fixture: `limits`, `default_wait_ms` and `zone_protection` (optional)

| Field | Type | Default | Rules |
|---|---|---|---|
| `limits` | list of `{channel, min, max}` | empty | `channel` within the profile, once each; `min <= max`; inside the profile limit, or 0 to 255 without one; otherwise a fixture error and no output (FR-002) |
| `default_wait_ms` | integer | 3,000 | 0 to 60,000; used for a full travel when the profile has no `motion` (FR-012) |
| `zone_protection` | bool | `true` | switched off only from the host; off: no zone rule acts on this fixture; the venue check warns (FR-017) |

## Safety check (`crates/safety`)

| Entity | Fields | Notes |
|---|---|---|
| `Millis` | `u64` | monotonic time from the caller (R-2) |
| `CheckedFrame` | 512 slots, private | only `SafetyCheck` creates one (R-1) |
| `Request` | 512 slots, `u8` each | the frame a source asks for; one universe |
| `SafetyCheck` | tables built from a `Venue`; per head a `HeadState`; protection state; blackout latch; the report | `new(&Venue)`, `update_venue(&Venue)`, `check`, `blackout`, `release`, `set_zone_protection` (contract) |
| `HeadState` | `region: PanTiltBox`, `target: PanTilt`, `settled_at: Millis`, `dark_since: Option<Millis>`, `held: PanTilt` | R-3, R-7 |
| `PanTiltBox` | `pan: (f64, f64)`, `tilt: (f64, f64)` in degrees | full range when the position is unknown |
| `Rule` per fixture and zone | `keep_out: bool`, `dark: bool` | R-5; both `false` when protection is off for the venue or the fixture |
| `Stage` | `Normal`, `Hard` | R-10 |
| `Origin` | `Host`, `Remote` | R-9 |
| `Scope` | `Venue`, `Fixture(Id)` | which zone protection a switch concerns (R-9) |
| `Trigger` | `Operator`, `OutputFault`, `SourceStopped` | why blackout started; decides the release (R-10) |
| `Report` | list of `Entry`, capacity 512, cleared each frame | FR-016 |
| `Entry` | `fixture` (none for a slot without a fixture), `channel` (slot), `requested: u8`, `sent: u8`, `reason: Reason` | `Copy`, no text |
| `Reason` | `Limit {min, max}`, `FixtureOff`, `Unpatched`, `Unsafe(Cause)`, `DarkZone(zone)`, `KeepOut(zone)`, `Moving`, `PositionUnknown`, `ProgramRefused`, `NoWayOut(zone)`, `Blackout(Stage)` | `Display` through the check, which knows the zone and fixture names (SC-004) |
| `Cause` | `NotANumber` (mounting or profile value), `NoProfile`, `OutsideRange` | FR-004 |

### Head state transitions

```text
            venue loaded / reset program / protection on (venue or fixture) / zone added
                              │
                              ▼
   ┌──────────────── Unknown (region = full range, dark) ────────────────┐
   │ target given: settled_at = now + full travel                        │
   ▼                                                                     │
 Moving (region = box(old region, target), dark if the region reaches a  │
         dark zone; pan and tilt held until the dark value has acted)    │
   │ now >= settled_at                                                   │
   ▼                                                                     │
 Settled (region = target; lit if no dark zone reaches it) ── new target ┘ (back to Moving)
```

A target whose path crosses a keep-out zone is cut to the last safe point before Moving starts
(R-6). A region that already reaches a keep-out zone is dark and accepts only targets outside every
keep-out zone (R-7).

### Blackout latch

```text
 Off ──blackout(stage, trigger)──► On(stage, trigger) ──release() from the operator──► Off
                                        │
                                        └── trigger = SourceStopped, stage = Normal,
                                            and source_returned() ──────────────────► Off
```

While `On`, every frame is the blackout frame of the stage; requests are recorded for the next
frame after release, which goes through the full check with every head's position unknown when
the stage was hard (0 on pan and tilt moved the heads). The hard frame is 0 on every slot (R-10;
owner, 2026-12-10).

## Output (`crates/output`)

| Entity | Fields | Notes |
|---|---|---|
| `Output` (trait) | `send(&CheckedFrame, Millis)`, `device_blackout(Millis)` | both return `Result<(), OutputError>` |
| `OutputError` | `Failed(reason)`, `Disconnected` | `thiserror` |
| `Simulator` | records, mode | implements `Output` |
| `Record` | `at: Millis`, `kind: Frame([u8; 512])` or `DeviceBlackout` | read back in order (FR-024) |
| `Mode` | `Normal`, `Slow(Millis)`, `Fail`, `Disconnected` | `Slow` stamps each record that much later |
| `OutputLoop<O: Output>` | the check, the output, the latest request, `last_request: Millis`, `source_timeout` (250 ms), venue fault stage | `request(&Request, Millis)`, `tick(Millis)`; the latest request before a tick wins |

Fault handling in `OutputLoop::tick`: a send error or a disconnect sets blackout at the venue's
fault stage with `Trigger::OutputFault`, and `now - last_request` over the source timeout with
`Trigger::SourceStopped`; `request` after a stopped source calls `source_returned()`; each tick retries until a frame goes out;
for `Hard`, `device_blackout` follows the frame.
