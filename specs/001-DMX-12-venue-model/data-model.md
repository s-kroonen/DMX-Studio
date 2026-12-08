# Data model: Venue model (DMX-12)

Units: metres and degrees. Room coordinates: origin at the room centre on the floor, `x` across
the width, `y` along the depth, `z` up (as in the v1 file). Identifiers: 1 to 64 characters from
`a–z 0–9 - _`, starting with a letter or digit, not a Windows reserved name (R-8), unique per kind.

## Venue folder

```text
<venue-id>/
├── venue.json            Master file
├── room.json             Room
├── fixtures.json         list of Fixture
├── groups.json           list of Group
├── zones.json            list of Zone
└── profiles/<profile-id>.json   Profile
```

## Master file (`venue.json`)

| Field | Type | Rules |
|---|---|---|
| `format_version` | integer | 1; above the known version: venue refused (FR-013) |
| `id`, `name` | text | id names the folder |
| `files` | list of `{path, kind, sha256}` | `kind`: `room`, `fixtures`, `groups`, `zones`, `profile`; `path` relative, inside the folder, no `..`, no absolute path (FR-020); one each of room, fixtures, groups, zones |

## Venue (in memory)

Profiles, fixtures, groups, room, zones as below, plus `problems`: list of Problem. A venue always
exists after building or loading, except when the master file refuses it (R-3).

**Problem**: `level` (`error`, `warning`), `item` (kind and id, or a file), `file`, `reason`.

`Venue::has_output(fixture)` is false when (R-4): the fixture, its profile or its patch has an
error; the profile kind is `laser`; the room or any zone has an error; the room file or the zones
file is missing, broken or rejected. Groups never change `has_output`.

## Effect of a missing or broken file

| File | Effect (FR-024) | Level |
|---|---|---|
| `venue.json` | venue refused (`Refused`) | – |
| `room.json` | no room; every fixture has no output | error |
| `zones.json` | no zones; every fixture has no output | error |
| `fixtures.json` | no fixtures load | error |
| `groups.json` | no groups load; fixtures keep their own control | error |
| `profiles/<id>.json` | that profile is missing; its fixtures have no output | error |
| a file not in the master file | not read | warning |

## Profile (`profiles/<id>.json`)

| Field | Type | Rules |
|---|---|---|
| `id`, `name`, `manufacturer`, `mode` | text | name 1 to 128 characters |
| `source` | `{library_id, revision}` or none | the library profile it was copied from (FR-022) |
| `kind` | `moving_head`, `par`, `light_bar`, `laser`, `smoke`, `other` | |
| `channel_count` | 1 to 512 | |
| `channels` | list of Channel | every `number` in 1..=`channel_count`; a number used twice only with separate value ranges per function |
| `pan`, `tilt` | Axis or none | `coarse`, optional `fine`, `range_deg` > 0 and ≤ 720 |
| `beam` | Beam | default when missing (FR-002) |
| `dark` | list of `{channel, value}` | at least one entry (FR-003) |
| `program_ranges` | list of `{channel, min, max, kind}` | `kind`: `program`, `movement`, `reset` |
| `parts` | list of Part | cells of one fixture (FR-004) |

**Channel**: `number`, `function` (`dimmer`, `strobe`, `shutter`, `red`, `green`, `blue`, `white`,
`amber`, `uv`, `pan`, `pan_fine`, `tilt`, `tilt_fine`, `pan_tilt_speed`, `color_wheel`,
`gobo_wheel`, `gobo_rotation`, `prism`, `focus`, `zoom`, `macro`, `mode`, `reset`, `custom`),
`label`, `default` (0..=255), `ranges` (list of NamedRange).

**NamedRange**: `label`, optional `function` (a function sharing the channel), `min`, `max` with
`min ≤ max ≤ 255`; ranges of one channel do not overlap.

**Beam**: `shape` (`cone`), `angle_deg` `{min, max}` with `0 < min ≤ max ≤ 180`, `margin_deg`
0..=45. Default: cone, 25 to 25, margin 5.

**Part**: `id`, `label`, `kind` (`spot`, `derby`, `wash`, `other`), `channels` (function to channel
number), `position` (order along the fixture).

## Fixture (`fixtures.json`)

| Field | Type | Rules |
|---|---|---|
| `id`, `name` | text | |
| `profile` | profile id | must exist (error) |
| `address` | `{universe, channel}` | universe ≥ 1, channel 1..=512; ends at ≤ 512 (error) |
| `position` | `{x, y, z}` | finite; outside the room: warning (FR-023) |
| `orientation` | `{yaw_deg, pitch_deg, roll_deg}` | finite, −360..=360 |
| `invert_pan`, `invert_tilt` | bool | |
| `pan_offset_deg`, `tilt_offset_deg` | number | finite, −360..=360 |

**Patch**: derived from the fixtures. Per universe, channel spans of two fixtures do not overlap;
the error names both fixtures and the shared channels, and both get no output.

## Group (`groups.json`)

| Field | Type | Rules |
|---|---|---|
| `id`, `name` | text | |
| `color` | text | `#rrggbb`; another form: warning, loads as `#ffffff` |
| `fixtures` | fixture ids | a missing id: warning, the group loads with the fixtures that exist (FR-009); a duplicate id: warning, kept once |

A group never changes the output of a fixture.

## Room (`room.json`)

`name`, `size` (`width`, `depth`, `height` > 0), `floor` (3 or more points `{x, y}`, no crossing
edges, no zero-length edge).

## Zone (`zones.json`)

| Field | Type | Rules |
|---|---|---|
| `id`, `name` | text | |
| `shape` | `box` `{min, max}` or `prism` `{floor, z_min, z_max}` | non-zero volume |
| `rule` | `dark`, `keep_out`, `both` | missing or unknown: `both` with a warning (FR-005); a save writes `both`, and the earlier copy stays as a backup (DMX-24) |

## Import report (v1)

`skipped`: list of `{path, reason}`; `guessed`: list of `{path, note}`.

## State

A venue in memory is immutable: an edit builds a new venue with a new problem list. On disk, a
venue folder is in one of three states during a save (R-2): saved, saving (`.saving` exists),
swapping (`.previous` exists); a load returns it to "saved".
