//! RotMatrixX/Y/Z left-multiply the supplied matrix. Keep the rotation
//! factors separate so repeated turns retain their original order.
use super::trig::sin_cos;
use glam::{Mat4, Vec3, Vec4};

pub(crate) fn x(angle: f32) -> Mat4 {
    let (s, c) = sin_cos(angle);
    Mat4::from_cols(
        Vec4::X,
        Vec4::new(0., c, s, 0.),
        Vec4::new(0., -s, c, 0.),
        Vec4::W,
    )
}

pub(crate) fn y(angle: f32) -> Mat4 {
    let (s, c) = sin_cos(angle);
    Mat4::from_cols(
        Vec4::new(c, 0., -s, 0.),
        Vec4::Y,
        Vec4::new(s, 0., c, 0.),
        Vec4::W,
    )
}

pub(crate) fn z(angle: f32) -> Mat4 {
    let (s, c) = sin_cos(angle);
    Mat4::from_cols(
        Vec4::new(c, s, 0., 0.),
        Vec4::new(-s, c, 0., 0.),
        Vec4::Z,
        Vec4::W,
    )
}

pub(crate) fn axis(axis: Vec3, angle: f32, translation: Vec4) -> Mat4 {
    let (sin, cos) = sin_cos(-angle);
    let side = axis * sin;
    let mut x = axis * axis.x * (1. - cos);
    let mut y = axis * axis.y * (1. - cos);
    let mut z = axis * axis.z * (1. - cos);
    x += Vec3::new(cos, -side.z, side.y);
    y += Vec3::new(side.z, cos, -side.x);
    z += Vec3::new(-side.y, side.x, cos);
    Mat4::from_cols(x.extend(0.), y.extend(0.), z.extend(0.), translation)
}
