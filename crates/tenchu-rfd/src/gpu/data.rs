use super::*;
use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use std::ops::Range;

pub(super) fn color(value: u32) -> [f32; 4] {
    let [b, g, r, a] = value.to_le_bytes();
    [r, g, b, a].map(|v| v as f32 / 255.)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Uniforms {
    constants: [[f32; 4]; 256],
    projection: [[f32; 4]; 4],
    world_from_clip: [[f32; 4]; 4],
    transform: [[f32; 4]; 4],
    viewport: [f32; 4],
    texel: [f32; 4],
    fog: [f32; 4],
    fog_color: [f32; 4],
    stage: [u32; 4],
    options: [u32; 4],
}

impl Uniforms {
    pub fn new(
        state: &crate::Device,
        texel: [f32; 4],
        options: Options,
        units: Option<f32>,
    ) -> Self {
        let r = &state.render;
        let [s, t, _, _] = &state.stage;
        let matrix = |i: usize| Mat4::from_cols_array_2d(&state.transforms[i]);
        let start = f32::from_bits(r[94]) * options.fog_distance;
        let end = f32::from_bits(r[95]) * options.fog_distance;
        let slope = if options.fog && r[92] != 0 && end > start {
            1. / (end - start)
        } else {
            0.
        };
        let mut fog_color = color(r[138]);
        for (dst, tint) in fog_color.iter_mut().zip(options.fog_tint) {
            if tint > 0. {
                *dst = tint.powf(1. / 2.2);
            }
        }
        let overrides = u32::from(!options.textures) | (u32::from(!options.shading) << 1);
        let closeup = if options.filtering > 0 && texel[..2] == [1.; 2] {
            u32::from(options.magnification)
        } else {
            0
        };
        let test = if r[60] != 0 && state.shader != 0x1002 {
            r[61] & 255
        } else {
            0
        };
        let mut constants = state.constants;
        let mut projection = matrix(1) * matrix(0) * matrix(6);
        if let Some(camera) = options.camera
            && state.target == 0
            && state.viewport[0] == 0
            && matrix(1).z_axis.w == 1.
        {
            projection = camera * matrix(6);
            if state.shader >= 0x1000 {
                // model/passes.cpp and legacy_draw.cpp upload transposed WVP
                // rows at c0..3. For the centered Xbox perspective, clip W
                // is view Z. Reconstruct the affine view-space rows directly
                // to avoid losing depth when inverting its long frustum.
                let old = matrix(1);
                let local = Mat4::from_cols(
                    glam::Vec4::from_array(constants[0]) / old.x_axis.x,
                    glam::Vec4::from_array(constants[1]) / old.y_axis.y,
                    glam::Vec4::from_array(constants[3]),
                    glam::Vec4::W,
                )
                .transpose();
                let moved = camera * matrix(0).inverse() * local;
                constants[..4].copy_from_slice(&moved.transpose().to_cols_array_2d());
            }
        }
        // In a centered perspective W is view Z. Reconstruct positions from
        // XYW before perspective division so the depth range loses no precision.
        let world_from_clip = units.map_or(Mat4::ZERO, |units| {
            let view = if state.viewport[0] == 0 {
                options.camera
            } else {
                None
            }
            .unwrap_or_else(|| matrix(1) * matrix(0));
            let rows = view.transpose();
            let clip =
                Mat4::from_cols(rows.x_axis, rows.y_axis, rows.w_axis, glam::Vec4::W).transpose();
            Mat4::from_scale(glam::Vec3::new(units, -units, units)) * clip.inverse()
        });
        Self {
            constants,
            world_from_clip: world_from_clip.to_cols_array_2d(),
            projection: projection.to_cols_array_2d(),
            transform: if s[21] != 0 {
                state.transforms[2]
            } else {
                Mat4::IDENTITY.to_cols_array_2d()
            },
            viewport: state.viewport.map(|v| v as f32),
            texel,
            fog: [start, slope, options.haze, options.exposure],
            fog_color,
            stage: [s[12], s[16], t[12], t[16]],
            options: [test, r[103], overrides, closeup],
        }
    }
}

pub(super) struct Record {
    pub pipeline: Key,
    pub bindings: [(u32, u8); 2],
    pub streams: [Range<u64>; 3],
    pub indices: Range<u32>,
    pub uniform: u32,
    pub viewport: [u32; 4],
    pub depth: [f32; 2],
}

impl Record {
    pub(super) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        buffers: &Buffers,
        images: &HashMap<u32, Image>,
    ) {
        pass.set_bind_group(0, &buffers.bindings, &[self.uniform]);
        for (i, (id, sampler)) in self.bindings.iter().enumerate() {
            pass.set_bind_group(1 + i as u32, &images[id].bindings[sampler], &[]);
        }
        for (i, range) in self.streams.iter().enumerate() {
            if !range.is_empty() {
                pass.set_vertex_buffer(i as u32, buffers.vertices.slice(range.clone()));
            }
        }
        pass.set_index_buffer(buffers.indices.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(self.indices.clone(), 0, 0..1);
    }
}

#[derive(Default)]
pub(super) struct Batch {
    pub vertices: Vec<u8>,
    pub indices: Vec<u16>,
    pub uniforms: Vec<u8>,
    pub records: Vec<Record>,
}

impl Batch {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
        self.uniforms.clear();
        self.records.clear();
    }

    pub fn add(
        &mut self,
        draw: &Draw,
        pipeline: Key,
        bindings: [(u32, u8); 2],
        uniforms: &Uniforms,
        alignment: usize,
    ) {
        let start = self.indices.len() as u32;
        let indices = &mut self.indices;
        let src = &draw.indices;
        match draw.primitive {
            4 => {
                for edge in src.windows(2) {
                    indices.extend_from_slice(edge);
                }
            }
            6 => {
                for (i, tri) in src.windows(3).enumerate() {
                    if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
                        continue;
                    }
                    indices.extend([tri[i & 1], tri[(i + 1) & 1], tri[2]]);
                }
            }
            7 => {
                for edge in src[1..].windows(2) {
                    indices.extend([src[0], edge[0], edge[1]]);
                }
            }
            8 => {
                for q in src.chunks_exact(4) {
                    indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                }
            }
            _ => indices.extend_from_slice(src),
        }
        let streams = std::array::from_fn(|i| {
            let start = self.vertices.len() as u64;
            self.vertices.extend_from_slice(&draw.streams[i]);
            start..self.vertices.len() as u64
        });
        let next = self.uniforms.len().next_multiple_of(alignment);
        self.uniforms.resize(next, 0);
        self.uniforms
            .extend_from_slice(bytemuck::bytes_of(uniforms));
        self.records.push(Record {
            pipeline,
            bindings,
            streams,
            indices: start..indices.len() as u32,
            uniform: next as u32,
            viewport: draw.device.viewport,
            depth: draw.device.depth,
        });
    }
}
