//! Capture one completed game field. No profile, hardware input or host clock.
use super::super::{
    artwork::Library,
    graphics::{Aspect, Options},
    pack_motion::Springs,
    wardrobe::Wardrobe,
};
use super::{Campaign, Disc, Graphics, Pads, Session, Settings, Storage, Store, cinematic};
use crate::settings::KurenaiSplit;
use std::path::Path;
use tenchu_assets::Result;

fn natural_size(aspect: Aspect, split: Option<KurenaiSplit>) -> [u32; 2] {
    let mut size = match aspect {
        Aspect::Original => [1024, 768],
        Aspect::Wide => [1280, 720],
    };
    if let Some(layout) = split {
        size[usize::from(layout == KurenaiSplit::Stacked)] *= 2;
    }
    size
}

pub(in crate::window::kurenai) fn render(
    assets: Disc,
    path: &Path,
    start: (u8, u8),
    ticks: u32,
    coop: bool,
    size: Option<[u32; 2]>,
) -> Result<()> {
    let configured = std::env::var_os("TENCHU_SETTINGS").is_some();
    let settings = if configured {
        Store::new()?.load()?
    } else {
        Settings::default()
    };
    let mut options = if configured {
        Session::render_options(&settings.rendering(), None)
    } else {
        Options::default()
    };
    let artwork = Library::configured(&settings);
    let mut game = Campaign::open(assets, Storage::volatile(), Some(start), coop)?;
    let mut pads = Pads::default();
    let mut wardrobe = Wardrobe::default();
    let mut springs = Springs::default();
    let mut cameras = cinematic::Cameras::default();
    for _ in 0..ticks {
        game.idle_tick(&mut pads)?;
        cameras.advance(&game, &settings);
        wardrobe.update(&game, &settings)?;
        game.advance_tracks(&settings.graphics, &wardrobe);
        springs.advance(&game, &settings, artwork.as_ref(), &wardrobe);
    }
    wardrobe.update(&game, &settings)?;
    options.cinematic = cameras.sample(&game);
    let size = size.unwrap_or_else(|| match game.world() {
        Some(w) => natural_size(
            options.aspect(w),
            options.split(w).then_some(options.split_layout),
        ),
        None => natural_size(Aspect::Original, None),
    });
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .ok_or("No graphics adapter")?;
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    if size
        .iter()
        .any(|&d| d > graphics.gpu.device.limits().max_texture_dimension_2d)
    {
        return Err("Kurenai capture size exceeds GPU limits".into());
    }
    graphics.options = options;
    graphics.artwork = artwork;
    graphics.poses.dress(&wardrobe, 1.);
    graphics.poses.springs = springs.sample(&game, &settings, graphics.artwork.as_ref(), 1.);
    let image = graphics.gpu.capture_target(size);
    game.draw(&mut graphics, &image)?;
    crate::capture::read_image(&graphics.gpu.device, &graphics.gpu.queue, &image, path)
}
