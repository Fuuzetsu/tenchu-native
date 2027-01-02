use super::*;

// Sampler bits 0..5 encode address modes and filtering.
const HEIGHT: u8 = 1 << 7;

pub(super) struct Detail {
    view: wgpu::TextureView,
    pub world_tile: Option<u16>,
}

pub(super) struct Image {
    relief: std::sync::OnceLock<Option<wgpu::TextureView>>,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub detail: Option<Detail>,
    pub multisampled: Option<wgpu::TextureView>,
    pub depth: Option<Depth>,
    pub scale: [f32; 2],
    revision: u32,
    replacement: Option<Arc<tenchu_assets::pixels::Image>>,
    reconstruction: Option<tenchu_assets::darkness::reconstruction::Filter>,
    pub bindings: HashMap<u8, wgpu::BindGroup>,
    history: Option<(u32, wgpu::Texture)>,
}

pub(super) struct Depth {
    pub attachment: wgpu::TextureView,
    pub sampled: wgpu::TextureView,
    pub samples: u32,
}

impl Depth {
    pub fn new(device: &wgpu::Device, size: [u32; 2], samples: u32) -> Self {
        use wgpu::TextureUsages as U;
        let depth = allocate(
            device,
            size,
            DEPTH,
            U::RENDER_ATTACHMENT | U::TEXTURE_BINDING,
            samples,
            1,
        );
        Self {
            attachment: depth.create_view(&Default::default()),
            sampled: depth.create_view(&wgpu::TextureViewDescriptor {
                aspect: wgpu::TextureAspect::DepthOnly,
                ..Default::default()
            }),
            samples,
        }
    }
}

fn allocate(
    device: &wgpu::Device,
    [width, height]: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
    sample_count: u32,
    mip_level_count: u32,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("RFD surface"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count,
        sample_count,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}
impl Image {
    pub fn target(device: &wgpu::Device, size: [u32; 2], scale: [f32; 2], samples: u32) -> Self {
        use wgpu::TextureUsages as U;
        let mut target = Self::new(device, size, scale, U::RENDER_ATTACHMENT | U::COPY_SRC, 1);
        target.multisampled = (samples > 1).then(|| {
            allocate(device, size, COLOR, U::RENDER_ATTACHMENT, samples, 1)
                .create_view(&Default::default())
        });
        target.depth = Some(Depth::new(device, size, samples));
        target
    }

    pub fn create(device: &wgpu::Device, size: [u32; 2], mipmaps: bool, scale: [f32; 2]) -> Self {
        let levels = if mipmaps {
            size[0].max(size[1]).ilog2() + 1
        } else {
            1
        };
        Self::new(device, size, scale, wgpu::TextureUsages::empty(), levels)
    }

    fn new(
        device: &wgpu::Device,
        size: [u32; 2],
        scale: [f32; 2],
        usage: wgpu::TextureUsages,
        levels: u32,
    ) -> Self {
        use wgpu::TextureUsages as U;
        let texture = allocate(
            device,
            size,
            COLOR,
            usage | U::TEXTURE_BINDING | U::COPY_DST,
            1,
            levels,
        );
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            depth: None,
            multisampled: None,
            scale,
            revision: u32::MAX,
            replacement: None,
            reconstruction: None,
            detail: None,
            bindings: HashMap::new(),
            relief: Default::default(),
            history: None,
        }
    }

    // captureScreen and drawHistory sample the previous frame. Repainting
    // a paused tick with different settings must use that same input.
    pub fn begin_tick(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        tick: u32,
    ) {
        use wgpu::TextureUsages as U;
        let (saved, texture) = self.history.get_or_insert_with(|| {
            let size = [self.texture.width(), self.texture.height()];
            (
                tick.wrapping_sub(1),
                allocate(device, size, COLOR, U::COPY_SRC | U::COPY_DST, 1, 1),
            )
        });
        let (src, dst) = if *saved == tick {
            (&*texture, &self.texture)
        } else {
            *saved = tick;
            (&self.texture, &*texture)
        };
        encoder.copy_texture_to_texture(src.as_image_copy(), dst.as_image_copy(), src.size());
    }

    pub fn from_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        t: &crate::Texture,
        resolution: [u32; 2],
        options: &Options,
        (artwork, imported): (Option<&Artwork>, Option<&Replacements>),
        details: &mut [Option<wgpu::TextureView>],
    ) -> Self {
        let texel = [1. / t.width as f32, 1. / t.height as f32];
        if t.format == 0x12 {
            return Self::target(device, resolution, texel, 1);
        }
        if t.format == 0x24 {
            return Self::create(device, [t.width, t.height], false, texel);
        }
        let limit = device.limits().max_texture_dimension_2d;
        // Match once on creation, even for standalone images without a name.
        let id = (artwork.is_some() || imported.is_some())
            .then(|| t.artwork_id())
            .flatten();
        if let Some(id) = &id
            && let Some(image) = imported
                .and_then(|m| m.get(id))
                .or_else(|| artwork?.textures.get(id))
            && image.size.iter().all(|&n| (1..=limit).contains(&n))
            && image.rgba.len() == image.size[0] as usize * image.size[1] as usize * 4
        {
            let mut out = Self::create(device, image.size, options.mipmaps(), [1.; 2]);
            out.replacement = Some(image.clone());
            return out;
        }
        let dim = t.width.max(t.height);
        let reconstruction = artwork
            .zip(id.as_ref())
            .filter(|_| dim <= 2048 && dim <= limit / 2)
            .and_then(|(pack, id)| pack.reconstruction.get(id).copied());
        let factor = match options.upscale {
            _ if t.pixels.is_none() => 1,
            _ if reconstruction.is_some() => 2,
            4 if dim <= limit / 4 => 4,
            2 | 4 if dim <= limit / 2 => 2,
            _ => 1,
        };
        let mut out = Self::create(
            device,
            [t.width * factor, t.height * factor],
            options.mipmaps(),
            [1.; 2],
        );
        out.reconstruction = reconstruction;
        if let Some(pack) = artwork
            && let Some(id) = &id
        {
            let upload = |tile: &tenchu_assets::pixels::Image| {
                let mut image = Self::create(device, tile.size, true, [1.; 2]);
                image.upload(queue, &tile.rgba);
                image.view
            };
            if let Some((n, world_tile)) = pack.layers.tile(id) {
                let view = details[n].get_or_insert_with(|| upload(&pack.layers.tiles()[n]));
                out.detail = Some(Detail {
                    view: view.clone(),
                    world_tile,
                });
            } else if let Some(pixels) = t.pixels.as_deref()
                && let Some(tile) = pack.paintings.detail(id, [t.width, t.height], pixels)
            {
                out.detail = Some(Detail {
                    view: upload(&tile),
                    world_tile: None,
                });
            }
        }
        out
    }

    pub fn update(&mut self, queue: &wgpu::Queue, t: &crate::Texture) {
        if self.revision == t.revision {
            return;
        }
        if let Some(image) = self.replacement.clone() {
            self.upload(queue, &image.rgba);
        } else if let Some(pixels) = &t.pixels {
            if let Some(filter) = self.reconstruction
                && let Some(image) = filter.upscale([t.width, t.height], pixels)
            {
                self.upload(queue, &image);
            } else {
                let scale = (self.texture.width() / t.width) as u16;
                let (_, pixels) =
                    tenchu_assets::texture::reconstruct([t.width, t.height], pixels, scale);
                self.upload(queue, &pixels);
            }
        }
        self.revision = t.revision;
    }

    pub fn upload(&mut self, queue: &wgpu::Queue, pixels: &[u8]) {
        if self.relief.take().is_some() {
            self.bindings.retain(|key, _| key & HEIGHT == 0);
        }
        let mut size = self.texture.size();
        let mut data = std::borrow::Cow::Borrowed(pixels);
        for mip_level in 0..self.texture.mip_level_count() {
            if mip_level > 0 {
                data = std::borrow::Cow::Owned(tenchu_assets::pixels::reduce_mip(
                    &data,
                    [size.width, size.height],
                    true,
                ));
                size.width = (size.width / 2).max(1);
                size.height = (size.height / 2).max(1);
            }
            self.write_level(queue, mip_level, [size.width, size.height], &data);
        }
    }

    // The Xbox stage pass leaves its second texture stage unused for
    // plain opaque strips. Reuse it for the slope and height samples.
    pub fn relief(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        source: &crate::Texture,
        sampler: u8,
    ) -> Option<u8> {
        self.relief
            .get_or_init(|| {
                // Derive slopes from the chosen artwork before any reconstruction.
                let (size, pixels) = match &self.replacement {
                    Some(image) => (image.size, image.rgba.as_slice()),
                    None => ([source.width, source.height], source.pixels.as_deref()?),
                };
                let count = self
                    .texture
                    .mip_level_count()
                    .min(size[0].max(size[1]).ilog2() + 1);
                let levels: Vec<_> = (0..count).map(|n| size.map(|d| (d >> n).max(1))).collect();
                let maps = tenchu_assets::relief::mips(size, pixels, None, &levels);
                if maps.is_empty() {
                    return None;
                }
                let image = Self::create(device, size, levels.len() > 1, [1.; 2]);
                for (mip, pixels) in maps.into_iter().enumerate() {
                    image.write_level(queue, mip as u32, levels[mip], &pixels);
                }
                Some(image.view)
            })
            .as_ref()?;
        let key = sampler | 4 | HEIGHT;
        self.bind(device, layout, key);
        Some(key)
    }

    fn write_level(
        &self,
        queue: &wgpu::Queue,
        mip_level: u32,
        [width, height]: [u32; 2],
        data: &[u8],
    ) {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                mip_level,
                ..self.texture.as_image_copy()
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn bind(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: u8,
    ) -> &wgpu::BindGroup {
        self.bindings.entry(sampler).or_insert_with(|| {
            let view = if sampler & HEIGHT != 0 {
                self.relief.get().unwrap().as_ref().unwrap()
            } else {
                &self.view
            };
            Self::binding(
                device,
                layout,
                sampler,
                view,
                Some(self.detail.as_ref().map_or(view, |d| &d.view)),
            )
        })
    }

    pub fn panorama(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
    ) -> wgpu::BindGroup {
        Self::binding(device, layout, 6, &self.view, None)
    }

    pub(super) fn binding(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: u8,
        view: &wgpu::TextureView,
        detail: Option<&wgpu::TextureView>,
    ) -> wgpu::BindGroup {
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
        let level = (sampler & !HEIGHT) >> 3;
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: address(1),
            address_mode_v: address(2),
            min_filter: filter,
            mag_filter: filter,
            mipmap_filter: filter,
            lod_max_clamp: if level >= 2 { 32. } else { 0. },
            anisotropy_clamp: 1 << level.saturating_sub(2),
            ..Default::default()
        });
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("RFD material"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(detail.unwrap_or(view)),
                },
            ][..if detail.is_some() { 3 } else { 2 }],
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
    let texture = wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("RFD texture"),
        entries: &[
            entry(0, texture),
            entry(2, texture),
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
