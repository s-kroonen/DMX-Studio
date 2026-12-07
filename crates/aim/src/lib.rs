//! Aim maths (DMX-13): where the beam of a placed head points for a pan and tilt, the pan and
//! tilt that put the beam on a point in the room, and whether a beam can reach a zone.
//!
//! The safety check (DMX-14), the engine (DMX-15) and the 3D view (DMX-17) all use these
//! functions, so what the operator sees is what the safety check checks (FR-011).
//!
//! Units and frames: metres and degrees; the room frame of the venue model (origin at the room
//! centre on the floor, `z` up). The housing frame of a head has `x` to the front (the side of
//! the display), `y` to the left and `z` out of the base. The placement turns housing vectors
//! into room vectors with `Rz(yaw) · Ry(pitch) · Rx(roll)`.
//!
//! Every call after [`Head::new`] works on `Copy` values and allocates nothing.

mod aim;
mod beam;
mod dmx;
mod error;
mod head;
mod vec3;
mod zone_test;

pub use beam::Beam;
pub use dmx::{Aim, Dmx};
pub use error::{AimError, Reason};
pub use head::{Head, PanTilt};
pub use vec3::{Rotation, Vec3};
pub use zone_test::{ZoneHit, beam_hits_zone};
