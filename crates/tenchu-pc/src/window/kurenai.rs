mod artwork;
pub(crate) use artwork::export as export_artwork;
mod campaign;
mod graphics;
mod interpolation;
mod live;
mod pack_motion;
mod stains;
mod tracks;
mod wardrobe;
pub(super) use live::Application;
#[cfg(not(target_os = "android"))]
pub(crate) use live::benchmark_command;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Players {
    #[default]
    Solo,
    Keyboard,
    Controllers,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Launch {
    pub quick: Option<(u8, u8)>,
    pub players: Players,
}

pub(crate) fn run_with_loop(
    path: &Path,
    assets: campaign::Disc,
    launch: Launch,
    events: winit::event_loop::EventLoop<()>,
) -> Result<()> {
    let mut app = Application::new(path, assets, launch)?;
    if launch.quick.is_none() {
        app.intro();
    }
    crate::startup::remember(path, crate::startup::Destination::Kurenai);
    super::desktop::Current::Kurenai(Box::new(app)).run(events)
}

use std::{ffi::OsString, path::Path};
use tenchu_assets::Result;
use tenchu_kurenai::Assets;

pub(crate) fn command(args: &[OsString]) -> Result<()> {
    let render = args[0] == "render-kurenai";
    let usage = if render {
        "Usage: tenchu-native render-kurenai GAME.iso OUTPUT.png [--episode 0..17|21..39] [--layout 1..3] [--ticks N] [--coop] [--size WIDTHxHEIGHT]"
    } else {
        "Usage: tenchu-native play-kurenai GAME.iso [--episode 0..17|21..39] [--layout 1..3] [--coop | --two-pads]"
    };
    let options = args.get(2 + usize::from(render)..).ok_or(usage)?;
    let mut episode = None;
    let mut layout = 0;
    let mut ticks = 120;
    let mut size = None;
    let mut players = Players::Solo;
    let mut options = options.iter();
    while let Some(key) = options.next() {
        if key == "--coop" || (key == "--two-pads" && !render) {
            if players != Players::Solo {
                return Err(usage.into());
            }
            players = if key == "--coop" {
                Players::Keyboard
            } else {
                Players::Controllers
            };
            continue;
        }
        let value = options.next().and_then(|n| n.to_str()).ok_or(usage)?;
        match key.to_str() {
            Some("--episode") => episode = Some(value.parse::<u8>().map_err(|_| usage)?),
            Some("--layout") => {
                episode.get_or_insert(0);
                layout = value
                    .parse::<u8>()
                    .ok()
                    .filter(|n| (1..=3).contains(n))
                    .ok_or(usage)?
                    - 1
            }
            Some("--size") if render => size = Some(crate::cli::dimensions(value)?),
            Some("--ticks") if render => ticks = value.parse::<u32>().map_err(|_| usage)?,
            _ => return Err(usage.into()),
        }
    }
    if let Some(id) = episode {
        tenchu_kurenai::menu::Request::quick(id, layout, None)?;
    }
    let assets = Assets::open(crate::source::open_disc(Path::new(&args[1]))?)?;
    if render {
        live::render(
            assets,
            args[2].as_ref(),
            (episode.unwrap_or(0), layout),
            ticks,
            players != Players::Solo,
            size,
        )
    } else {
        run_with_loop(
            args[1].as_ref(),
            assets,
            Launch {
                quick: episode.map(|n| (n, layout)),
                players,
            },
            winit::event_loop::EventLoop::new().map_err(|e| e.to_string())?,
        )
    }
}
