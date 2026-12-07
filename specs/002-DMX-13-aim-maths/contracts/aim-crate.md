# Contract: `crates/aim` public API (DMX-13)

Callers: the safety check (DMX-14), the engine (DMX-15) and the 3D view (DMX-17). Types:
[data-model.md](../data-model.md). Names are the planned ones; the signatures are the contract.

```rust
impl Head {
    /// From a placed fixture and its profile. Fails when `Profile::check` or `Fixture::check`
    /// reports an error, on non-finite values, bad ranges, or a beam angle over 180 degrees.
    pub fn new(fixture: &venue::Fixture, profile: &venue::Profile) -> Result<Head, AimError>;

    /// FR-001, FR-009: the beam for a pan and tilt in degrees (ignored on axes the head lacks).
    pub fn beam(&self, at: PanTilt) -> Result<Beam, AimError>;

    /// FR-002: DMX values to degrees and back, per axis.
    pub fn to_degrees(&self, pan_dmx: u16, tilt_dmx: u16) -> Result<PanTilt, AimError>;
    pub fn to_dmx(&self, at: PanTilt) -> Result<Aim, AimError>;

    /// FR-003 to FR-006: the pan and tilt nearest `current` whose beam passes through `point`.
    pub fn aim_at(&self, point: Vec3, current: PanTilt) -> Result<Aim, AimError>;
}

/// FR-008: the beam cone with its margin against a zone; undecided is `ZoneHit::Hit`.
pub fn beam_hits_zone(beam: &Beam, zone: &venue::Shape) -> ZoneHit;
```

Guarantees:

- `aim_at` never returns a clamped aim: a point out of reach is an `AimError::Unreachable`.
- For every `Aim` returned, `beam(aim.pan_tilt)` passes through the point within 0.1 degree.
- `beam_hits_zone` returns `Miss` only when no ray of the cone enters the zone.
- No function panics or allocates.

Venue side (`crates/venue`): `Profile.calibration: Calibration`, `Calibration::default()`,
`AxisDirection::{Normal, Mirrored}`, checked in `Profile::check`; format version unchanged.
