//! A 3D vector and a 3x3 rotation in `f64`, enough for the aim maths (research R-1, R-7).

use std::ops::{Add, Mul, Neg, Sub};

/// A point or direction in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    /// To the front of the room or housing.
    pub x: f64,
    /// To the left.
    pub y: f64,
    /// Up, or out of the base.
    pub z: f64,
}

impl Vec3 {
    /// A vector from its parts.
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// From a venue point.
    pub fn from_point(p: venue::Point3) -> Self {
        Self::new(p.x, p.y, p.z)
    }

    /// Dot product.
    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Cross product.
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// Length.
    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    /// The unit vector in the same direction; `None` for a zero or non-finite vector.
    pub fn normalised(self) -> Option<Self> {
        let length = self.length();
        (length.is_finite() && length > 0.0).then(|| self * (1.0 / length))
    }

    /// True when every part is a finite number.
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// The angle to another vector in degrees, 0 to 180; both must be non-zero.
    pub fn angle_deg(self, other: Self) -> f64 {
        let cos = self.dot(other) / (self.length() * other.length());
        cos.clamp(-1.0, 1.0).acos().to_degrees()
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}

/// A rotation as a 3x3 matrix, rows first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotation {
    m: [[f64; 3]; 3],
}

impl Rotation {
    /// The placement of a head: yaw about `z`, then pitch about `y`, then roll about `x`, as the
    /// active rotation `Rz(yaw) · Ry(pitch) · Rx(roll)`; counterclockwise positive seen from the
    /// tip of each axis (research R-1). Pitch 180 turns `z` into `−z`: the head hangs.
    pub fn from_yaw_pitch_roll_deg(yaw: f64, pitch: f64, roll: f64) -> Self {
        let (sy, cy) = yaw.to_radians().sin_cos();
        let (sp, cp) = pitch.to_radians().sin_cos();
        let (sr, cr) = roll.to_radians().sin_cos();
        let rz = Self {
            m: [[cy, -sy, 0.0], [sy, cy, 0.0], [0.0, 0.0, 1.0]],
        };
        let ry = Self {
            m: [[cp, 0.0, sp], [0.0, 1.0, 0.0], [-sp, 0.0, cp]],
        };
        let rx = Self {
            m: [[1.0, 0.0, 0.0], [0.0, cr, -sr], [0.0, sr, cr]],
        };
        rz.then(ry).then(rx)
    }

    /// `self · other`: `other` acts first on a vector.
    fn then(self, other: Self) -> Self {
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| self.m[i][k] * other.m[k][j]).sum();
            }
        }
        Self { m }
    }

    /// The rotation applied to a vector.
    pub fn apply(self, v: Vec3) -> Vec3 {
        let [a, b, c] = self.m;
        Vec3::new(
            a[0] * v.x + a[1] * v.y + a[2] * v.z,
            b[0] * v.x + b[1] * v.y + b[2] * v.z,
            c[0] * v.x + c[1] * v.y + c[2] * v.z,
        )
    }

    /// The inverse rotation (the transpose).
    pub fn inverse(self) -> Self {
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = self.m[j][i];
            }
        }
        Self { m }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-12
    }

    #[test]
    fn dot_cross_length_and_normalise() {
        assert_eq!(X.dot(Y), 0.0);
        assert_eq!(Vec3::new(1.0, 2.0, 3.0).dot(Vec3::new(4.0, 5.0, 6.0)), 32.0);
        assert_eq!(X.cross(Y), Z);
        assert_eq!(Y.cross(Z), X);
        assert_eq!(Vec3::new(3.0, 4.0, 0.0).length(), 5.0);
        assert_eq!(
            Vec3::new(0.0, 0.0, 2.0).normalised(),
            Some(Vec3::new(0.0, 0.0, 1.0))
        );
        assert_eq!(Vec3::new(0.0, 0.0, 0.0).normalised(), None);
        assert_eq!(Vec3::new(f64::NAN, 0.0, 1.0).normalised(), None);
        assert!((X.angle_deg(Y) - 90.0).abs() < 1e-12);
    }

    #[test]
    fn each_angle_alone_turns_counterclockwise_about_its_axis() {
        let yaw = Rotation::from_yaw_pitch_roll_deg(90.0, 0.0, 0.0);
        assert!(close(yaw.apply(X), Y) && close(yaw.apply(Z), Z));
        let pitch = Rotation::from_yaw_pitch_roll_deg(0.0, 90.0, 0.0);
        assert!(close(pitch.apply(Z), X) && close(pitch.apply(X), -Z));
        let roll = Rotation::from_yaw_pitch_roll_deg(0.0, 0.0, 90.0);
        assert!(close(roll.apply(Y), Z) && close(roll.apply(Z), -Y));
    }

    #[test]
    fn combined_angles_are_yaw_then_pitch_then_roll_matrices() {
        // Rz(90) · Ry(90) · Rx(90) by hand: x → (0, 0, −1) → ... computed column by column.
        let r = Rotation::from_yaw_pitch_roll_deg(90.0, 90.0, 90.0);
        // Rx(90): x → x; Ry(90): x → −z; Rz(90): −z → −z.
        assert!(close(r.apply(X), -Z));
        // Rx(90): y → z; Ry(90): z → x; Rz(90): x → y.
        assert!(close(r.apply(Y), Y));
        // Rx(90): z → −y; Ry(90): −y → −y; Rz(90): −y → x.
        assert!(close(r.apply(Z), X));
    }

    #[test]
    fn pitch_180_maps_z_to_minus_z() {
        let r = Rotation::from_yaw_pitch_roll_deg(0.0, 180.0, 0.0);
        assert!(close(r.apply(Z), -Z));
    }

    #[test]
    fn the_inverse_undoes_the_rotation() {
        let r = Rotation::from_yaw_pitch_roll_deg(31.0, -47.0, 122.0);
        let v = Vec3::new(0.3, -1.2, 2.5);
        assert!(close(r.inverse().apply(r.apply(v)), v));
        assert!(close(r.apply(r.inverse().apply(v)), v));
    }
}
