# Data model: Aim maths (DMX-13)

Units and room axes as in the venue model: metres and degrees, origin at the room centre on the
floor, `z` up. Frames and formulas: [research.md](research.md) R-1 to R-5.

## Venue: profile calibration (`profiles/<id>.json`, field `calibration`)

Optional in the file; missing means the default. Written when it differs from the default, so a
venue without calibrations saves the same bytes as before (the saved folders of DMX-12 stay
valid). A reference left out of the file means the middle of the axis; in memory it is `None`.

| Field | Type | Rules | Default |
|---|---|---|---|
| `pan_reference` | integer | 0 ..= `v_max` of the pan axis | middle of the axis: 127 (8 bit) or 32767 (16 bit), `v_max / 2` rounded down |
| `tilt_reference` | integer | 0 ..= `v_max` of the tilt axis | middle of the axis: 127 or 32767 |
| `front_deg` | number | finite, −360 ..= 360; angle of the beam around the base from the housing front, counterclockwise seen from above the base | 0 |
| `up_deg` | number | finite, −360 ..= 360; angle of the beam up from the base plane | 90 (straight out of the base) |
| `pan_direction` | `normal` or `mirrored` | | `normal` |
| `tilt_direction` | `normal` or `mirrored` | | `normal` |

`v_max` is 255 for an axis with a coarse channel only and 65535 with a fine channel. A profile
without pan or tilt ignores the reference and direction of that axis; its beam points along
`front_deg` and `up_deg`. An error in the calibration is a profile error: its fixtures have no
output (DMX-12 R-4). The v1 import gives every profile the default and lists it as guessed.

Example, the Beamz (beam to the front, horizontal, at pan 0 and tilt 0):

```json
"calibration": { "pan_reference": 0, "tilt_reference": 0, "front_deg": 0, "up_deg": 0,
                 "pan_direction": "normal", "tilt_direction": "normal" }
```

## Aim crate types (in memory)

**Head**: built from a `Fixture` and its `Profile`; checked once, then used for every call.
- placement: position (`Vec3`) and rotation (`Rotation`, from yaw, pitch, roll per R-1)
- pan axis and tilt axis, each optional: `range_deg`, `v_max`, reference value, sign (`+1` normal,
  `−1` mirrored, flipped again by the fixture's invert flag), fixture offset in degrees
- `front_deg`, `up_deg`
- beam half-angle for the zone test: `angle_deg.max / 2 + margin_deg`

**PanTilt**: pan and tilt in degrees, measured from the reference values (the input of the
forward function and the "current" input of the aim).

**Beam**: `start` (room point), `direction` (unit vector), `half_angle_deg` (with margin).

**Aim**: `pan_tilt` (degrees), `dmx` (pan and tilt DMX values, 8 or 16 bit), `dmx_error_deg` (the
largest angle difference between the DMX values and the exact angles).

**AimError**: `Unreachable { reason }` with reason `OutsideTiltRange`, `OutsidePanRange`,
`AtHead`; `Invalid { what, value }` for a non-finite number, a range of 0 or less, a beam over 180
degrees, a DMX value beyond the axis, or a fixture or profile with errors; `NoPanTilt` when a head without the needed axis is aimed.

**ZoneHit**: `Hit`, `Miss`. Undecided cases return `Hit`.

## Rules

- Every function checks its inputs and returns `AimError::Invalid` naming the value (FR-010).
- `Head::new` runs `Profile::check` and `Fixture::check` and refuses with `AimError::Invalid` when
  either reports an error, so a `Head` never exists for a fixture without output.
- No function allocates after `Head::new` (which runs the venue checks once); `Head`, `Beam`,
  `Aim` and the vector types are `Copy`.
- For a fixture or profile with errors, `AimError::Invalid` carries the number of errors as its
  value.
