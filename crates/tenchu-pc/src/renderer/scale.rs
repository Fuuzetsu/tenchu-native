//! Resolve the 3D frame to the physical window before drawing F1.
use wgpu::{
    self as w,
    util::{TextureBlitter, TextureBlitterBuilder},
};

pub(crate) struct Scaled {
    pub texture: w::Texture,
    pub view: w::TextureView,
    blit: TextureBlitter,
}

impl Scaled {
    pub fn prepare(
        current: &mut Option<Self>,
        device: &w::Device,
        format: w::TextureFormat,
        window: [u32; 2],
        size: [u32; 2],
    ) {
        if window == size {
            *current = None;
            return;
        }
        if current
            .as_ref()
            .is_some_and(|s| [s.texture.width(), s.texture.height()] == size)
        {
            return;
        }
        let texture = device.create_texture(&w::TextureDescriptor {
            label: Some("Game rendering resolution"),
            size: w::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            format,
            usage: w::TextureUsages::RENDER_ATTACHMENT | w::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let blit = current.take().map(|s| s.blit).unwrap_or_else(|| {
            TextureBlitterBuilder::new(device, format)
                .sample_type(w::FilterMode::Linear)
                .build()
        });
        *current = Some(Self {
            view: texture.create_view(&Default::default()),
            texture,
            blit,
        });
    }

    pub fn present(
        &self,
        device: &w::Device,
        encoder: &mut w::CommandEncoder,
        target: &w::TextureView,
    ) {
        self.blit.copy(device, encoder, &self.view, target);
    }
}
