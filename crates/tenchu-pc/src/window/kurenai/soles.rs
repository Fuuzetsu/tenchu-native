use super::{Mesh, Projection, Settings, Tracks, UNITS, exposed};
use crate::{
    render_mesh::Vertex,
    renderer::Frustum,
    settings::Effects,
    visuals::{
        contact::Contact,
        surfaces::{Hit, Stamp, Surfaces},
    },
    window::kurenai::tracks::Print,
};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use tenchu_kurenai::ground::Ground;

#[derive(Default)]
pub(super) struct Soles {
    shapes: HashMap<[u32; 4], Vec<Vertex>>,
    prints: HashMap<[u32; 5], Vec<Vertex>>,
}

fn contact(floor: &Surfaces, point: Vec3) -> Option<Hit> {
    // Motion 12 refers to the ankle. Rin's running contact can still be
    // 18 cm above the supporting triangle on this field.
    floor
        .cast(point - Vec3::Y * 80., point + Vec3::Y * 240.)
        .filter(|hit| hit.normal.y <= -0.55)
}

fn clip(floor: &Surfaces, print: Print) -> Vec<Vertex> {
    let Some(hit) = contact(floor, print.position * UNITS) else {
        return Vec::new();
    };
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

fn blood_shape(floor: &Surfaces, position: Vec3, heading: f32, smear: Option<f32>) -> Vec<Vertex> {
    let Some(hit) = contact(floor, position * UNITS) else {
        return Vec::new();
    };
    let (sin, cos) = heading.sin_cos();
    let forward = Vec3::new(-sin, 0., -cos);
    let axis = (forward - hit.normal * forward.dot(hit.normal)).normalize_or_zero();
    let side = hit.normal.cross(axis);
    let mut shape = Vec::new();
    // Match the dimensions in visuals::blood::trails, in millimetres.
    let stamps: &[(f32, f32, f32)] = match smear {
        Some(half) => &[(0., half * UNITS, 160.)],
        None => &[(-85., 65., 50.), (55., 105., 60.)],
    };
    for &(offset, length, width) in stamps {
        let center = hit.position + axis * offset;
        let stamp = Stamp {
            center,
            normal: hit.normal,
            radius: length,
            depth: 25.,
            seed: 0,
            shape: Some((axis, width / length)),
        };
        let mut patch = floor.project(&stamp);
        for v in &mut patch {
            let delta = Vec3::from(v.position) - center;
            v.uv = [axis.dot(delta) / length, side.dot(delta) / width];
        }
        shape.extend(patch);
    }
    shape
}

impl Soles {
    pub(super) fn blood(
        &mut self,
        mesh: &mut Mesh,
        prints: impl Iterator<Item = (crate::window::kurenai::stains::Print, Option<f32>, f32)>,
        floor: &Surfaces,
        blood: &crate::settings::Blood,
    ) {
        use crate::settings::blood_palette;
        let [r, g, b, mode] = blood_palette::uniform(blood, [64. / 255., 0., 0.]);
        let tint = if mode == 0. {
            [0.32, 0.012, 0.018]
        } else {
            [r, g, b]
        };
        let mut vertices = Vec::new();
        for (mark, smear, alpha) in prints {
            if self.prints.len() >= 256 {
                self.prints.clear();
            }
            let [x, y, z] = mark.position.to_array().map(f32::to_bits);
            let shape = self
                .prints
                .entry([
                    x,
                    y,
                    z,
                    mark.heading.to_bits(),
                    smear.unwrap_or_default().to_bits(),
                ])
                .or_insert_with(|| blood_shape(floor, mark.position, mark.heading, smear));
            if vertices.len() + shape.len() > 65_536 {
                break;
            }
            let amount = alpha * f32::from(mark.strength) / 8. * f32::from(blood.amount) / 100.;
            vertices.extend(shape.iter().map(|v| {
                let mut v = *v;
                v.color = tint;
                v.opacity *= amount;
                v
            }));
        }
        if !vertices.is_empty() {
            mesh.weather(&vertices);
        }
    }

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
            if !exposed(probe, direction, shelter, ground) {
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

pub(super) fn scatter(
    mesh: &mut Mesh,
    tracks: &Tracks,
    settings: &Settings,
    effects: &Effects,
    (camera, view): (Mat4, Projection),
    (floor, shelter, ground): (&Surfaces, &Surfaces, &Ground<'_>),
) {
    let frustum = Frustum::new(camera);
    let direction = settings.direction();
    let heading = f32::from(settings.heading).to_radians();
    let wind = Vec3::new(heading.sin(), 0., heading.cos()) * f32::from(settings.wind) * 0.5;
    let mut particles = Contact::default();
    for (step, age) in tracks.steps() {
        let point = step.position * UNITS;
        if age >= 78 || !frustum.contains([point; 2], 2400.) {
            continue;
        }
        let Some(hit) = contact(floor, point) else {
            continue;
        };
        if !exposed(hit.position - Vec3::Y * 50., direction, shelter, ground) {
            continue;
        }
        particles.sample_scatter(floor, hit.position, age, step.strength, step.snow, wind);
    }
    let axes = (
        view.eye * UNITS,
        glam::Mat3::from_mat4(view.view.transpose()),
    );
    mesh.weather(
        &particles
            .geometry_in_view(camera, axes, 1., effects)
            .vertices,
    );
}
