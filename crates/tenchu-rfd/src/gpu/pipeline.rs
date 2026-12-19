use super::*;
use wgpu::{CompareFunction as Compare, StencilOperation as Stencil, VertexBufferLayout as Layout};

fn stream(stride: u64, attributes: &'static [wgpu::VertexAttribute]) -> Layout<'static> {
    Layout {
        array_stride: stride,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes,
    }
}

// Separate the extended PC layout from Xbox 0x142 in both pipeline caches.
pub(super) const PLANT: u32 = u32::MAX;
pub(super) fn scenery(shader: u32) -> bool {
    matches!(shader, PLANT | 0x142 | 0x1006..=0x1008)
}

pub(super) fn vertex_formats(shader: u32) -> Result<(&'static str, Vec<Layout<'static>>)> {
    use wgpu::vertex_attr_array as attrs;
    const BRANCH: &[wgpu::VertexAttribute] =
        &attrs![0=>Float32x3,1=>Unorm8x4,2=>Float32x2,3=>Uint32];
    const XYZ: &[wgpu::VertexAttribute] = &attrs![0=>Float32x3,1=>Unorm8x4,2=>Float32x2];
    const XYZW: &[wgpu::VertexAttribute] = &attrs![0=>Float32x4,1=>Unorm8x4,2=>Float32x2];
    const MODEL: &[wgpu::VertexAttribute] = &attrs![0=>Float32x3,1=>Float32x3,2=>Float32x2];
    const JOINT: &[wgpu::VertexAttribute] = &attrs![3=>Sint16x4,4=>Float32x3];
    const KEY: &[wgpu::VertexAttribute] = &attrs![5=>Float32x3,6=>Float32x3,7=>Float32x2];
    let p = match shader {
        0x42 => ("vs_world_color", vec![stream(16, &XYZ[..2])]),
        0x44 => ("vs_color", vec![stream(20, &XYZW[..2])]),
        0x112 => ("vs_world_normal", vec![stream(32, MODEL)]),
        PLANT => ("vs_foliage", vec![stream(28, BRANCH)]),
        0x142 => ("vs_world_texture", vec![stream(24, XYZ)]),
        0x144 => ("vs_texture", vec![stream(28, XYZW)]),
        0x1000..=0x1005 => {
            let name = [
                "vs_distant",
                "vs_actor",
                "vs_shadow",
                "vs_key_blend",
                "vs_pose",
                "vs_camouflage",
            ][(shader - 0x1000) as usize];
            let mut streams = vec![stream(32, MODEL), stream(20, JOINT)];
            if shader == 0x1003 {
                streams.push(stream(32, KEY));
            }
            (name, streams)
        }
        0x1006 => ("vs_legacy", vec![stream(32, MODEL)]),
        0x1007 => ("vs_highlight", vec![stream(32, MODEL)]),
        0x1008 => ("vs_vertex_color", vec![stream(24, XYZ)]),
        _ => return Err(format!("Unknown RFD vertex format {shader:#x}")),
    };
    Ok(p)
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub(super) struct Key {
    pub(super) shader: u32,
    pub(super) lit: bool,
    samples: u32,
    topology: wgpu::PrimitiveTopology,
    cull: Option<wgpu::Face>,
    depth: Compare,
    write: bool,
    blend: Option<wgpu::BlendComponent>,
    color: bool,
    stencil: wgpu::StencilFaceState,
}

fn comparison(value: u32) -> Result<Compare> {
    match value {
        0x201 => Ok(Compare::Less),
        0x203 => Ok(Compare::LessEqual),
        0x207 => Ok(Compare::Always),
        _ => Err(format!("Unknown RFD depth comparison {value:#x}")),
    }
}

fn factor(value: u32) -> Result<wgpu::BlendFactor> {
    use wgpu::BlendFactor::*;
    match value {
        0 => Ok(Zero),
        1 => Ok(One),
        0x302 => Ok(SrcAlpha),
        0x303 => Ok(OneMinusSrcAlpha),
        _ => Err(format!("Unknown RFD blend factor {value:#x}")),
    }
}

impl Key {
    pub(super) fn from_draw(draw: &Draw, samples: u32, lighting: bool) -> Result<Self> {
        let state = &draw.device.render;
        let blend = if state[59] != 0 {
            Some(wgpu::BlendComponent {
                src_factor: factor(state[62])?,
                dst_factor: factor(state[63])?,
                operation: if state[74] == 0x800b {
                    wgpu::BlendOperation::ReverseSubtract
                } else {
                    wgpu::BlendOperation::Add
                },
            })
        } else {
            None
        };
        let mut stencil = wgpu::StencilFaceState::IGNORE;
        if state[144] != 0 {
            stencil.compare = comparison(state[70])?;
            stencil.pass_op = match state[69] {
                0x1e02 => Stencil::IncrementWrap,
                0x1e03 => Stencil::DecrementWrap,
                _ => Stencil::Keep,
            };
        }
        let topology = match draw.primitive {
            1 => wgpu::PrimitiveTopology::PointList,
            2 | 4 => wgpu::PrimitiveTopology::LineList,
            _ => wgpu::PrimitiveTopology::TriangleList,
        };
        let write = state[143] != 0 && state[64] != 0;
        let lit = lighting
            && write
            && draw.device.target == 0
            && draw.device.transforms[1][2][3] == 1.
            && topology == wgpu::PrimitiveTopology::TriangleList
            && !matches!(draw.device.shader, 0x44 | 0x144 | 0x1002);
        Ok(Self {
            lit,
            shader: draw.device.shader,
            samples,
            topology,
            cull: match state[147] {
                0x900 => Some(wgpu::Face::Front),
                0x901 => Some(wgpu::Face::Back),
                _ => None,
            },
            depth: if state[143] != 0 {
                comparison(state[57])?
            } else {
                Compare::Always
            },
            write,
            color: state[67] != 0,
            blend,
            stencil,
        })
    }
    pub(super) fn create(
        self,
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
    ) -> Result<wgpu::RenderPipeline> {
        let (entry, buffers) = vertex_formats(self.shader)?;
        let stencil = wgpu::StencilState {
            front: self.stencil,
            back: self.stencil,
            read_mask: 255,
            write_mask: 255,
        };
        Ok(
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some(entry),
                    buffers: &buffers,
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState {
                    topology: self.topology,
                    front_face: wgpu::FrontFace::Cw,
                    cull_mode: self.cull,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: self.write,
                    depth_compare: self.depth,
                    stencil,
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: self.samples,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some("pixel"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR,
                        blend: self.blend.map(|b| wgpu::BlendState { color: b, alpha: b }),
                        write_mask: if self.color {
                            wgpu::ColorWrites::ALL
                        } else {
                            wgpu::ColorWrites::empty()
                        },
                    })],
                }),
                multiview: None,
                cache: None,
            }),
        )
    }
}
