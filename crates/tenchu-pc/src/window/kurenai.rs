mod graphics;

use std::{ffi::OsString, path::Path};
use tenchu_assets::Result;
use tenchu_kurenai::Assets;

pub(crate) fn command(args: &[OsString]) -> Result<()> {
    let usage =
        "Usage: tenchu-native render-kurenai GAME.iso OUTPUT.png [--episode 0..17] [--ticks N]";
    let [_, disc, path, options @ ..] = args else {
        return Err(usage.into());
    };
    let mut episode = 0;
    let mut ticks = 120;
    for pair in options.chunks(2) {
        let [key, n] = pair else {
            return Err(usage.into());
        };
        let value = n.to_str().ok_or(usage)?;
        match key.to_str() {
            Some("--episode") => {
                episode = value.parse::<u8>().ok().filter(|&n| n < 18).ok_or(usage)?
            }
            Some("--ticks") => ticks = value.parse::<u32>().map_err(|_| usage)?,
            _ => return Err(usage.into()),
        }
    }
    let assets = Assets::open(crate::source::open_disc(Path::new(disc))?)?;
    graphics::render(assets, path.as_ref(), episode, ticks)
}
