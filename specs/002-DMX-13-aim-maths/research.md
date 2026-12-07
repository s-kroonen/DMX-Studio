# Research: Aim maths (DMX-13)

Every question of the Technical Context has an answer from the spec, the owner's choices in
`docs/items/DMX-13.md` and the venue crate of DMX-12. No item is left open.

## R-1: Frames and placement

- **Decision**: The housing frame has `x` to the front (the side of the display), `y` to the left,
  `z` out of the base. The placement rotation is active, `R = Rz(yaw) · Ry(pitch) · Rx(roll)`,
  applied to housing vectors to give room vectors; the position adds after the rotation. Angles in
  degrees, right-handed, counterclockwise positive seen from the tip of the axis.
- **Rationale**: owner choice (yaw `z`, pitch `y`, roll `x`). With this order `pitch_deg` 180 turns
  `z` to `-z`, so a head standing on the floor at 0 hangs at 180, as in the v1 file.
- **Alternatives considered**: the aiming code of v1 (owner: too complicated, started from
  scratch); quaternions (no gain for three fixed rotations, harder to check by hand).

## R-2: Pan and tilt as spherical angles in the housing frame

- **Decision**: The beam direction in the housing frame is
  `d = (cos e · cos a, cos e · sin a, sin e)`, with azimuth `a` around `z` from the front and
  elevation `e` up from the base plane:
  `a = front_deg + s_pan · (pan_deg + pan_offset_deg)`, `e = up_deg + s_tilt · (tilt_deg + tilt_offset_deg)`,
  where `pan_deg` and `tilt_deg` are measured from the reference DMX value of the calibration,
  `s` is +1 for a normal axis and −1 for a mirrored one, and the fixture's invert flag flips `s`
  once more.
- **Rationale**: a yoke pans around the base normal and tilts the head in the vertical plane of
  the current azimuth; spherical angles with an unbounded elevation model that exactly, including
  a tilt past straight up (`cos e` turns negative and the beam comes down on the other side). The
  calibration (`front_deg`, `up_deg`, `s_pan`, `s_tilt`, reference values) covers any turn,
  mirroring or offset of a make without a list of cases.
- **Alternatives considered**: a tilt zero fixed at straight up (fails the Beamz, whose beam is
  horizontal at its reference); one rotation matrix per make (harder to enter as numbers).

## R-3: DMX values and degrees

- **Decision**: `deg = (v − ref) / v_max · range_deg`, with `v_max` 255 (coarse only) or 65535
  (coarse and fine as one 16-bit value), `ref` the reference DMX value of the calibration (default
  `v_max / 2` rounded down: 127 or 32767, half a step below the exact middle; an operator who
  needs the exact middle enters the calibration). The inverse rounds to the nearest whole value; the angle error of that
  rounding is part of the result.
- **Rationale**: linear is what the fixtures in use do; half a step is the best a DMX value can
  reach (owner: two precision bounds).
- **Alternatives considered**: a lookup table per make (no make in use needs it).

## R-4: Inverse and the choice among pairs

- **Decision**: Transform the target into the housing frame, `u = Rᵀ (p − position) / |p − position|`;
  `e₀ = asin(u_z)`, `a₀ = atan2(u_y, u_x)`. The candidates are `(a₀ + k·360, e₀)` and the flip
  `(a₀ + 180 + k·360, 180 − e₀)` for every `k` whose pan and tilt fall inside the axis ranges,
  turned into pan and tilt degrees through R-2. The winner has the smallest `max(|Δpan|, |Δtilt|)`
  against the current pan and tilt, then the smallest `|Δpan| + |Δtilt|`, then the pan nearest the
  middle of its range. With `|u_z|` within 1e-9 of 1 the azimuth is undefined; the current pan is
  kept. A target closer than 1 mm to the head is an error.
- **Rationale**: both axes move at once, so the larger move sets the time (spec assumption);
  the two tie rules make the result unique.
- **Alternatives considered**: numerical solving (slower, can miss a candidate); returning all
  pairs (owner chose the nearest).

## R-5: Zone test that never misses

- **Decision**: The cone has its apex at the head position, its axis along the beam and a
  half-angle `h = angle_deg.max / 2 + margin_deg`, with no end. A zone is tested in cells: a box
  is one cell, a prism starts as the box around it. Per cell: if the apex lies inside the zone, hit;
  if the sphere around the cell lies outside the cone (`angle(axis, centre − apex) − asin(r / dist) > h`),
  the cell is out (a cell whose sphere holds the apex is never out); if `h < 90` and all eight
  corners lie inside the cone, the cell is inside (only a cone under 90 degrees is convex), which
  for a box is a hit and for a prism cell is a hit when the cell also lies inside the floor
  outline; otherwise the cell splits into eight, down to a depth of 8. A wide beam (`h ≥ 90`, up to
  135 with the widest beam and margin) never takes the inside shortcut, so its cells end as out or
  as hits. A prism cell whose square does not touch the floor outline is out. A cell whose centre
  is a zone point inside the cone is a certain hit, for a cone of any width. A cell still
  undecided at the last depth counts as a hit. The angle tests compare cosines (the half-angle
  plus the angular radius of the sphere through the sum formulas), so a cell needs no inverse
  trigonometry, and the child nearest the centre line is walked first; both keep SC-005.
- **Rationale**: every step can only report "out" when the cell is certainly out, so a miss is
  never wrong (spec: undecided is a hit); the depth bounds the work. A `safety` property test
  compares the result with a dense sample of rays through the cone (SC-003).
- **Alternatives considered**: testing the centre line only (misses the margin, against the
  criterion); an exact cone–polyhedron test (more code, harder to prove, no gain once undecided
  counts as a hit).

## R-6: The calibration in the venue format

- **Decision**: `Profile` gains `calibration`, optional in the file (`#[serde(default)]`), written
  when it differs from the default, so the folders saved by DMX-12 stay byte for byte the same. The default: reference values in the middle, `front_deg` 0, `up_deg` 90 (straight
  out of the base), both axes normal. `Profile::check` refuses non-finite angles, angles outside
  −360..=360 and a reference value beyond the axis, with an error that switches the profile's
  fixtures off. The v1 import gives every profile the default; the import report lists it as a
  guessed value, so the operator knows to enter the real calibration. The format version stays 1.
- **Rationale**: a venue saved before this change loads unchanged with the default; no venue has
  been released.
- **Alternatives considered**: per-axis fields inside `Axis` (splits one calibration over three
  places); format version 2 (no reader of version 1 exists outside this repository).

## R-7: No maths crate

- **Decision**: own `Vec3` and 3x3 `Rotation` in `crates/aim`, `f64`, `Copy`, no allocation.
- **Rationale**: the feature needs a dot product, a cross product, a 3x3 multiply and a transpose;
  `nalgebra` or `glam` (C-10 research) would add a package for a few dozen lines.
  The calibration solver (later) may bring a crate in with its own decision.
- **Alternatives considered**: `glam` (f32 by default; the precision bound wants f64), `nalgebra`
  (large).

## R-8: `ARCH_CMD`

- **Decision**: propose `ARCH_CMD="! cargo tree --workspace --locked -e normal -i serial2 2>/dev/null | grep -q ."`
  for the owner (guardrail file). It fails as soon as any crate depends on `serial2`. DMX-14,
  which adds `crates/output`, narrows it to "only `crates/output`".
- **Rationale**: `project.config` names DMX-13 as the item that sets it; the rule of AGENTS.md
  section 7 that matters with two crates is that neither reaches the serial port.
- **Alternatives considered**: `cargo-deny` bans (already run by `security-native`, for licences
  and advisories; a second config is more to keep in step).
