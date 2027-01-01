#[path = "stage_view.rs"]
mod stage_view;
use super::gpu::{Gpu, Mode};
use crate::visuals::water::Kind;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
pub(super) use stage_view::{Backdrop, StageDraw, StageView};
use std::ops::Range;
use tenchu_assets::kurenai::{
    scenery::{self, ModelLighting, Scenery},
    ui::Quad,
};
use tenchu_kurenai::particles::render::{Blend, Primitive};
use tenchu_kurenai::skin;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Vertex {
    position: [f32; 4],
    uv: [f32; 2],
    color: [f32; 4],
    cutoff: f32,
}

impl Vertex {
    pub(super) fn wound(position: [f32; 4], delta: Vec3, tint: Vec3) -> Self {
        Self {
            position,
            uv: [delta.x, delta.y],
            color: tint.extend(0.92).to_array(),
            cutoff: delta.z,
        }
    }
}

#[derive(Clone)]
pub(super) struct Batch {
    pub image: usize,
    pub mode: Mode,
    pub fringe: bool,
    pub full_alpha: bool,
    pub water: Kind,
    pub finish: Finish,
    pub clamp: bool,
    pub indices: Range<u32>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Finish {
    #[default]
    Plain,
    Blade,
    Coated(u32),
}

#[derive(Default)]
pub(super) struct Mesh {
    pub coatings: Vec<super::gpu::Coating>,
    pub batches: Vec<Batch>,
    vertices: Vec<Vertex>,
    merge_from: usize,
    indices: Vec<u32>,
    buffers: Option<(wgpu::Buffer, wgpu::Buffer)>,
}

impl Mesh {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.coatings.clear();
        self.indices.clear();
        self.batches.clear();
        self.merge_from = 0;
    }

    pub fn screen_boundary(&mut self) -> usize {
        self.merge_from = self.batches.len();
        self.merge_from
    }

    pub fn upload(&mut self, gpu: &Gpu) {
        self.upload_with_prefix(gpu, &[]);
    }

    /// A stage retains the same prefix until its GPU resources are released.
    /// Each camera only rewrites the clipped fans and the current index list.
    fn upload_with_prefix(&mut self, gpu: &Gpu, prefix: &[Vertex]) {
        if self.indices.is_empty() && prefix.is_empty() {
            return;
        }
        let prefix = bytemuck::cast_slice(prefix);
        let vertices = bytemuck::cast_slice(&self.vertices);
        let indices = bytemuck::cast_slice(&self.indices);
        let capacity = |old: Option<wgpu::Buffer>, bytes: usize, usage| {
            if let Some(old) = old.filter(|b| b.size() >= bytes as u64) {
                return old;
            }
            let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Kurenai mesh"),
                size: bytes.max(4).next_power_of_two() as u64,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            if usage == wgpu::BufferUsages::VERTEX && !prefix.is_empty() {
                gpu.queue.write_buffer(&buffer, 0, prefix);
            }
            buffer
        };
        let (old_vertices, old_indices) = self.buffers.take().unzip();
        let v = capacity(
            old_vertices,
            prefix.len() + vertices.len(),
            wgpu::BufferUsages::VERTEX,
        );
        let i = capacity(old_indices, indices.len(), wgpu::BufferUsages::INDEX);
        gpu.queue.write_buffer(&v, prefix.len() as u64, vertices);
        gpu.queue.write_buffer(&i, 0, indices);
        self.buffers = Some((v, i));
    }

    pub(super) fn batch_bounds(&self, range: Range<u32>) -> [Vec3; 2] {
        self.indices[range.start as usize..range.end as usize]
            .iter()
            .fold(
                [Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)],
                |[low, high], &i| {
                    let [x, y, z, _] = self.vertices[i as usize].position;
                    let point = Vec3::new(x, y, z);
                    [low.min(point), high.max(point)]
                },
            )
    }

    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some((v, i)) = &self.buffers {
            pass.set_vertex_buffer(0, v.slice(..));
            pass.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
        }
    }

    pub fn scenery(
        gpu: &mut Gpu,
        scene: &mut Scenery,
        episode: u8,
    ) -> (
        Self,
        Vec<Range<usize>>,
        super::materials::Materials,
        StageView,
    ) {
        // PRIM.ABE=0 and AFAIL=RGB_ONLY preserve even the RGB underneath
        // fully transparent texels. Other cutouts need alpha-aware mips.
        let mut rgb_only = Vec::new();
        if gpu.mipmaps {
            rgb_only.resize(scene.textures.len(), false);
            for batch in scene.chunks.iter().flat_map(|chunk| &chunk.batches) {
                if !batch.translucent
                    && matches!(batch.test, scenery::AlphaTest::RgbOnly(_))
                    && let Some(i) = batch.texture
                {
                    rgb_only[i] = true;
                }
            }
        }
        let mut relief = Vec::new();
        if gpu.relief_maps {
            relief.resize(scene.textures.len(), false);
            for chunk in scene.chunks.iter().filter(|c| c.flags & 0x8000_0000 == 0) {
                for batch in &chunk.batches {
                    if !batch.translucent
                        && !matches!(batch.test, scenery::AlphaTest::FramebufferOnly)
                        && let Some(i) = batch.texture
                    {
                        relief[i] = true;
                    }
                }
            }
        }
        let base = gpu.upload_stage(&scene.textures, &rgb_only, &relief);
        let materials = super::materials::Materials::new(gpu, scene, base);
        let mut mesh = Self::default();
        let mut ranges = Vec::new();
        for (index, chunk) in scene.chunks.iter_mut().enumerate() {
            let start = mesh.batches.len();
            for batch in std::mem::take(&mut chunk.batches) {
                let first = mesh.batches.len();
                mesh.scenery_batch(
                    base,
                    &batch,
                    chunk.alpha,
                    Vec3::ZERO,
                    !(8..=11).contains(&chunk.material),
                );
                if let Some(id) = batch.texture {
                    let water = super::gpu::water_material(chunk, &batch, &scene.texture_names[id]);
                    for draw in &mut mesh.batches[first..] {
                        draw.water = water;
                    }
                }
            }
            if let Some(target) = materials.texture(index) {
                for batch in &mut mesh.batches[start..] {
                    batch.image = target;
                }
            }
            ranges.push(start..mesh.batches.len());
        }
        mesh.use_gs_projection();
        let projected = StageView::new(episode, base, scene, mesh.vertices.len());
        (mesh, ranges, materials, projected)
    }

    // Ordinary SMP strips use the GS projection. Model packets carry
    // their own positive homogeneous factor in this lane.
    fn use_gs_projection(&mut self) {
        for v in &mut self.vertices {
            v.position[3] = 0.;
        }
    }

    /// Share the source mesh and remove whole triangles from the preview
    /// draw ranges. RGB-only fringe passes reuse the same index spans.
    pub fn without_faces(
        &self,
        chunks: &[Range<usize>],
        omit: &[u32],
    ) -> (Self, Vec<Range<usize>>) {
        let mut preview = Self::default();
        let mut ranges = Vec::with_capacity(chunks.len());
        for chunk in chunks {
            let first = preview.batches.len();
            for batch in &self.batches[chunk.clone()] {
                let mut cursor = batch.indices.start;
                let end = batch.indices.end;
                let start = omit.partition_point(|&at| at < cursor);
                for at in omit[start..]
                    .iter()
                    .copied()
                    .take_while(|&at| at < end)
                    .chain([end])
                {
                    if cursor < at {
                        preview.batches.push(Batch {
                            indices: cursor..at,
                            ..batch.clone()
                        });
                    }
                    cursor = at + 3;
                }
            }
            ranges.push(first..preview.batches.len());
        }
        (preview, ranges)
    }

    /// One horizontal textured line per accumulation-buffer scanline.
    /// Submit as single-pixel strips to avoid line rasterization differences.
    pub fn water_rows(
        &mut self,
        rows: &[tenchu_kurenai::scenery::WaterRow],
        size: [u32; 2],
    ) -> Range<u32> {
        debug_assert_eq!(rows.len(), size[1] as usize);
        let [w, h] = size.map(|n| n as f32);
        let start = self.indices.len() as u32;
        for (row, line) in rows.iter().enumerate() {
            let first = self.vertices.len() as u32;
            for i in 0..4 {
                // GS line samples start at X=0, GPU strips at X=0.5.
                let [u, v] = std::array::from_fn(|j| {
                    line.uv[i & 1][j] - (line.uv[1][j] - line.uv[0][j]) * (0.5 / w)
                });
                let y = 1. - 2. * (row + (i >> 1)) as f32 / rows.len() as f32;
                self.vertices.push(Vertex {
                    position: [[-1., 1.][i & 1], y, 0., 1.],
                    uv: [u / 512., v / 224.],
                    color: [w, h, 0., 0.],
                    cutoff: 0.,
                });
            }
            self.indices.extend([0, 1, 2, 2, 1, 3].map(|i| first + i));
        }
        self.screen_boundary();
        start..self.indices.len() as u32
    }

    pub fn scenery_batch(
        &mut self,
        base: usize,
        batch: &scenery::Batch,
        alpha: u8,
        offset: Vec3,
        clamp: bool,
    ) {
        if batch.indices.is_empty() {
            return;
        }
        use scenery::AlphaTest;
        let (mode, fringe, cutoff) = match batch.test {
            // AREF=255 always fails, leaving all colors but no Z writes.
            AlphaTest::FramebufferOnly => {
                let mode = match alpha {
                    0x48 => Mode::FrameAdd,
                    0x49 => Mode::FrameBrighten,
                    0x42 => Mode::FrameSubtract,
                    _ => Mode::FrameAlpha,
                };
                (mode, None, 0.)
            }
            AlphaTest::Greater(reference) | AlphaTest::RgbOnly(reference) => {
                let mode = match (batch.translucent, alpha) {
                    (false, _) => Mode::Opaque,
                    (true, 0x48) => Mode::Add,
                    (true, 0x49) => Mode::Brighten,
                    (true, 0x42) => Mode::Subtract,
                    _ => Mode::Alpha,
                };
                let fringe = matches!(batch.test, AlphaTest::RgbOnly(_)).then_some(match mode {
                    Mode::Opaque => Mode::RgbOpaque,
                    Mode::Add => Mode::RgbAdd,
                    _ => Mode::RgbAlpha,
                });
                (
                    mode,
                    fringe,
                    tenchu_assets::kurenai::ui::Blend::AlphaTest(reference).cutoff(),
                )
            }
        };
        let indices = self.indices.len() as u32;
        let first = self.vertices.len() as u32;
        self.vertices.extend(batch.vertices.iter().map(|v| Vertex {
            position: (Vec3::from(v.position) + offset).extend(1.).into(),
            uv: v.uv,
            color: v.color,
            cutoff,
        }));
        self.indices.extend(batch.indices.iter().map(|i| first + i));
        for mode in std::iter::once(mode).chain(fringe) {
            self.batches.push(Batch {
                image: batch.texture.map_or(0, |page| base + page),
                mode,
                indices: indices..self.indices.len() as u32,
                clamp,
                fringe: false,
                full_alpha: false,
                water: Kind::Off,
                finish: Finish::Plain,
            });
        }
    }

    pub fn model_triangle(
        &mut self,
        view: &skin::ModelView,
        base: usize,
        lighting: &ModelLighting,
        mat: skin::Material,
        mut tri: [skin::Vertex; 3],
        finish: Finish,
    ) {
        let Some(packet) = view.packet(mat, &tri) else {
            return;
        };
        // Negative W denotes a GS packet with reciprocal W. The shader
        // maps both scenery fans and models to the host viewport this way.
        for (vertex, p) in tri.iter_mut().zip(packet) {
            vertex.position = glam::Vec3::new(p.x, p.y, p.z * view.depth_scale);
            vertex.w = -p.w;
        }
        if mat.cull {
            // VU legacy culling already accepted the unrounded cross. A
            // subpixel sliver can change winding during FTOI4 conversion.
            let [a, b, c] = packet.map(|p| glam::Vec2::new(p.x, p.y));
            if (b - a).perp_dot(c - b) < 0. {
                tri.swap(0, 1);
            }
        }
        self.triangle(base, lighting, mat, tri, finish);
    }

    pub fn triangle(
        &mut self,
        base: usize,
        lighting: &ModelLighting,
        mat: skin::Material,
        tri: [skin::Vertex; 3],
        finish: Finish,
    ) {
        let offset = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        let image = mat.texture.map_or(0, |i| base + i);
        let mode = match (mat.cull, mat.equal_depth, mat.blend) {
            (true, _, true) => Mode::Weapon,
            (true, _, false) => Mode::RigidOpaque,
            (_, true, true) => Mode::SkinAlpha,
            (_, true, false) => Mode::SkinOpaque,
            (_, _, true) => Mode::Alpha,
            (_, _, false) => Mode::Opaque,
        };
        // GREATER 0 only fails at zero alpha, which leaves RGB unchanged
        // when blending is enabled.
        let fringe = mat.rgb_only && (mat.alpha_test > 2 || !mat.blend);
        self.vertices.extend(tri.map(|v| Vertex {
            position: v.position.extend(v.w).into(),
            uv: v.uv,
            color: if mat.lit {
                v.lit_color(lighting)
            } else {
                v.color
            },
            cutoff: (f32::from(mat.alpha_test) - 0.5) / 255.,
        }));
        // GS to host projection flips Y. The GPU culls clockwise triangles.
        self.indices.extend(if mat.cull {
            [offset, offset + 2, offset + 1]
        } else {
            [offset, offset + 1, offset + 2]
        });
        if self.batches.len() > self.merge_from
            && let Some(last) = self.batches.last_mut()
            && (last.image, last.mode, last.fringe, last.finish) == (image, mode, fringe, finish)
        {
            last.indices.end += 3;
        } else {
            self.batches.push(Batch {
                image,
                mode,
                clamp: false,
                fringe,
                full_alpha: false,
                water: Kind::Off,
                finish,
                indices: start..start + 3,
            });
        }
    }

    pub fn rect(&mut self, edges: [f32; 4], color: [f32; 4]) {
        self.box_draw(edges, color, Mode::Overlay, 0.);
    }

    pub fn curtain(&mut self, edges: [f32; 4], max_depth: f32) {
        // _BlackBoardDisp and CrtCurtainDispTask enable GEQUAL and Z writes.
        let depth = (0xfffff0 as f32 / max_depth).min(1.);
        self.box_draw(edges, [0., 0., 0., 1.], Mode::DepthOverlay, depth);
    }

    fn box_draw(
        &mut self,
        [left, top, right, bottom]: [f32; 4],
        color: [f32; 4],
        mode: Mode,
        depth: f32,
    ) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        self.vertices.extend(
            [[left, top], [right, top], [left, bottom], [right, bottom]].map(|[x, y]| Vertex {
                position: [x, y, depth, f32::from(left != 0. || right != 512.)],
                uv: [0.; 2],
                color,
                cutoff: 0.,
            }),
        );
        self.indices.extend([0, 1, 2, 2, 1, 3].map(|i| first + i));
        self.batches.push(Batch {
            image: 0,
            mode,
            clamp: false,
            fringe: false,
            full_alpha: false,
            water: Kind::Off,
            finish: Finish::Plain,
            indices: start..start + 6,
        });
    }
}

impl Mode {
    fn screen(register: Option<u64>) -> Self {
        match register {
            None => Self::Flat,
            Some(0x48) => Self::Glow,
            Some(0x42) => Self::Darken,
            Some(0x4a) => Self::Mask,
            Some(0x54) => Self::Masked,
            _ => Self::Overlay,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Page {
    pub image: usize,
    pub size: [u32; 2],
    pub origin: [u16; 2],
}

impl Page {
    pub const SOLID: Self = Self {
        image: 0,
        size: [1; 2],
        origin: [0; 2],
    };

    fn color(self, [r, g, b, a]: [u8; 4]) -> [f32; 4] {
        // PRIM.TME=0 sends RGB bytes directly to the blender. Only
        // textured packets use 128 as the neutral color multiplier.
        // Framebuffer sprites borrow slot zero with their capture size.
        let scale = if self.image == 0 && self.size == Self::SOLID.size {
            255.
        } else {
            128.
        };
        [
            f32::from(r) / scale,
            f32::from(g) / scale,
            f32::from(b) / scale,
            f32::from(a) / 128.,
        ]
    }
}

impl Mesh {
    fn screen_batch(&mut self, image: usize, mode: Mode, start: u32, clamp: bool) {
        let end = self.indices.len() as u32;
        if start == end {
            return;
        }
        if self.batches.len() > self.merge_from
            && let Some(last) = self.batches.last_mut()
            && (last.image, last.mode, last.clamp) == (image, mode, clamp)
        {
            last.indices.end = end;
        } else {
            self.batches.push(Batch {
                image,
                mode,
                clamp,
                fringe: false,
                full_alpha: false,
                water: Kind::Off,
                finish: Finish::Plain,
                indices: start..end,
            });
        }
    }
    pub fn shadow(&mut self, op: skin::shadow::Operation, triangle: [Vec3; 3]) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        self.vertices.extend(triangle.map(|v| Vertex {
            position: v.extend(1.).to_array(),
            color: [8. / 255., 0., 0., 1.],
            uv: [0.; 2],
            cutoff: 0.,
        }));
        self.indices.extend(first..first + 3);
        let mode = match op {
            skin::shadow::Operation::Add => Mode::VolumeAdd,
            skin::shadow::Operation::Subtract => Mode::VolumeSubtract,
        };
        self.screen_batch(0, mode, start, false);
    }

    pub fn grapple(&mut self, mut points: Vec<Vec3>) -> bool {
        points.dedup();
        if points.len() < 2 || points.iter().any(|p| !p.is_finite()) {
            return false;
        }
        // The braid's lighting assumes Y up. Both paths use centimetres.
        for p in &mut points {
            p.y = -p.y;
        }
        let Some((vertices, indices)) = tenchu_rfd::gpu::braided_rope(&points, |p, color| {
            let [b, g, r, a] = color.to_le_bytes();
            Vertex {
                position: [p.x, -p.y, p.z, 1.],
                uv: [0.; 2],
                color: [r, g, b, a].map(|v| f32::from(v) / 255.),
                cutoff: 0.,
            }
        }) else {
            return false;
        };
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        self.vertices.extend(vertices);
        self.indices
            .extend(indices.into_iter().map(|i| first + u32::from(i)));
        self.screen_batch(0, Mode::Opaque, start, false);
        true
    }

    pub fn wounds(&mut self, vertices: &[Vertex]) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        self.vertices.extend_from_slice(vertices);
        self.indices.extend(first..self.vertices.len() as u32);
        self.screen_batch(0, Mode::Wound, start, false);
    }

    pub fn weather(&mut self, vertices: &[crate::render_mesh::Vertex]) {
        self.soft_particles(vertices, Mode::Weather);
    }

    pub fn sparks(&mut self, vertices: &[crate::render_mesh::Vertex]) {
        self.soft_particles(vertices, Mode::Sparks);
    }

    fn soft_particles(&mut self, vertices: &[crate::render_mesh::Vertex], mode: Mode) {
        let start = self.indices.len() as u32;
        let first = self.vertices.len() as u32;
        self.vertices.extend(vertices.iter().map(|v| {
            let p = Vec3::from(v.position) / super::weather::UNITS;
            let [r, g, b] = v.color;
            Vertex {
                position: p.extend(1.).to_array(),
                uv: v.uv,
                color: [r, g, b, v.opacity],
                cutoff: 0.,
            }
        }));
        self.indices.extend(first..self.vertices.len() as u32);
        self.screen_batch(0, mode, start, false);
    }

    pub fn wires(&mut self, vertices: &[super::WireVertex]) {
        if vertices.is_empty() {
            return;
        }
        let start = self.indices.len() as u32;
        let first = self.vertices.len() as u32;
        self.vertices.extend(vertices.iter().map(|v| {
            let [x, y, z] = v.screen;
            let [r, g, b] = v.color;
            Vertex {
                position: [
                    2048. + x * 256. / 160.,
                    2048. + y * 112. / 120.,
                    (1. - z) * 230000000.,
                    1.,
                ],
                uv: [0.; 2],
                color: [r, g, b, 1.],
                cutoff: 0.,
            }
        }));
        self.indices.extend(first..self.vertices.len() as u32);
        self.batches.push(Batch {
            image: 0,
            mode: Mode::Effect,
            clamp: false,
            fringe: false,
            full_alpha: false,
            water: Kind::Off,
            finish: Finish::Plain,
            indices: start..self.indices.len() as u32,
        });
    }

    pub fn layered_effect(
        &mut self,
        page: Page,
        blend: Blend,
        mut primitive: Primitive,
        layer: tenchu_kurenai::particles::render::Layer,
        blood: &crate::settings::Blood,
    ) {
        use crate::settings::{BloodStyle, blood_palette};
        use tenchu_kurenai::particles::render::Layer;

        let style = match layer {
            Layer::Other | Layer::Torch => return self.effect(page, blend, primitive),
            Layer::BloodSpray => blood.hit,
            Layer::BloodMark => blood.ground,
            Layer::BloodPool => blood.death,
        };
        if style == BloodStyle::Off || blood.amount == 0 {
            return;
        }
        if blood.amount != 100 {
            let vertices: &mut [_] = match &mut primitive {
                Primitive::Line(v) => v,
                Primitive::Triangle(v) => v,
                Primitive::Quad(v) => v,
            };
            // Apply before the GS blend path checks for alpha above unity.
            for v in vertices {
                v.color[3] = ((u16::from(v.color[3]) * blood.amount + 50) / 100).min(255) as u8;
            }
        }
        let start = self.vertices.len();
        self.effect(page, blend, primitive);
        let vertices = &mut self.vertices[start..];
        match style {
            BloodStyle::OriginalHd => {
                for v in vertices {
                    v.cutoff = -1.;
                }
            }
            BloodStyle::Modern => {
                // Effect 2 starts at RGB 64/0/0. Its paired subtractive pass
                // darkens the background by removing the complementary tint.
                let [r, g, b, mode] = blood_palette::uniform(blood, [64. / 255., 0., 0.]);
                let mut color = if mode != 0. {
                    [r, g, b]
                } else if layer == Layer::BloodSpray {
                    [0.40, 0.009, 0.018]
                } else {
                    [0.32, 0.012, 0.018]
                };
                if blend == Blend::Subtract {
                    color = color.map(|v| (1. - v) * 0.16);
                }
                for v in vertices {
                    v.cutoff = -2.;
                    v.color[..3].copy_from_slice(&color);
                }
            }
            _ => (),
        }
    }

    pub fn effect(&mut self, page: Page, blend: Blend, primitive: Primitive) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        let mode = match (matches!(primitive, Primitive::Line(_)), blend) {
            (true, Blend::Copy) => Mode::Line,
            (true, Blend::Alpha) => Mode::LineAlpha,
            (true, Blend::Add) => Mode::LineAdd,
            (true, Blend::Subtract) => Mode::LineSubtract,
            (false, Blend::Alpha | Blend::Copy) => Mode::Effect,
            (false, Blend::Add) => Mode::EffectAdd,
            (false, Blend::Subtract) => Mode::EffectSubtract,
        };
        let (vertices, indices): (&[_], &[u32]) = match &primitive {
            Primitive::Line(v) => (v, &[0, 1]),
            Primitive::Triangle(v) => (v, &[0, 1, 2]),
            Primitive::Quad(v) => (v, &[0, 1, 2, 2, 1, 3]),
        };
        self.vertices.extend(vertices.iter().map(|v| Vertex {
            position: v.position.into(),
            uv: std::array::from_fn(|j| {
                (v.uv[j] - f32::from(page.origin[j])) / page.size[j] as f32
            }),
            color: page.color(v.color),
            cutoff: 0.5 / 255.,
        }));
        self.indices.extend(indices.iter().map(|&i| first + i));
        self.screen_batch(page.image, mode, start, false);
        // Keep the whole distortion grid in its one captured batch,
        // including the first cell whose corner alpha may all be zero.
        if blend == Blend::Alpha && vertices.iter().any(|p| p.color[3] > 128) {
            self.batches.last_mut().unwrap().full_alpha = true;
        }
    }

    pub fn quad(&mut self, page: Page, q: &Quad) {
        use tenchu_assets::kurenai::ui::Blend;
        let mode = match q.blend {
            Blend::ResultMask => Mode::ResultMask,
            Blend::ResultText => Mode::ResultText,
            Blend::DepthAlpha(_) => Mode::DepthOverlay,
            blend => Mode::screen(blend.register()),
        };
        self.quad_mode(page, q, mode);
    }

    pub fn quad_mode(&mut self, page: Page, q: &Quad, mode: Mode) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        let fill =
            q.page == tenchu_assets::kurenai::ui::SOLID && q.xy[0][0] == 0. && q.xy[1][0] == 512.;
        let depth = match q.blend {
            tenchu_assets::kurenai::ui::Blend::DepthAlpha(z) => f32::from(z) / 65535.,
            _ => -f32::from(q.glyph),
        };
        for i in 0..4 {
            let [x, y] = q.xy[i];
            let uv = std::array::from_fn(|j| {
                (q.uv[i][j] - f32::from(page.origin[j])) / page.size[j] as f32
            });
            self.vertices.push(Vertex {
                position: [
                    x,
                    y,
                    depth,
                    q.reciprocal_w.map_or(f32::from(!fill), |p| p[i]),
                ],
                uv,
                color: page.color(q.color[i]),
                cutoff: q.blend.cutoff(),
            });
        }
        self.indices.extend([0, 1, 2, 2, 1, 3].map(|i| first + i));
        self.screen_batch(page.image, mode, start, q.clamp);
    }

    pub fn cloud_plane(&mut self, image: usize, layers: tenchu_kurenai::scenery::SkyLayers) {
        let [su, sv, u, v] = layers.base;
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        self.vertices
            .extend([[0., 0.], [2., 0.], [0., 2.]].map(|[x, y]| Vertex {
                position: [2. * x - 1., 1. - 2. * y, 1., 1.],
                uv: [x * su + u, y * sv + v],
                color: layers.overlay.unwrap_or_default(),
                cutoff: 0.,
            }));
        self.indices.extend(first..first + 3);
        self.screen_batch(image, Mode::Clouds, start, false);
    }

    pub fn sky(&mut self, image: usize, batch: &scenery::Batch, alpha: u8) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        self.vertices.extend(batch.vertices.iter().map(|p| Vertex {
            position: Vec3::from(p.position).extend(1.).into(),
            uv: p.uv,
            color: p.color,
            cutoff: 0.5 / 255.,
        }));
        self.indices.extend(batch.indices.iter().map(|i| i + first));
        self.screen_batch(image, Mode::screen(Some(u64::from(alpha))), start, false);
    }

    pub fn panorama(
        &mut self,
        page: Page,
        part: scenery::LandscapeQuad,
        landscape: &scenery::Landscape,
    ) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        let [l, t, r, b] = part.rect;
        let [u, v, s, w] = part.uv;
        for ([x, y], uv) in
            [[l, t], [r, t], [l, b], [r, b]]
                .into_iter()
                .zip([[u, v], [s, v], [u, w], [s, w]])
        {
            self.vertices.push(Vertex {
                position: [x, y, 0., 1.],
                uv,
                color: landscape.color,
                cutoff: 0.5 / 255.,
            });
        }
        self.indices.extend([0, 1, 2, 2, 1, 3].map(|i| first + i));
        self.screen_batch(
            page.image,
            Mode::screen(Some(u64::from(landscape.alpha))),
            start,
            false,
        );
    }
}
