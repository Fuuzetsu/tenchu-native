//! Original view volume used by gameplay effects, independent of the host viewport.
use crate::{
    math::normalized,
    motion::{product, transform},
    player::View,
};
use glam::{Mat4, Vec2, Vec3, Vec4};

#[derive(Debug, Clone, Copy)]
pub struct Projection {
    pub eye: Vec3,
    pub view: Mat4,
    pub matrix: Mat4,
    pub focal_length: f32,
    pub scale_y: f32,
    pub clip_x: [i32; 2],
}

fn roll_up(axis: Vec3, up: Vec3, roll: f32) -> Vec3 {
    let (s, c) = (-roll).sin_cos();
    let v = axis * s;
    let mut x = axis * axis.x * (1. - c);
    let mut y = axis * axis.y * (1. - c);
    let mut z = axis * axis.z * (1. - c);
    x.x += c;
    x.y -= v.z;
    x.z += v.y;
    y.x += v.z;
    y.y += c;
    y.z -= v.x;
    z.x -= v.y;
    z.y += v.x;
    z.z += c;
    x * up.x + y * up.y + z * up.z
}

impl Default for Projection {
    fn default() -> Self {
        Self::player(View::default(), 450.)
    }
}

impl Projection {
    pub fn player(view: View, focal_length: f32) -> Self {
        Self::camera(view, focal_length, Vec2::splat(2048.), 0.)
    }

    pub(crate) fn camera(view: View, focal_length: f32, center: Vec2, roll: f32) -> Self {
        let eye = view.eye;
        let sight = normalized(view.target - eye);
        let level = if 29900. < eye.y && eye.y < 30100. {
            32500.
        } else {
            30000.
        };
        let up = if sight.x == 0. && sight.z == 0. {
            Vec3::NEG_Z
        } else {
            let dot = -sight.y * (level - eye.y);
            normalized(Vec3::new(
                dot * sight.x,
                level + dot * sight.y - eye.y,
                dot * sight.z,
            ))
        };
        let up = if roll != 0. {
            roll_up(sight, up, roll)
        } else {
            up
        };
        let right = normalized(up.cross(sight));
        let down = normalized(sight.cross(right));
        let axes = Mat4::from_cols(right.extend(0.), down.extend(0.), sight.extend(0.), Vec4::W)
            .transpose();
        let world = product(axes, Mat4::from_translation(-eye));
        let scale_y = 0.625;
        let near = 0.5;
        let far = 6553600.;
        let max_depth = 230000000.;
        let lens = Mat4::from_cols(
            Vec4::X * focal_length,
            Vec4::Y * (focal_length * scale_y),
            Vec4::new(center.x, center.y, -max_depth * near / (far - near), 1.),
            Vec4::Z * (far * near * max_depth / (far - near)),
        );
        Self {
            eye,
            view: world,
            matrix: product(lens, world),
            focal_length,
            scale_y,
            clip_x: [22272, 43264],
        }
    }

    /// RotTransPersfw1w truncates Z even outside the X/Y clip window.
    pub fn focus_depth(&self, point: Vec3) -> f32 {
        let clip = transform(self.matrix, point.extend(1.));
        let z = (clip.z * (1. / clip.w)) as i32;
        (z as f32 / 230000000.).clamp(0., 1.)
    }

    pub fn project(&self, p: Vec3) -> Option<Vec4> {
        let (point, visible) = self.project_visible(p)?;
        visible.then_some(point)
    }

    pub(crate) fn project_visible(&self, p: Vec3) -> Option<(Vec4, bool)> {
        let clip = transform(self.matrix, p.extend(1.));
        let w = clip.w as i32;
        if !(1..=0x489c4000).contains(&w) {
            return None;
        }
        let projected = clip.with_w(1.) * (1. / clip.w);
        let x = (projected.x * 16.) as i32;
        let y = (projected.y * 16.) as i32;
        let visible =
            (self.clip_x[0]..=self.clip_x[1]).contains(&x) && (24288..=41248).contains(&y);
        Some((projected, visible))
    }

    pub(crate) fn particle_range(&self, p: Vec3) -> bool {
        (p - self.eye).length() <= 2000. + 2. * (self.focal_length - 450.)
    }

    pub fn billboard(&self, p: Vec3, size: Vec2, rotation: Option<f32>) -> bool {
        if !self.particle_range(p) {
            return false;
        }
        let Some(point) = self.project(p) else {
            return false;
        };
        let (x, y) = if let Some(angle) = rotation {
            let (s, c) = crate::math::sin_cos(angle);
            let scale = point.w * self.focal_length;
            (scale * c * size.x, scale * s * size.x)
        } else {
            (
                size.x * point.w * self.focal_length,
                size.y * point.w * self.focal_length * self.scale_y,
            )
        };
        (x * 16.) as i32 <= 8192 && (y * 16.) as i32 <= 7680
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_bounds_use_signed_rotated_extents_and_original_distance() {
        let camera = Projection::player(
            View {
                target: Vec3::Z,
                ..Default::default()
            },
            450.,
        );
        let point = Vec3::Z * 100.;
        assert!(camera.project(-point).is_none());
        assert_eq!(
            camera.project(point).unwrap().truncate().truncate(),
            Vec2::splat(2048.)
        );
        assert!(camera.billboard(point * 20., Vec2::ONE, None));
        assert!(!camera.billboard(point * 20.01, Vec2::ONE, None));
        let wide = Vec2::splat(200.);
        assert!(!camera.billboard(point, wide, Some(0.)));
        assert!(camera.billboard(point, wide, Some(std::f32::consts::PI)));
    }
}
