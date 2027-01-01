mod artwork;
pub(crate) use artwork::export as export_artwork;
mod campaign;

impl crate::settings::MenuButtons {
    // Preserve Triangle's third action (missions, item details, etc.)
    // even when Triangle is the player's choice for Back.
    fn kurenai(self, buttons: u16) -> u16 {
        use tenchu_kurenai::input::{CIRCLE, TRIANGLE};
        self.japanese(buttons)
            | if self == Self::CrossTriangle && buttons & CIRCLE != 0 {
                TRIANGLE
            } else {
                0
            }
    }

    fn kurenai_prompt(self, prompt: &str) -> std::borrow::Cow<'_, str> {
        let Some((button, action)) = prompt.split_once("  ") else {
            return prompt.into();
        };
        let (confirm, back) = self.names();
        let button = match button {
            "Circle" => confirm,
            "Cross" => back,
            "Triangle" if self == Self::CrossTriangle => "Circle",
            "Start or Cross" => return format!("Start or {back}  {action}").into(),
            _ => return prompt.into(),
        };
        format!("{button}  {action}").into()
    }
}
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
enum Start {
    #[default]
    Title,
    Launcher,
    Episode(u8, u8),
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Launch {
    start: Start,
    players: Players,
}

impl Launch {
    pub(crate) fn menu(quick: bool) -> Self {
        Self {
            start: if quick { Start::Launcher } else { Start::Title },
            players: Players::Solo,
        }
    }
}

pub(crate) fn run_with_loop(
    path: &Path,
    assets: campaign::Disc,
    launch: Launch,
    events: winit::event_loop::EventLoop<()>,
) -> Result<()> {
    let mut app = Application::new(path, assets, launch)?;
    if matches!(launch.start, Start::Title) {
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
        "Usage: tenchu-native play-kurenai [GAME.iso] [--quick | --episode 0..17|21..39 [--layout 1..3]] [--coop | --two-pads]"
    };
    let disc = args
        .get(1)
        .filter(|arg| !arg.as_encoded_bytes().starts_with(b"--"));
    if render && disc.is_none() {
        return Err(usage.into());
    }
    let first_option = 1 + usize::from(disc.is_some()) + usize::from(render);
    let options = args.get(first_option..).ok_or(usage)?;
    let mut quick = false;
    let mut episode = None;
    let mut layout = 0;
    let mut ticks = 120;
    let mut size = None;
    let mut players = Players::Solo;
    let mut options = options.iter();
    while let Some(key) = options.next() {
        if key == "--quick" && !render && !quick {
            quick = true;
            continue;
        }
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
    let mut launch = Launch {
        players,
        ..Launch::menu(quick)
    };
    if let Some(id) = episode {
        if quick {
            return Err(usage.into());
        }
        tenchu_kurenai::menu::Request::quick(id, layout, None)?;
        launch.start = Start::Episode(id, layout);
    }
    let path = match disc {
        Some(explicit) => std::path::PathBuf::from(explicit),
        None => {
            let Some(path) = crate::startup::Destination::Kurenai.disc()? else {
                return Ok(());
            };
            path
        }
    };
    let assets = Assets::open(crate::source::open_disc(&path)?)?;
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
            &path,
            assets,
            launch,
            winit::event_loop::EventLoop::new().map_err(|e| e.to_string())?,
        )
    }
}

#[test]
fn kurenai_command_checks_launch_choices_before_opening_a_disc() {
    for args in [
        "play-kurenai --episode 3 --quick",
        "play-kurenai --quick --layout 2",
        "play-kurenai --quick --coop --two-pads",
        "play-kurenai --quick --quick",
        "play-kurenai disc.iso --quick --episode 3",
        "render-kurenai --quick",
        "render-kurenai disc.iso out.png --quick",
    ] {
        let args: Vec<_> = args.split_whitespace().map(OsString::from).collect();
        assert!(
            command(&args).unwrap_err().starts_with("Usage:"),
            "{args:?}"
        );
    }
    let args = ["play-kurenai", "--episode", "18"].map(OsString::from);
    assert!(command(&args).unwrap_err().contains("0–17"));
}
