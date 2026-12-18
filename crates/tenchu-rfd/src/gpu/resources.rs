use super::*;

pub(super) struct Image {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub depth: Option<wgpu::TextureView>,
    pub scale: [f32; 2],
    pub revision: u32,
    pub bindings: HashMap<u8, wgpu::BindGroup>,
}

fn allocate(
    device: &wgpu::Device,
    [width, height]: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("RFD surface"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}
impl Image {
    pub fn create(device: &wgpu::Device, size: [u32; 2], target: bool, scale: [f32; 2]) -> Self {
        use wgpu::TextureUsages as U;
        let mut usage = U::TEXTURE_BINDING | U::COPY_DST;
        let depth = target.then(|| {
            usage |= U::RENDER_ATTACHMENT | U::COPY_SRC;
            allocate(device, size, DEPTH, U::RENDER_ATTACHMENT).create_view(&Default::default())
        });
        let texture = allocate(device, size, COLOR, usage);
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            depth,
            scale,
            revision: u32::MAX,
            bindings: HashMap::new(),
        }
    }

    pub fn upload(&self, queue: &wgpu::Queue, pixels: &[u8]) {
        queue.write_texture(
            self.texture.as_image_copy(),
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.texture.width() * 4),
                rows_per_image: None,
            },
            self.texture.size(),
        );
    }

    pub fn bind(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: u8,
    ) -> &wgpu::BindGroup {
        self.bindings.entry(sampler).or_insert_with(|| {
            let address = |bit| {
                if sampler & bit != 0 {
                    wgpu::AddressMode::ClampToEdge
                } else {
                    wgpu::AddressMode::Repeat
                }
            };
            let filter = if sampler & 4 == 0 {
                wgpu::FilterMode::Nearest
            } else {
                wgpu::FilterMode::Linear
            };
            let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: address(1),
                address_mode_v: address(2),
                min_filter: filter,
                mag_filter: filter,
                ..Default::default()
            });
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("RFD material"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&self.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            })
        })
    }
}

pub(super) fn texture_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("RFD texture"),
        entries: &[
            entry(
                0,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(
                1,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
        ],
    })
}
pub(super) fn uniform_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("RFD draw"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: true,
                min_binding_size: wgpu::BufferSize::new(size_of::<Uniforms>() as u64),
            },
            count: None,
        }],
    })
}

pub(super) struct Buffers {
    pub vertices: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    uniforms: wgpu::Buffer,
    pub bindings: wgpu::BindGroup,
}

impl Buffers {
    pub fn upload(
        slot: &mut Option<Self>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        batch: &mut Batch,
    ) {
        if batch.records.is_empty() {
            return;
        }
        if batch.indices.len() % 2 == 1 {
            batch.indices.push(0);
        }
        let indices = bytemuck::cast_slice::<u16, u8>(&batch.indices);
        if slot.as_ref().is_none_or(|b| {
            (b.vertices.size() as usize) < batch.vertices.len()
                || (b.indices.size() as usize) < indices.len()
                || (b.uniforms.size() as usize) < batch.uniforms.len()
        }) {
            let alloc = |n: usize, usage| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("RFD batch"),
                    size: n.max(4096).next_power_of_two() as u64,
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            };
            let uniforms = alloc(batch.uniforms.len(), wgpu::BufferUsages::UNIFORM);
            let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("RFD uniforms"),
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &uniforms,
                        offset: 0,
                        size: wgpu::BufferSize::new(size_of::<Uniforms>() as u64),
                    }),
                }],
            });
            *slot = Some(Self {
                vertices: alloc(batch.vertices.len(), wgpu::BufferUsages::VERTEX),
                indices: alloc(indices.len(), wgpu::BufferUsages::INDEX),
                uniforms,
                bindings,
            });
        }
        let b = slot.as_ref().unwrap();
        queue.write_buffer(&b.vertices, 0, &batch.vertices);
        queue.write_buffer(&b.indices, 0, indices);
        queue.write_buffer(&b.uniforms, 0, &batch.uniforms);
    }
}
