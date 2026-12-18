//! RFD's river is a pair of scrolling meshes. Each waterfall sheet instead
//! arrives as a series of independently sorted four-vertex strips.
use super::*;
use crate::renderer::darkness::UNITS;
use bytemuck::Zeroable;
use std::collections::HashMap;
use tenchu_rfd::{
    Command, Draw, Game,
    gpu::water::{Surface, Vertex as Point, Water},
};

const SCALE: Vec3 = Vec3::new(UNITS, -UNITS, UNITS);

fn face(draw: &Draw, name: &str) -> Option<Surface> {
    let device = &draw.device;
    if device.target != 0
        || device.shader != 0x142
        || device.transforms[1][2][3] != 1.
        || device.transforms[6] != Mat4::IDENTITY.to_cols_array_2d()
        || draw.strides[0] != 24
    {
        return None;
    }
    match name {
        "st00suimen.dds" | "st01sea.dds" | "st02sea.dds" | "st03suimen.dds" | "st04sea.dds"
        | "suimen.dds" | "z_suimen.dds" | "z_mizu.dds" | "z_1mizu.dds" | "mizutamari.dds"
        | "0water.dds" | "1water.dds"
            if draw.primitive == 6 =>
        {
            Some(Surface::Flat)
        }
        "st26sea.dds" if draw.primitive == 8 && device.stage[0][21] == 2 => Some(Surface::Flat),
        // The shared atlases also contain splashes, mist and sparks. The
        // sheets use the identity world transform and the same blue tint.
        "stage_effect.dds" | "taki.dds"
            if draw.primitive == 6
                && draw.indices == [0, 1, 2, 3]
                && device.render[63] == 1
                && draw.streams[0].len() == 96
                && (name != "stage_effect.dds"
                    || draw.streams[0][16..20] == 0f32.to_le_bytes())
                && draw.streams[0]
                    .chunks_exact(24)
                    .all(|v| v[12..15] == [0x78, 0x66, 0x66]) =>
        {
            Some(Surface::Fall {
                triangles: Vec::new(),
                spray: Vec::new(),
            })
        }
        _ => None,
    }
}

fn strip(draw: &Draw) -> [Vertex; 6] {
    let points: [Point; 4] = bytemuck::pod_read_unaligned(&draw.streams[0]);
    // The two layers in fall_stream_draw alternate winding across rows
    // and columns. Keep the tangent planes consistent across shared edges.
    let indices = if points[0].uv[0] > points[1].uv[0] {
        [1, 0, 2, 1, 2, 3]
    } else {
        [0, 1, 2, 2, 1, 3]
    };
    indices.map(|i| {
        let p = points[i];
        let [b, g, r, a] = p.bgra.map(|value| f32::from(value) / 255.);
        Vertex {
            position: (Vec3::from(p.position) * SCALE).to_array(),
            color: [r, g, b],
            opacity: a,
            uv: p.uv,
            flags: render_mesh::WATER | render_mesh::WATERFALL,
            ..Vertex::zeroed()
        }
    })
}

fn point(vertex: &Vertex) -> Point {
    let [r, g, b] = vertex.color;
    Point {
        position: (Vec3::from(vertex.position) / SCALE).to_array(),
        bgra: [b, g, r, vertex.opacity].map(|v| (v * 255.).round() as u8),
        uv: vertex.uv,
    }
}

#[derive(Default)]
struct Sheet<'a> {
    pools: Vec<&'a Draw>,
    draws: Vec<usize>,
    vertices: Vec<Vertex>,
}

impl Sheet<'_> {
    // The last sample of a cascade can be well below the pool. Find the
    // nearest horizontal water triangle above each impact, in stage units.
    fn spray(&self) -> Spray {
        use glam::Vec3Swizzles;
        let mut spray = Spray::new(&self.vertices);
        let mut levels = vec![f32::NEG_INFINITY; spray.edges.len()];
        for pool in &self.pools {
            for tri in pool.indices.windows(3) {
                let [a, b, c] = std::array::from_fn(|i| {
                    let start = 24 * usize::from(tri[i]);
                    let v: Point =
                        bytemuck::pod_read_unaligned(&pool.streams[0][start..start + 24]);
                    Vec3::from(v.position) * SCALE
                });
                if a.y != b.y || a.y != c.y {
                    continue;
                }
                let ab = (b - a).xz();
                let ac = (c - a).xz();
                let det = ab.perp_dot(ac);
                if det == 0. {
                    continue;
                }
                for (edge, height) in spray.edges.iter().zip(&mut levels) {
                    if !edge.impact || a.y >= edge.a.y || a.y <= *height {
                        continue;
                    }
                    let delta = ((edge.a + edge.b) * 0.5 - a).xz();
                    let u = delta.perp_dot(ac) / det;
                    let v = ab.perp_dot(delta) / det;
                    if u >= 0. && v >= 0. && u + v <= 1. {
                        *height = a.y;
                    }
                }
            }
        }
        for (edge, height) in spray.edges.iter_mut().zip(levels) {
            if height.is_finite() {
                edge.a.y = height;
                edge.b.y = height;
            }
        }
        spray
    }

    fn prepare(mut self, water: &mut Water, settings: &settings::Water, camera: Mat4) {
        let Some(&last) = self.draws.last() else {
            return;
        };
        if settings.spray > 0 {
            let mist = self.spray().geometry(water.time, camera, settings);
            let Some(Surface::Fall { spray, .. }) = water.surfaces.get_mut(&last) else {
                unreachable!()
            };
            spray.extend(mist.vertices.iter().map(point));
        }
        let divisions = match settings.detail {
            1 => 4,
            2 => 8,
            _ => return,
        };
        smooth::curve(&mut self.vertices, true, divisions, 1., 250.);
        for (index, vertices) in self
            .draws
            .into_iter()
            .zip(self.vertices.chunks_exact(6 * divisions * divisions))
        {
            let Some(Surface::Fall { triangles, .. }) = water.surfaces.get_mut(&index) else {
                unreachable!()
            };
            triangles.extend(vertices.iter().map(point));
        }
    }
}

pub(crate) fn prepare(
    game: &Game<impl tenchu_assets::ReadAt>,
    settings: &settings::Water,
    cameras: [Option<Mat4>; 2],
) -> Water {
    if !settings.enabled {
        return Water::default();
    }
    let mut water = Water {
        time: game.state().unpaused as f32 / tenchu_rfd::TICKS_PER_SECOND as f32,
        parameters: settings.parameters(),
        reflective: settings.reflective,
        ..Water::default()
    };
    let images: HashMap<_, _> = game
        .textures()
        .filter_map(|(id, t)| t.name.as_deref().map(|name| (id, name)))
        .collect();
    let mut sheets = [Sheet::default(), Sheet::default()];
    for (index, command) in game.frame().commands.iter().enumerate() {
        if let Command::Draw(draw) = command
            && let Some(name) = images.get(&draw.device.textures[0])
            && let Some(surface) = face(draw, name)
        {
            let sheet = &mut sheets[usize::from(draw.device.viewport[0] != 0)];
            if matches!(surface, Surface::Fall { .. }) {
                sheet.draws.push(index);
                sheet.vertices.extend(strip(draw));
            } else if draw.primitive == 6 {
                sheet.pools.push(draw);
            }
            water.surfaces.insert(index, surface);
        }
    }
    for (sheet, camera) in sheets.into_iter().zip(cameras) {
        if let Some(camera) = camera {
            sheet.prepare(&mut water, settings, camera);
        }
    }
    water
}
