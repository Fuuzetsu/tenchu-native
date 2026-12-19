use crate::{render_mesh::Vertex, renderer::darkness::UNITS};
use bytemuck::Zeroable;
use glam::Vec3;
use tenchu_rfd::gpu::StageVertex as Point;

pub(crate) const SCALE: Vec3 = Vec3::new(UNITS, -UNITS, UNITS);

pub(crate) fn vertex(p: Point) -> Vertex {
    let [b, g, r, a] = p.bgra.map(|value| f32::from(value) / 255.);
    Vertex {
        position: (Vec3::from(p.position) * SCALE).to_array(),
        color: [r, g, b],
        opacity: a,
        uv: p.uv,
        ..Vertex::zeroed()
    }
}

pub(crate) fn point(vertex: &Vertex) -> Point {
    let [r, g, b] = vertex.color;
    Point {
        position: (Vec3::from(vertex.position) / SCALE).to_array(),
        bgra: [b, g, r, vertex.opacity].map(|v| (v * 255.).round() as u8),
        uv: vertex.uv,
    }
}
