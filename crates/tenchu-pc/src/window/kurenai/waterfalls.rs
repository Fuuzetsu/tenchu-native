//! Extra triangles and spray share the original wet batch's visibility.
//! The source strips keep their index ranges so bank and seam selection
//! can continue to operate on the loader's triangles.
use super::{Mesh, StageView, Strip, Vertex};
use crate::{
    render_mesh,
    settings::Water,
    visuals::water::{self, Kind, Spray},
    window::kurenai::graphics::weather::UNITS,
};
use bytemuck::Zeroable;
use glam::Vec3;
use std::ops::Range;
use tenchu_kurenai::projection::Projection;

pub(super) struct Falls {
    detail: u16,
    base: usize,
    curves: Vec<Curve>,
    sprays: Vec<(usize, Spray)>,
}

pub(super) struct Curve {
    pub at: u32,
    pub indices: Range<u32>,
    pub bounds: [[f32; 3]; 2],
}

fn vertex(v: Vertex) -> render_mesh::Vertex {
    let [x, y, z, _] = v.position;
    let [r, g, b, a] = v.color;
    render_mesh::Vertex {
        position: [x, y, z].map(|p| p * UNITS),
        color: [r, g, b],
        uv: v.uv,
        opacity: a,
        flags: render_mesh::WATER | render_mesh::WATERFALL,
        ..render_mesh::Vertex::zeroed()
    }
}

impl Falls {
    pub(super) fn curves(&self, indices: &Range<u32>) -> &[Curve] {
        let first = self.curves.partition_point(|c| c.at < indices.start);
        let suffix = &self.curves[first..];
        &suffix[..suffix.partition_point(|c| c.at < indices.end)]
    }

    fn new(source: &mut Mesh, chunks: &[Range<usize>], strips: &[Strip], detail: u16) -> Self {
        let mut data = Self {
            detail,
            base: source.vertices.len(),
            curves: Vec::new(),
            sprays: Vec::new(),
        };
        let mut budget = 262_144;
        for (chunk, range) in chunks.iter().enumerate() {
            for batch in source.batches[range.clone()]
                .iter()
                .filter(|b| b.water == Kind::Waterfall)
            {
                let mut source_indices = Vec::new();
                let mut falling = Vec::new();
                for at in batch.indices.clone().step_by(3) {
                    let mut tri = [0, 1, 2].map(|i| {
                        let j = source.indices[at as usize + i];
                        vertex(source.vertices[j as usize])
                    });
                    let [a, b, c] = tri.map(|v| Vec3::from(v.position));
                    let normal = (b - a).cross(c - a);
                    if normal.y.abs() >= 0.5 * normal.length() {
                        continue;
                    }
                    let strip = strips.partition_point(|s| s.indices.end <= at);
                    if strips[strip].reversed(at) {
                        tri.swap(0, 1);
                    }
                    source_indices.push(at);
                    falling.extend(tri);
                }
                if falling.is_empty() {
                    continue;
                }
                data.sprays.push((chunk, Spray::new(&falling)));
                let Some(size) = water::curve(&mut falling, detail, &mut budget) else {
                    continue;
                };
                let patches = falling.chunks_exact(size);
                for (at, patch) in source_indices.into_iter().zip(patches) {
                    let cutoff = source.vertices[source.indices[at as usize] as usize].cutoff;
                    let first = source.vertices.len() as u32;
                    let mut lo = Vec3::splat(f32::INFINITY);
                    let mut hi = -lo;
                    source.vertices.extend(patch.iter().map(|v| {
                        let p = Vec3::from(v.position) / UNITS;
                        lo = lo.min(p);
                        hi = hi.max(p);
                        let [r, g, b] = v.color;
                        Vertex {
                            position: p.extend(0.).into(),
                            uv: v.uv,
                            color: [r, g, b, v.opacity],
                            cutoff,
                        }
                    }));
                    data.curves.push(Curve {
                        at,
                        indices: first..source.vertices.len() as u32,
                        bounds: [lo.into(), hi.into()],
                    });
                }
            }
        }
        data
    }
}

impl StageView {
    pub(in crate::window::kurenai::graphics) fn configure_falls(
        &mut self,
        source: &mut Mesh,
        chunks: &[Range<usize>],
        strips: &[Strip],
        settings: &Water,
        enabled: bool,
    ) {
        let target = (settings.enabled && enabled).then_some(settings.detail);
        if self.falls.as_ref().map(|f| f.detail) == target {
            return;
        }
        let count = source.vertices.len();
        if let Some(previous) = self.falls.take() {
            source.vertices.truncate(previous.base);
        }
        let base = source.vertices.len();
        self.falls = target.map(|detail| Falls::new(source, chunks, strips, detail));
        if count != base || base != source.vertices.len() {
            // This also invalidates the static vertex prefix on the GPU.
            self.mesh = Mesh::default();
            self.visible.clear();
        }
    }

    pub(in crate::window::kurenai::graphics) fn falling(&self) -> bool {
        self.falls.as_ref().is_some_and(|f| !f.sprays.is_empty())
    }

    pub(in crate::window::kurenai::graphics) fn spray(
        &self,
        mesh: &mut Mesh,
        chunks: &[Range<usize>],
        visible: &[usize],
        settings: &Water,
        view: &Projection,
        time: f32,
    ) {
        let Some(falls) = &self.falls else {
            return;
        };
        if settings.spray == 0 {
            return;
        }
        for (chunk, spray) in &falls.sprays {
            if !visible.contains(chunk)
                || !self.mesh.batches[chunks[*chunk].clone()]
                    .iter()
                    .any(|b| b.water == Kind::Waterfall && !b.indices.is_empty())
            {
                continue;
            }
            let spray = spray.geometry_for_eye(
                time,
                view.eye * UNITS,
                view.view.row(0).truncate(),
                -view.view.row(1).truncate(),
                settings,
            );
            mesh.weather(&spray.vertices);
        }
    }
}
