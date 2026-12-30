use super::{Mesh, Settings, Tracks, UNITS};
use crate::{
    render_mesh::Vertex,
    renderer::Frustum,
    visuals::surfaces::{Stamp, Surfaces},
    window::kurenai::tracks::Print,
};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use tenchu_kurenai::ground::Ground;

#[derive(Default)]
pub(super) struct Soles {
    shapes: HashMap<[u32; 4], Vec<Vertex>>,
}

fn clip(floor: &Surfaces, print: Print) -> Vec<Vertex> {
    let point = print.position * UNITS;
    // Motion 12 refers to the ankle. Rin's running contact can still be
    // 18 cm above the supporting triangle on this field.
    let Some(hit) = floor.cast(point - Vec3::Y * 80., point + Vec3::Y * 240.) else {
        return Vec::new();
    };
    if hit.normal.y > -0.55 {
        return Vec::new();
    }
    let (sin, cos) = print.heading.sin_cos();
    let mut vertices = floor.project(&Stamp {
        center: hit.position,
        normal: hit.normal,
        radius: 155.,
        depth: 30.,
        seed: 0,
        shape: Some((Vec3::new(-sin, 0., -cos), 0.44)),
    });
    if vertices.len() > 3072 {
        return Vec::new();
    }
    for v in &mut vertices {
        v.uv = [0.; 2];
        v.color = [0.07, 0.1, 0.16];
    }
    vertices
}

impl Soles {
    pub(super) fn draw(
        &mut self,
        mesh: &mut Mesh,
        tracks: &Tracks,
        settings: &Settings,
        snow: f32,
        camera: Mat4,
        (floor, shelter, ground): (&Surfaces, &Surfaces, &Ground<'_>),
    ) {
        let frustum = Frustum::new(camera);
        let mut vertices = Vec::new();
        let direction = settings.direction();
        if self.shapes.len() > 512 {
            self.shapes.clear();
        }
        for (mark, alpha) in tracks.marks(settings) {
            let point = mark.position * UNITS;
            if alpha < 0.005 || !frustum.contains([point; 2], 400.) {
                continue;
            }
            let [x, y, z] = mark.position.to_array().map(f32::to_bits);
            let shape = self
                .shapes
                .entry([x, y, z, mark.heading.to_bits()])
                .or_insert_with(|| clip(floor, mark));
            let Some(v) = shape.first() else { continue };
            let probe = Vec3::from_array(v.position) - Vec3::Y * 50.;
            if !shelter.exposed(probe, direction)
                || super::rain_height(ground, probe).is_some_and(|y| y < probe.y - 100.)
            {
                continue;
            }
            if vertices.len() + shape.len() > 65_536 {
                break;
            }
            vertices.extend(shape.iter().map(|v| {
                let mut v = *v;
                v.opacity *= alpha * snow.min(1.) * 0.68;
                v
            }));
        }
        if !vertices.is_empty() {
            mesh.weather(&vertices);
        }
    }
}
