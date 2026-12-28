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
    depth_projection: [f32; 4],
    capture_projection: [[f32; 4]; 4],
    world_from_clip: [[f32; 4]; 4],
    transform: [[f32; 4]; 4],
    viewport: [f32; 4],
    texel: [f32; 4],
    fog: [f32; 4],
    fog_color: [f32; 4],
    stage: [u32; 4],
    options: [u32; 4],
    water: [f32; 4],
    waves: [f32; 4],
    blood: [f32; 4],
    metal: [f32; 4],
    relief: [f32; 4],
    breeze: [f32; 4],
    coating: [f32; 4],
    coating_flow: [f32; 4],
    stain: [f32; 4],
}

pub(super) struct Sampling<'a> {
    pub texel: [f32; 4],
    pub detail: Option<&'a resources::Detail>,
}

pub(super) fn geometry(
    draw: &Draw,
    options: Options,
    pose: Option<&DisplayPose>,
) -> ([[f32; 4]; 256], Mat4, Option<Mat4>) {
    let state = &draw.device;
    let matrix = |i: usize| Mat4::from_cols_array_2d(&state.transforms[i]);
    let mut constants = state.constants;
    let mut projection = matrix(1) * matrix(0) * matrix(6);
    // Preserve the authored near-plane clipping of camera-relative batches.
    let camera = if draw.layer == crate::EffectLayer::CameraRelative {
        None
    } else if options.single_view.is_some() {
        options.camera
    } else {
        match state.viewport[0] {
            0 => options.camera,
            320 => options
                .second_camera
                .or_else(|| pose.and_then(|p| p.camera(1))),
            _ => None,
        }
    };
    let world = state.target == 0 && matrix(1).z_axis.w == 1.;
    if world && let Some(model) = pose.and_then(|p| p.apply(draw, &mut constants)) {
        let moved = camera.unwrap_or_else(|| matrix(1) * matrix(0)) * model;
        constants[..4].copy_from_slice(&moved.transpose().to_cols_array_2d());
    } else if world && let Some(camera) = camera {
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
    (constants, projection, camera)
}

// Keep the Xbox coordinate system for queued HUD pieces, prompts and text.
// Fades, borders and other full-width overlays must still cover the whole image.
fn widescreen_hud(draw: &Draw) -> bool {
    if draw.queue_slot.is_none()
        || draw.letterbox
        || draw.device.target != 0
        || !matches!(draw.device.shader, 0x44 | 0x144)
        || draw.strides[0] < 4
    {
        return false;
    }
    let mut left = f32::INFINITY;
    let mut right = f32::NEG_INFINITY;
    for vertex in draw.streams[0].chunks_exact(draw.strides[0] as usize) {
        let x = f32::from_le_bytes(vertex[..4].try_into().unwrap());
        left = left.min(x);
        right = right.max(x);
    }
    left > 1. || right < 639.
}

impl Uniforms {
    pub(super) fn emitter(mut self, emitter: bool) -> Self {
        if emitter {
            self.options[2] |= 512;
        }
        self
    }

    pub(super) fn weapon_coating(mut self, coating: Option<WeaponCoating>, opacity: f32) -> Self {
        if let Some(c) = coating {
            self.coating = [c.amount, c.wet, opacity, 10.];
            self.coating_flow = [c.flow[0], c.flow[1], c.flow[2], 0.];
        }
        self
    }

    pub fn new(
        draw: &Draw,
        sampling: Sampling<'_>,
        options: Options,
        lights: Option<&Lighting>,
        surface: Option<&water::Surface>,
        blade: bool,
        pose: Option<&DisplayPose>,
    ) -> Self {
        let Sampling { texel, detail } = sampling;
        let state = &draw.device;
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
        // RFD draws two additive passes on many pools. Their vertex colors
        // set the strength of the ripples. Whitening both as if they were
        // opaque night scenery doubles the highlight on the floor below.
        fog_color[3] =
            if matches!(surface, Some(water::Surface::Flat)) && draw.device.render[63] == 1 {
                0.
            } else {
                lights.map_or(0., |l| l.relighting)
            };
        let mut overrides = u32::from(!options.textures) | (u32::from(!options.shading) << 1);
        if draw.layer.stage_surface() && super::pipeline::scenery(state.shader) {
            overrides |= 32;
        }
        let units = lights.map_or(1., |l| l.units);
        let mut tile_scale = 0.;
        if let Some(detail) = detail {
            overrides |= 128;
            if draw.layer == crate::EffectLayer::OpaqueStage
                && let Some(period) = detail.world_tile
            {
                tile_scale = 1. / (units * f32::from(period));
            }
        }
        let closeup = if options.sharp_text
            && matches!(
                draw.layer,
                crate::EffectLayer::Glyph | crate::EffectLayer::SplitStatus
            ) {
            4
        } else if options.filtering > 0 && texel[..2] == [1.; 2] {
            u32::from(options.magnification)
        } else {
            0
        };
        let test = if r[60] != 0 && state.shader != 0x1002 {
            r[61] & 255
        } else {
            0
        };
        let capture_projection = matrix(1) * matrix(0) * matrix(6);
        let (constants, mut projection, camera) = geometry(draw, options, pose);
        if options.soft_heat && draw.layer == crate::EffectLayer::HeatHaze {
            overrides |= 256;
        }
        // In a centered perspective W is view Z. Reconstruct positions from
        // XYW before perspective division so the depth range loses no precision.
        let world_from_clip = if lights.is_some() || options.surface_detail != 0 || tile_scale != 0.
        {
            let view = camera.unwrap_or_else(|| matrix(1) * matrix(0));
            let rows = view.transpose();
            let clip =
                Mat4::from_cols(rows.x_axis, rows.y_axis, rows.w_axis, glam::Vec4::W).transpose();
            Mat4::from_scale(glam::Vec3::new(units, -units, units)) * clip.inverse()
        } else {
            Mat4::ZERO
        };
        let (water, waves) = if let (Some(l), Some(surface)) = (lights, surface) {
            overrides |= match surface {
                water::Surface::Flat => 4,
                water::Surface::Fall { .. } => 4 | 8,
            };
            let w = &l.water;
            (
                w.parameters,
                [w.time, u8::from(w.reflective) as f32, l.day, -1.],
            )
        } else {
            ([0.; 4], [0.; 4])
        };
        let blood = options.blood.adjust(draw, &mut projection, &mut overrides);
        let metal = lights.filter(|_| blade).map_or([0.; 4], |l| {
            let [r, g, b] = l
                .horizon
                .unwrap_or_else(|| [fog_color[0], fog_color[1], fog_color[2]].map(|v| v.powf(2.2)));
            [r, g, b, l.weapon_reflections]
        });
        let mut viewport = state.viewport.map(|v| v as f32);
        if options.single_view.is_some() && draw.layer == crate::EffectLayer::SplitStatus {
            viewport[1] += 240.;
        }
        if options.widescreen && widescreen_hud(draw) {
            let extra = viewport[2] / 3.;
            viewport[0] -= extra * 0.5;
            viewport[2] += extra;
        }
        Self {
            metal,
            breeze: [0.; 4],
            coating: [0.; 4],
            coating_flow: [0.; 4],
            stain: [
                options.blood.pigment[0],
                options.blood.pigment[1],
                options.blood.pigment[2],
                state.shader as f32,
            ],
            relief: [
                f32::from(options.surface_detail),
                f32::from(options.surface_strength.min(100)) * 0.01,
                tenchu_assets::relief::GRADIENT_RANGE,
                tile_scale,
            ],
            blood,
            water,
            waves,
            constants,
            world_from_clip: world_from_clip.to_cols_array_2d(),
            projection: projection.to_cols_array_2d(),
            depth_projection: [
                matrix(1).z_axis.z,
                matrix(1).w_axis.z,
                f32::from(
                    (options.camera.is_some() || options.replace_tracks)
                        && state.target == 0
                        && state.shader == 0x142
                        && matrix(1).z_axis.w == 1.,
                ),
                0.,
            ],
            capture_projection: capture_projection.to_cols_array_2d(),
            transform: if s[21] != 0 {
                state.transforms[2]
            } else {
                Mat4::IDENTITY.to_cols_array_2d()
            },
            viewport,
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
    pub caster: bool,
    pub shelter: bool,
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
        previous: Option<&Self>,
    ) {
        pass.set_bind_group(0, &buffers.bindings, &[self.uniform]);
        for (i, (id, sampler)) in self.bindings.iter().enumerate() {
            if previous.is_some_and(|p| p.bindings[i] == self.bindings[i]) {
                continue;
            }
            pass.set_bind_group(1 + i as u32, &images[id].bindings[sampler], &[]);
        }
        for (i, range) in self.streams.iter().enumerate() {
            if !range.is_empty() {
                pass.set_vertex_buffer(i as u32, buffers.vertices.slice(range.clone()));
            }
        }
        if previous.is_none() {
            pass.set_index_buffer(buffers.indices.slice(..), wgpu::IndexFormat::Uint16);
        }
        pass.draw_indexed(self.indices.clone(), 0, 0..1);
    }
}

#[derive(Default)]
pub(super) struct Batch {
    pub models: models::Cache,
    pub vertices: Vec<u8>,
    pub indices: Vec<u16>,
    pub uniforms: Vec<u8>,
    pub records: Vec<Record>,
}

pub(super) struct Scenery<'a> {
    pub motion: Option<&'a crate::Deformations>,
    pub stains: Option<(&'a wgpu::Device, &'a mut stains::Atlas)>,
    pub water: Option<&'a water::Surface>,
    pub vegetation: Option<&'a [PlantVertex]>,
    pub breeze: [f32; 4],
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
        mut uniforms: Uniforms,
        alignment: usize,
        scenery: Scenery<'_>,
    ) {
        let start = self.indices.len() as u32;
        let indices = &mut self.indices;
        let (triangles, spray) = match scenery.water {
            Some(water::Surface::Fall { triangles, spray })
                if triangles.len() + spray.len() + 4 <= 65536 =>
            {
                (triangles.as_slice(), spray.as_slice())
            }
            _ => (&[][..], &[][..]),
        };
        let plants = scenery.vegetation.unwrap_or_default();
        let model = self.models.get(draw);
        let src = &draw.indices;
        match (model, draw.primitive) {
            (Some(mesh), _) => indices.extend_from_slice(&mesh.indices),
            _ if !plants.is_empty() => indices.extend(0..plants.len() as u16),
            _ if !triangles.is_empty() => indices.extend(0..triangles.len() as u16),
            (_, 4) => {
                for edge in src.windows(2) {
                    indices.extend_from_slice(edge);
                }
            }
            (_, 6) => indices.extend(draw.triangle_indices().flatten()),
            (_, 7) => {
                for edge in src[1..].windows(2) {
                    indices.extend([src[0], edge[0], edge[1]]);
                }
            }
            (_, 8) => {
                for q in src.chunks_exact(4) {
                    indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                }
            }
            _ => indices.extend_from_slice(src),
        }
        let motion = scenery.motion.and_then(|m| m.get(&draw.skin()?.key()));
        let streams = std::array::from_fn(|i| {
            let start = self.vertices.len() as u64;
            if let Some(mesh) = model {
                self.vertices.extend_from_slice(&mesh.streams[i]);
            } else if i == 0 && !plants.is_empty() {
                uniforms.breeze = scenery.breeze;
                self.vertices
                    .extend_from_slice(bytemuck::cast_slice(plants));
            } else if i == 0 && !triangles.is_empty() {
                self.vertices
                    .extend_from_slice(bytemuck::cast_slice(triangles));
            } else {
                self.vertices.extend_from_slice(&draw.streams[i]);
            }
            if matches!(i, 0 | 2)
                && draw.strides[i] == 32
                && let Some(motion) = motion
            {
                let weights = model.map_or(&draw.streams[1], |m| &m.streams[1]);
                models::deform(
                    &mut self.vertices[start as usize..],
                    weights,
                    motion.as_ref(),
                );
            }
            if i == 0 && !spray.is_empty() {
                let first = (self.vertices.len() - start as usize) / size_of::<water::Vertex>();
                uniforms.waves[3] = first as f32;
                self.vertices.extend_from_slice(bytemuck::cast_slice(spray));
                indices.extend((first..first + spray.len()).map(|i| i as u16));
            }
            start..self.vertices.len() as u64
        });
        let next = self.uniforms.len().next_multiple_of(alignment);
        if let Some((device, stains)) = scenery.stains
            && let Some(skin) = draw.skin()
        {
            let data = streams
                .each_ref()
                .map(|r| &self.vertices[r.start as usize..r.end as usize]);
            stains.attach(device, draw, skin.key(), model, data, next as u32);
        }
        self.uniforms.resize(next, 0);
        self.uniforms
            .extend_from_slice(bytemuck::bytes_of(&uniforms));
        self.records.push(Record {
            pipeline,
            caster: pipeline.lit
                && scenery.water.is_none()
                && draw.layer != crate::EffectLayer::OriginalPatrolBody,
            shelter: draw.layer.stage_surface() && super::pipeline::scenery(draw.device.shader),
            bindings,
            streams,
            indices: start..indices.len() as u32,
            uniform: next as u32,
            viewport: draw.device.viewport,
            depth: draw.device.depth,
        });
    }
}
