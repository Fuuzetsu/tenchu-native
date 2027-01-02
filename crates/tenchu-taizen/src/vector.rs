//! Scalar equivalents of the game's vector helpers. Three-lane stores
//! intentionally keep the previous homogeneous coordinate.
#![allow(non_snake_case)]
use crate::Game;
use glam::{Mat4, Vec3, Vec4};

impl Game {
    pub(crate) fn vec3(&self, p: i32) -> Vec3 {
        Vec3::new(self.f32(p), self.f32(p + 4), self.f32(p + 8))
    }
    pub(crate) fn vec4(&self, p: i32) -> Vec4 {
        self.vec3(p).extend(self.f32(p + 12))
    }
    pub(crate) fn write3(&self, p: i32, v: Vec3) {
        self.put_f32(p, v.x);
        self.put_f32(p + 4, v.y);
        self.put_f32(p + 8, v.z);
    }
    pub(crate) fn write4(&self, p: i32, v: Vec4) {
        self.write3(p, v.truncate());
        self.put_f32(p + 12, v.w);
    }
    pub(crate) fn matrix(&self, p: i32) -> Mat4 {
        Mat4::from_cols(
            self.vec4(p),
            self.vec4(p + 16),
            self.vec4(p + 32),
            self.vec4(p + 48),
        )
    }
    pub(crate) fn write_matrix(&self, p: i32, m: Mat4) {
        for i in 0..4 {
            self.write4(p + i * 16, m.col(i as usize));
        }
    }
    pub(crate) fn storeVector(&self, d: i32, s: i32) {
        self.write4(d, self.vec4(s));
    }
    pub(crate) fn copyXYZ(&self, d: i32, s: i32) {
        self.write3(d, self.vec3(s));
    }
    pub(crate) fn defaultVector(&self, d: i32) {
        self.write4(d, Vec4::W);
    }
    pub(crate) fn zeroVector(&self, d: i32) {
        self.write4(d, Vec4::ZERO);
    }
    pub(crate) fn accumulateVector(&self, d: i32, s: i32) {
        self.addVector(d, d, s);
    }
    pub(crate) fn addVector(&self, d: i32, a: i32, b: i32) {
        self.write4(d, self.vec4(a) + self.vec4(b));
    }
    pub(crate) fn addXYZ(&self, d: i32, a: i32, b: i32) {
        self.write3(d, self.vec3(a) + self.vec3(b));
    }
    pub(crate) fn subtractPosition(&self, d: i32, s: i32) {
        self.subtractXYZ(d, d, s);
    }
    pub(crate) fn subtractVector(&self, d: i32, a: i32, b: i32) {
        self.write4(d, self.vec4(a) - self.vec4(b));
    }
    pub(crate) fn subtractXYZ(&self, d: i32, a: i32, b: i32) {
        self.write3(d, self.vec3(a) - self.vec3(b));
    }
    pub(crate) fn dotXYZ(&self, a: i32, b: i32) -> f32 {
        self.vec3(a).dot(self.vec3(b))
    }
    pub(crate) fn crossProduct(&self, d: i32, a: i32, b: i32) {
        self.write4(d, self.vec3(a).cross(self.vec3(b)).extend(0.0));
    }
    pub(crate) fn lengthSquaredXYZ(&self, s: i32) -> f32 {
        self.vec3(s).length_squared()
    }
    pub(crate) fn distanceSquaredXYZ(&self, a: i32, b: i32) -> f32 {
        (self.vec3(a) - self.vec3(b)).length_squared()
    }
    pub(crate) fn distanceSquaredXZ(&self, a: i32, b: i32) -> f32 {
        let v = self.vec3(a) - self.vec3(b);
        v.x * v.x + v.z * v.z
    }
    pub(crate) fn normalizeXYZ(&self, d: i32, s: i32) {
        self.write4(d, normal(self.vec3(s)));
    }
    pub(crate) fn normalizeInPlace(&self, s: i32) {
        self.normalizeXYZ(s, s);
    }
    pub(crate) fn squareVector(&self, d: i32, s: i32) {
        let v = self.vec4(s);
        self.write4(d, v * v);
    }
    pub(crate) fn minVector(&self, d: i32, a: i32, b: i32) {
        self.write4(d, self.vec4(a).min(self.vec4(b)));
    }
    pub(crate) fn maxVector(&self, d: i32, a: i32, b: i32) {
        self.write4(d, self.vec4(a).max(self.vec4(b)));
    }
    pub(crate) fn scaleVector(&self, d: i32, s: i32, scale: f32) {
        self.write4(d, self.vec4(s) * scale);
    }
    pub(crate) fn scaleXYZ(&self, d: i32, scale: f32, s: i32) {
        self.write3(d, self.vec3(s) * scale);
    }
    pub(crate) fn scaleVectorXYZ(&self, d: i32, scale: f32) {
        self.scaleXYZ(d, scale, d);
    }
    pub(crate) fn offsetPoint(&self, d: i32, p: i32, v: i32, amount: f32) {
        self.write3(d, self.vec3(p) + self.vec3(v) * amount);
    }
    pub(crate) fn moveAlongVector(&self, p: i32, v: i32, amount: f32) {
        self.offsetPoint(p, p, v, amount);
    }
    pub(crate) fn defaultMatrix(&self, d: i32) {
        self.write_matrix(d, Mat4::IDENTITY);
    }
    pub(crate) fn copyMatrix(&self, d: i32, s: i32) {
        self.write_matrix(d, self.matrix(s));
    }
    pub(crate) fn multiplyMatrices(&self, d: i32, a: i32, b: i32) {
        self.write_matrix(d, self.matrix(a) * self.matrix(b));
    }
    pub(crate) fn translateMatrix(&self, d: i32, p: i32) {
        self.storeVector(d + 48, p);
    }
    pub(crate) fn rotateMatrixX(&self, d: i32, s: i32, angle: f32) {
        self.write_matrix(d, Mat4::from_rotation_x(angle) * self.matrix(s));
    }
    pub(crate) fn rotateMatrixY(&self, d: i32, s: i32, angle: f32) {
        self.write_matrix(d, Mat4::from_rotation_y(angle) * self.matrix(s));
    }
    pub(crate) fn rotateMatrixZ(&self, d: i32, s: i32, angle: f32) {
        self.write_matrix(d, Mat4::from_rotation_z(angle) * self.matrix(s));
    }
    pub(crate) fn loadTransform(&self, m: i32) {
        self.transform.set(self.matrix(m));
    }
    pub(crate) fn transformVector(&self, d: i32, s: i32) {
        self.write4(d, self.transform.get() * self.vec4(s));
    }
    pub(crate) fn transformInPlace(&self, p: i32) {
        self.transformVector(p, p);
    }
    pub(crate) fn loadBoundsTransform(&self, m: i32) {
        self.bounds.set(self.matrix(m));
    }
    pub(crate) fn transformCorner(&self, d: i32, s: i32) {
        self.write4(d, self.bounds.get() * self.vec4(s));
    }
    pub(crate) fn transformCornerInPlace(&self, p: i32) {
        self.transformCorner(p, p);
    }
    pub(crate) fn joint_matrix(&self, out: i32, q: i32) {
        let [x, y, z, w] = self.vec4(q).to_array();
        let left = Mat4::from_cols(
            Vec4::new(w, -z, y, x),
            Vec4::new(z, w, -x, y),
            Vec4::new(-y, x, w, z),
            Vec4::new(-x, -y, -z, w),
        );
        let right = Mat4::from_cols(
            Vec4::new(w, -z, y, -x),
            Vec4::new(z, w, -x, -y),
            Vec4::new(-y, x, w, -z),
            self.vec4(q),
        );
        self.write_matrix(out, left * right);
    }
    pub(crate) fn unpack_joint(&self, out: i32, p: i32, rotation: bool) {
        let scale = if rotation { 1. / 4096. } else { 1. / 32. };
        let v = |i| self.i16(p + i) as f32 * scale;
        self.write4(
            out,
            Vec4::new(v(0), v(2), v(4), if rotation { v(6) } else { 1. }),
        );
    }
    pub(crate) fn project_height(&self, out: i32, a: i32, b: i32, c: i32) -> f32 {
        let c = self.vec3(c);
        let n = (self.vec3(a) - c).cross(self.vec3(b) - c);
        if n.y != 0.0 {
            let delta = (self.vec3(out) - c) * n;
            self.put_f32(out + 4, -((delta.x + delta.z) * n.y.recip() - c.y));
        }
        n.y
    }
    pub(crate) fn round_contact(&self, d: i32, s: i32) {
        let v = self.vec3(s) * 1000.;
        let [x, y, z] = v.to_array().map(f32::round_ties_even);
        self.write4(d, (Vec3::new(x, y, z) * 0.001).extend(1.));
    }
    pub(crate) fn triangle_bounds(&self, lo: i32, hi: i32, a: i32, b: i32, c: i32) {
        let (a, b, c) = (self.vec3(a), self.vec3(b), self.vec3(c));
        self.write3(lo, a.min(b).min(c));
        self.write3(hi, a.max(b).max(c));
    }
    pub(crate) fn triangle_normal(&self, d: i32, a: i32, b: i32, c: i32) {
        let a = self.vec3(a);
        self.write4(d, normal((self.vec3(b) - a).cross(self.vec3(c) - a)));
    }
    pub(crate) fn remaining_radius(&self, p: i32) -> f32 {
        let view = self.map_sphere.get();
        let d = self.vec4(p) - view;
        view.w - (d.x * d.x + d.y * d.y)
    }
    pub(crate) fn random_lanes<const N: usize>(&self) -> [f32; N] {
        let mut rng = self.particles.get();
        let lanes = rng.lanes();
        self.particles.set(rng);
        lanes
    }
    pub(crate) fn particle_random(&self) -> f32 {
        self.random_lanes::<1>()[0]
    }
    pub(crate) fn random_vector(&self) -> Vec4 {
        Vec4::from_array(self.random_lanes())
    }
}

/// Unpacked VFPU RCX state. The UMD uses the power-on stream independently
/// of the scalar rand() used for gameplay and spherical particle spawns.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct EffectRng {
    linear: u32,
    shifts: u32,
    older: u32,
    newer: u32,
    carry: u32,
}

impl Default for EffectRng {
    fn default() -> Self {
        Self {
            linear: 1,
            shifts: 2,
            older: 4,
            newer: 8,
            carry: 0,
        }
    }
}

impl EffectRng {
    fn word(&mut self) -> u32 {
        self.linear = self.linear.wrapping_mul(69069).wrapping_add(1);
        self.shifts ^= self.shifts << 13;
        self.shifts ^= self.shifts >> 17;
        self.shifts ^= self.shifts << 5;

        let base = u64::from(self.older) + u64::from(self.carry);
        let last = u64::from(self.newer);
        self.carry = ((base + last / 2) >> 32) as u32;
        self.older = self.newer;
        self.newer = (base + 2 * last) as u32;
        self.linear
            .wrapping_add(self.shifts)
            .wrapping_add(self.newer)
    }

    fn lanes<const N: usize>(&mut self) -> [f32; N] {
        // vrndf1 writes the highest requested lane first.
        let mut values = [0.; N];
        for value in values.iter_mut().rev() {
            *value = f32::from_bits(0x3f80_0000 | (self.word() & 0x7f_ffff)) - 1.;
        }
        values
    }
}

fn normal(v: Vec3) -> Vec4 {
    let squared = v.length_squared();
    if squared == 0.0 {
        Vec4::W
    } else {
        (v * squared.sqrt().recip()).extend(1.)
    }
}

#[cfg(test)]
mod tests {
    use super::EffectRng;
    use sha2::{Digest, Sha256};

    #[test]
    fn vfpu_power_on_stream_and_lane_order() {
        // Hash of 256 scalar outputs, then a separate vrndi.q observation
        // with seed 0x12345678, from the PSP measurements in SOURCES.md.
        let mut rng = EffectRng::default();
        let mut hash = Sha256::new();
        for _ in 0..256 {
            hash.update(rng.word().to_le_bytes());
        }
        assert_eq!(
            format!("{:x}", hash.finalize()),
            "f1808d275611417d2f3f66137b8449ca828519e3c46099314c56e62f6d646dd6"
        );
        let seed = 0x12345678;
        let mut rng = EffectRng {
            linear: seed,
            shifts: seed,
            older: seed,
            newer: seed,
            carry: seed,
        };
        let mantissa = |v: f32| (v + 1.).to_bits() & 0x7f_ffff;
        assert_eq!(
            rng.lanes().map(mantissa),
            [0x2e3534, 0x03c0e3, 0x3065e1, 0x2f0a9e]
        );
        assert_eq!(rng.lanes().map(mantissa), [0x7a70d8, 0x248f57, 0x35c17d]);
        assert_eq!(rng.word(), 0x213c6031);
    }
}
