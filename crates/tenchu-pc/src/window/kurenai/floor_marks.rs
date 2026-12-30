//! Project the original floor particles onto the visible fixed stage mesh.
use super::weather::UNITS;
use crate::visuals::surfaces::{Stamp, Surfaces};
use glam::{Vec2, Vec3};
use std::collections::HashMap;
use tenchu_kurenai::{
    particles::render::{self, Primitive, Stain, Vertex},
    projection::Projection,
};

#[derive(Clone, Copy)]
struct Point {
    position: Vec3,
    uv: Vec2,
    opacity: f32,
}

#[derive(Default)]
pub(super) struct Patches {
    triangles: HashMap<[[u32; 3]; 3], Vec<[Point; 3]>>,
    count: usize,
}

pub(super) struct Floor<'a> {
    pub surfaces: &'a Surfaces,
    pub patches: &'a mut Patches,
}

fn clip(floor: &Surfaces, [a, b, c]: [Vec3; 3]) -> Vec<[Point; 3]> {
    let x = (b - a) * (0.5 * UNITS);
    let y = (c - a) * (0.5 * UNITS);
    // normal_quad scales the two diagonals separately. For a growing
    // pool the U and V edges generally meet at an oblique angle.
    let n = x.cross(y).normalize_or_zero();
    let u = y.cross(n).normalize_or_zero();
    let v = n.cross(x).normalize_or_zero();
    let half = Vec2::new(u.dot(x), v.dot(y));
    if half.min_element() < 0.01 {
        return Vec::new();
    }
    let stamp = Stamp {
        // Both attachment paths in Particle::stain lift the centre 1.5 cm.
        center: ((b + c) * 0.5 + Vec3::Y * 1.5) * UNITS,
        normal: if n.y > 0. { -n } else { n },
        radius: (x + y).length().max((x - y).length()),
        depth: 50.,
        seed: 0,
        shape: None,
    };
    let vertices = floor.project_axes(&stamp, u, v, half);
    if vertices.len() > 3072 {
        return Vec::new();
    }
    vertices
        .chunks_exact(3)
        .map(|tri| {
            std::array::from_fn(|i| {
                let p = tri[i];
                Point {
                    position: Vec3::from(p.position) / UNITS,
                    uv: (Vec2::new(p.color[0], p.color[1]) * 0.5 + Vec2::splat(0.5))
                        .clamp(Vec2::ZERO, Vec2::ONE),
                    opacity: (p.opacity / 0.92).min(1.),
                }
            })
        })
        .collect()
}

impl Floor<'_> {
    pub fn draw(
        &mut self,
        stain: &Stain,
        scale: f32,
        view: Projection,
        quad: [Vertex; 4],
        mut emit: impl FnMut(Primitive),
    ) {
        let [a, b, c, _] = stain.corners(scale);
        let key = [a, b, c].map(|p| p.to_array().map(f32::to_bits));
        let patches = &mut *self.patches;
        if patches.count >= 16_384 || patches.triangles.len() >= 1024 {
            *patches = Patches::default();
        }
        let triangles = patches.triangles.entry(key).or_insert_with(|| {
            let triangles = clip(self.surfaces, [a, b, c]);
            patches.count += triangles.len();
            triangles
        });
        if triangles.is_empty() {
            // A moving prop or an untextured collision plane may have no
            // corresponding fixed SMP face.
            emit(Primitive::Quad(quad));
            return;
        }
        let start = Vec2::from(quad[0].uv);
        let extent = Vec2::from(quad[3].uv) - start;
        let project = |p: Point| {
            let mut color = quad[0].color;
            color[3] = (f32::from(color[3]) * p.opacity).round() as u8;
            Some(Vertex {
                position: render::project(view, p.position)?,
                uv: (start + extent * p.uv).to_array(),
                color,
            })
        };
        for tri in triangles {
            if let [Some(a), Some(b), Some(c)] = tri.map(project) {
                emit(Primitive::Triangle([a, b, c]));
            }
        }
    }
}

#[test]
fn kurenai_stain_clips_a_skewed_pool_to_a_sloped_ledge() {
    use crate::visuals::surfaces::GridFace;
    let face = |y: f32| GridFace {
        positions: [
            Vec3::new(-500., y + 50., -500.),
            Vec3::new(0., y, 0.),
            Vec3::new(-500., y + 50., 500.),
        ],
        flags: 0,
    };
    let stage = Surfaces::with_grid(&[], vec![face(0.), face(140.)]);
    let a = Vec3::new(-20., -1.5, -10.);
    let b = Vec3::new(10., -1.5, -10.);
    let c = Vec3::new(-10., -1.5, 10.);
    let triangles = clip(&stage, [a, b, c]);
    let mut corners = 0;
    for p in triangles.into_iter().flatten() {
        assert!(p.position.x <= 0.001);
        assert!((p.position.y + 0.1 * p.position.x + 0.05).abs() < 0.001);
        let expected = a + (b - a) * p.uv.x + (c - a) * p.uv.y;
        let delta = p.position - expected;
        assert!(delta.x.abs() < 0.001 && delta.z.abs() < 0.001);
        if p.uv.x < 0.001 && p.uv.y < 0.001 {
            corners |= 1;
        }
        if p.position.x.abs() < 0.001 {
            corners |= 2;
        }
    }
    assert_eq!(corners, 3);
}
