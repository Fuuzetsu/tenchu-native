use super::{COLOR, DEPTH};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollisionView {
    #[default]
    Hidden,
    Overlay,
    Xray,
    Only,
}

/// Presentation only. Level zero keeps the sampler state submitted by the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Override the primary world view and projection.
    pub camera: Option<glam::Mat4>,
    /// Override the right-hand world view in local split screen.
    pub second_camera: Option<glam::Mat4>,
    /// Keep queued Xbox interface artwork in proportion in a 16:9 view.
    pub widescreen: bool,
    /// Present one native split-screen view across the whole render target.
    /// The caller supplies its full-width camera in `camera`.
    pub single_view: Option<u8>,
    pub collision: CollisionView,
    pub replace_weather: bool,
    pub replace_tracks: bool,
    pub replace_splashes: bool,
    pub replace_gunfire: bool,
    pub distant_doors: bool,
    pub all_areas: bool,
    pub sharp_text: bool,
    pub models: super::ModelOptions,
    pub blood: super::BloodOptions,
    pub stencil_shadows: bool,
    pub samples: u32,
    pub filtering: u16,
    pub magnification: u16,
    pub upscale: u16,
    pub surface_detail: u16,
    pub surface_strength: u16,
    pub fog: bool,
    pub fog_distance: f32,
    pub fog_tint: [f32; 3],
    pub haze: f32,
    pub soft_heat: bool,
    pub recover_eyes: bool,
    pub textures: bool,
    pub shading: bool,
    pub exposure: f32,
    pub hide_hud: bool,
    pub hide_cinematic_bars: bool,
    pub hide_frame_history: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            camera: None,
            second_camera: None,
            widescreen: false,
            single_view: None,
            collision: CollisionView::Hidden,
            replace_weather: false,
            replace_tracks: false,
            replace_splashes: false,
            replace_gunfire: false,
            distant_doors: false,
            all_areas: false,
            sharp_text: false,
            models: Default::default(),
            blood: Default::default(),
            stencil_shadows: true,
            samples: 1,
            filtering: 0,
            magnification: 0,
            upscale: 1,
            surface_detail: 0,
            surface_strength: 0,
            fog: true,
            fog_distance: 1.,
            fog_tint: [0.; 3],
            haze: 0.,
            soft_heat: false,
            recover_eyes: false,
            textures: true,
            shading: true,
            exposure: 1.,
            hide_hud: false,
            hide_cinematic_bars: false,
            hide_frame_history: false,
        }
    }
}

impl Options {
    pub(super) fn mipmaps(self) -> bool {
        self.filtering >= 2
    }
}

pub fn sample_counts(adapter: &wgpu::Adapter, features: wgpu::Features) -> Vec<u32> {
    sample_counts_for(adapter, features, &[COLOR], DEPTH)
}

/// Counts supported by every scene attachment. The resolved color
/// planes may also be sampled by a later pass on the same frame.
pub fn sample_counts_for(
    adapter: &wgpu::Adapter,
    features: wgpu::Features,
    colors: &[wgpu::TextureFormat],
    depth: wgpu::TextureFormat,
) -> Vec<u32> {
    let flags = |f: wgpu::TextureFormat| {
        if features.contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES) {
            adapter.get_texture_format_features(f).flags
        } else {
            f.guaranteed_format_features(features).flags
        }
    };
    let colors: Vec<_> = colors.iter().copied().map(flags).collect();
    let depth = flags(depth);
    [1, 2, 4, 8, 16]
        .into_iter()
        .filter(|&n| {
            n == 1
                || adapter.get_info().backend != wgpu::Backend::Gl
                    && depth.sample_count_supported(n)
                    && colors.iter().all(|color| {
                        color.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
                            && color.sample_count_supported(n)
                    })
        })
        .collect()
}
