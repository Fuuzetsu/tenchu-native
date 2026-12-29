//! Fixed 450-unit lens used by 2D effects, independent of the world camera.
use super::Particle;
use crate::math::normalized;
use glam::Vec3;
use tenchu_assets::kurenai::{
    effects::Recipe,
    ui::{Blend, Quad},
};

fn fixed(v: f32) -> f32 {
    (v * 16.).trunc() / 16.
}

pub(crate) fn project(p: Vec3) -> Option<[f32; 2]> {
    if !(1..=0x489c4000).contains(&(p.z as i32)) {
        return None;
    }
    let w = 1. / p.z;
    let x = fixed((450. * p.x + 2048. * p.z) * w);
    let y = fixed((281.25 * p.y + 2048. * p.z) * w);
    if !(1392. ..=2704.).contains(&x) || !(1468. ..=2628.).contains(&y) {
        return None;
    }
    Some([x - 1792., y - 1936.])
}

pub(crate) fn extents(p: &Particle) -> Option<([f32; 2], [f32; 2])> {
    let center = project(p.position)?;
    let w = 1. / p.position.z;
    let x = fixed(p.size.x * w * 450.);
    let y = fixed(p.size.y * w * 450. * 0.625);
    (x <= 512. && y <= 480.).then_some((center, [x, y]))
}

fn uv(p: &Particle, r: &Recipe, offset: f32) -> [f32; 4] {
    let [u, v] = p.uv.map(|n| f32::from(n) + offset);
    let [w, h] = r.texture.extent.map(f32::from);
    [u, v, u + w, v + h]
}

pub(crate) fn billboard(p: &Particle, r: &Recipe, page: usize, blend: Blend) -> Option<Quad> {
    let ([x, y], [w, h]) = extents(p)?;
    Some(Quad::rect(
        page,
        [x - w, y - h, x + w, y + h],
        uv(p, r, 0.5),
        p.color,
        blend,
    ))
}

pub(crate) fn velocity(p: &Particle, r: &Recipe, page: usize, blend: Blend) -> Option<Quad> {
    let forward = normalized(p.velocity);
    let side = normalized(Vec3::Z.cross(forward)) * p.size.x;
    let end = p.position + forward * p.size.y;
    let mut quad = Quad::rect(page, [0.; 4], uv(p, r, 0.), p.color, blend);
    quad.xy = [
        project(end - side)?,
        project(end + side)?,
        project(p.position - side)?,
        project(p.position + side)?,
    ];
    Some(quad)
}
