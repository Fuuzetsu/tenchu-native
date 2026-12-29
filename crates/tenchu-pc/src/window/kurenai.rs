mod campaign;
mod graphics;
mod live;
pub(super) use live::Application;

pub(crate) fn run_with_loop(
    path: &Path,
    assets: campaign::Disc,
    quick: Option<(u8, u8)>,
    events: winit::event_loop::EventLoop<()>,
) -> Result<()> {
    let app = Application::new(assets, quick)?;
    crate::startup::remember(path, crate::startup::Destination::Kurenai);
    super::desktop::Current::Kurenai(Box::new(app)).run(events)
}

use std::{ffi::OsString, path::Path};
use tenchu_assets::Result;
use tenchu_kurenai::Assets;

pub(crate) fn command(args: &[OsString]) -> Result<()> {
    let render = args[0] == "render-kurenai";
    let usage = if render {
        "Usage: tenchu-native render-kurenai GAME.iso OUTPUT.png [--episode 0..17] [--ticks N]"
    } else {
        "Usage: tenchu-native play-kurenai GAME.iso [--episode 0..17] [--layout 1..3]"
    };
    let options = args.get(2 + usize::from(render)..).ok_or(usage)?;
    let mut episode = None;
    let mut layout = 0;
    let mut ticks = 120;
    for pair in options.chunks(2) {
        let [key, n] = pair else {
            return Err(usage.into());
        };
        let value = n.to_str().ok_or(usage)?;
        match key.to_str() {
            Some("--episode") => {
                episode = Some(value.parse::<u8>().ok().filter(|&n| n < 18).ok_or(usage)?)
            }
            Some("--layout") if !render => {
                episode.get_or_insert(0);
                layout = value
                    .parse::<u8>()
                    .ok()
                    .filter(|n| (1..=3).contains(n))
                    .ok_or(usage)?
                    - 1
            }
            Some("--ticks") if render => ticks = value.parse::<u32>().map_err(|_| usage)?,
            _ => return Err(usage.into()),
        }
    }
    let assets = Assets::open(crate::source::open_disc(Path::new(&args[1]))?)?;
    if render {
        graphics::render(assets, args[2].as_ref(), episode.unwrap_or(0), ticks)
    } else {
        run_with_loop(
            args[1].as_ref(),
            assets,
            episode.map(|n| (n, layout)),
            winit::event_loop::EventLoop::new().map_err(|e| e.to_string())?,
        )
    }
}
