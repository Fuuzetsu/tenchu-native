//! Original view volume used by gameplay effects, independent of the host viewport.
use crate::{
    math::{normalized, wrap},
    motion::{product, transform},
    player::View,
};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::f32::consts::FRAC_PI_4;

#[derive(Debug, Clone, Copy)]
pub struct Projection {
    pub eye: Vec3,
    pub target: Vec3,
    pub view: Mat4,
    pub matrix: Mat4,
    pub focal_length: f32,
    pub scale_y: f32,
    pub clip_x: [i32; 2],
}

fn camera_axes(eye: Vec3, target: Vec3) -> (Vec3, Vec3) {
    let sight = normalized(target - eye);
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
    (sight, up)
}

/// camGetMatrixAngle extracts Euler Y before camera roll is applied.
pub(crate) fn camera_yaw(eye: Vec3, target: Vec3) -> f32 {
    let (forward, up) = camera_axes(eye, target);
    let up = normalized(up);
    let right = normalized(up.cross(forward));
    let plus = 1. + forward.x;
    let minus = 1. - forward.x;
    let (sin_sum, cos_sum, sin_diff, cos_diff) = if minus == 0. {
        (right.y, up.y, 0., 1.)
    } else if plus == 0. {
        (0., 1., -right.y, up.y)
    } else {
        (
            (up.z + right.y) / plus,
            (up.y - right.z) / plus,
            (up.z - right.y) / minus,
            (up.y + right.z) / minus,
        )
    };
    let sum = crate::math::atan2(sin_sum, cos_sum);
    let diff = crate::math::atan2(sin_diff, cos_diff);
    let z = wrap((sum - diff) / 2.);
    let divisor = if (FRAC_PI_4..=3. * FRAC_PI_4).contains(&z.abs()) {
        -up.x / crate::math::trig::sin(z)
    } else {
        right.x / crate::math::trig::cos(z)
    };
    wrap(crate::math::atan2(forward.x, divisor))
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

fn lens(center: Vec2, focal_length: f32, scale_y: f32, max_depth: f32) -> Mat4 {
    let near = 0.5;
    let far = 6553600.;
    Mat4::from_cols(
        Vec4::X * focal_length,
        Vec4::Y * (focal_length * scale_y),
        Vec4::new(center.x, center.y, -max_depth * near / (far - near), 1.),
        Vec4::Z * (far * near * max_depth / (far - near)),
    )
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

    pub fn camera(view: View, focal_length: f32, center: Vec2, roll: f32) -> Self {
        Self::camera_depth(view, focal_length, center, roll, 230000000.)
    }

    pub(crate) fn camera_depth(
        view: View,
        focal_length: f32,
        center: Vec2,
        roll: f32,
        depth: f32,
    ) -> Self {
        let eye = view.eye;
        let (sight, up) = camera_axes(eye, view.target);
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
        let lens = lens(center, focal_length, scale_y, depth);
        Self {
            eye,
            target: view.target,
            view: world,
            matrix: product(lens, world),
            focal_length,
            scale_y,
            clip_x: [22272, 43264],
        }
    }

    /// Models test the camera's original depth range before the host
    /// normalizes Z. Center, roll and focal length stay the same.
    pub(crate) fn model_matrix(&self, depth: f32) -> Mat4 {
        let mut matrix = self.matrix;
        let [_, _, z, offset] = lens(Vec2::ZERO, 0., 0., depth).row(2).to_array();
        matrix.x_axis.z = z * self.view.x_axis.z;
        matrix.y_axis.z = z * self.view.y_axis.z;
        matrix.z_axis.z = z * self.view.z_axis.z;
        matrix.w_axis.z = z * self.view.w_axis.z + offset;
        matrix
    }

    /// RotTransPersfw1w truncates Z even outside the X/Y clip window.
    pub fn focus_depth(&self, point: Vec3) -> f32 {
        let clip = transform(self.matrix, point.extend(1.));
        let z = (clip.z * (1. / clip.w)) as i32;
        (z as f32 / 230000000.).clamp(0., 1.)
    }

    /// Three far planes followed by the near plane, in reversed host depth.
    pub fn defocus(
        &self,
        view: View,
        fog: tenchu_assets::kurenai::scenery::Fog,
        gameplay: bool,
    ) -> [f32; 4] {
        let mut planes = [0.; 4];
        if fog.depth <= 0. || (fog.near_defocus <= 0. && fog.far_defocus <= 0.) {
            return planes;
        }
        let matrix = product(
            lens(
                Vec2::splat(2048.),
                self.focal_length,
                self.scale_y,
                fog.depth,
            ),
            self.view,
        );
        let delta = view.target - view.eye;
        let square = delta * delta;
        let length = (square.z + (square.x + square.y)).sqrt();
        let direction = normalized(delta);
        let project = |distance: f32| {
            let point = view.eye + direction * distance;
            let clip = transform(matrix, point.extend(1.));
            ((clip.z * (1. / clip.w)) as i32).clamp(0, 0xffefff) as f32
        };
        if fog.far_defocus > 0. {
            let mut distance = fog.far_defocus + length;
            if gameplay {
                distance *= self.focal_length / 450.;
            }
            let step = project(distance) / 8.;
            let mut band = 5. * step;
            for (i, plane) in planes[..3].iter_mut().enumerate() {
                *plane = band.trunc() / fog.depth;
                band += step * (i + 1) as f32;
            }
        }
        if fog.near_defocus > 0. {
            planes[3] = project((length - fog.near_defocus).max(0.)) / fog.depth;
        }
        planes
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
    use std::f32::consts::{FRAC_PI_6, SQRT_2};

    #[test]
    fn matrix_yaw_tracks_pitch_and_both_horizontal_poles() {
        for side in [-1., 1.] {
            assert_eq!(
                camera_yaw(Vec3::ZERO, Vec3::X * side),
                f32::from_bits(0x3fc9_0fda) * side
            );
            let target = Vec3::new(side, SQRT_2, 1.);
            assert!((camera_yaw(Vec3::ZERO, target) - side * FRAC_PI_6).abs() < 1e-6);
        }
    }

    #[test]
    fn defocus_steps_truncate_in_stage_depth_before_host_normalization() {
        let view = View {
            target: Vec3::Z * 250.,
            ..Default::default()
        };
        let fog = tenchu_assets::kurenai::scenery::Fog {
            depth: 50_000_000.,
            far_defocus: 750.,
            near_defocus: 125.,
            ..Default::default()
        };
        let camera = Projection::player(view, 225.);
        let planes = |game| {
            camera
                .defocus(view, fog, game)
                .map(|z| (z * fog.depth).round() as u32)
        };
        assert_eq!(planes(false), [15622, 18747, 24996, 199996]);
        assert_eq!(planes(true), [31247, 37497, 49996, 199996]);
    }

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
