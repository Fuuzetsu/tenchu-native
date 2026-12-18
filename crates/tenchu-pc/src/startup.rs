use crate::{
    source,
    storage::{self, UserFile},
};
#[cfg(not(target_os = "android"))]
use rfd::{FileDialog, MessageDialog, MessageLevel};
use std::path::{Path, PathBuf};
use tenchu_assets::{Result, game::GameAssets};

type Assets = GameAssets<source::DiscSource>;

const DISC_HELP: &str = "Select your original Shinobi Gaisen disc (SLPS-019.01, Japan) or Return from Darkness Xbox game partition (41560026).\n\nFor Gaisen select the CUE with its BIN files nearby. For Return from Darkness select your Xbox ISO. Disc folders and ZIP, TAR, TAR.GZ, TAR.XZ or TAR.ZST archives are also accepted. Archives are unpacked once into your local cache. Game assets are not included. Tenchu 2 is an optional import after Gaisen starts.";

pub enum Game {
    Gaisen(Box<Assets>),
    Darkness(tenchu_assets::disc::Disc<source::DiscSource>),
}

pub fn open_game(path: &Path) -> Result<Game> {
    let load = || {
        let disc = source::open_disc(path)?;
        if disc.is_xbox() {
            tenchu_rfd::verify(&disc)?;
            return Ok(Game::Darkness(disc));
        }
        let assets = GameAssets::open(disc)?;
        assets.verify_contents()?;
        Ok(Game::Gaisen(Box::new(assets)))
    };
    load().map_err(|error: String| format!("{}: {error}\n\n{DISC_HELP}", path.display()))
}

pub fn open(path: &Path) -> Result<Assets> {
    match open_game(path)? {
        Game::Gaisen(game) => Ok(*game),
        Game::Darkness(_) => Err("Select Shinobi Gaisen for this mode".into()),
    }
}

pub fn remember(path: &Path, xbox: bool) -> Result<()> {
    let file = if xbox {
        UserFile::Darkness
    } else {
        UserFile::LastDisc
    }
    .path()?;
    save_path(&file, path)?;
    storage::atomic_write(
        &UserFile::LaunchTitle.path()?,
        if xbox { b"rfd" } else { b"gaisen" },
    )
}

fn save_path(file: &Path, path: &Path) -> Result<()> {
    let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
    let previous = registered_path(file);
    let bytes = serde_json::to_vec(&absolute).map_err(|e| e.to_string())?;
    storage::atomic_write(file, &bytes)?;
    if let Some(old) = previous.filter(|old| *old != absolute) {
        crate::disc_storage::discard_previous(&old);
    }
    Ok(())
}

pub fn select(explicit: Option<&Path>) -> Result<Option<(PathBuf, Game)>> {
    let xbox = UserFile::LaunchTitle
        .path()
        .ok()
        .and_then(|p| storage::read(&p).ok())
        .as_deref()
        == Some(b"rfd");
    let remembered = if xbox {
        UserFile::Darkness
    } else {
        UserFile::LastDisc
    }
    .path()
    .ok();
    resolve(
        explicit,
        remembered.as_deref(),
        open_game,
        choose,
        |path, game| remember(path, matches!(game, Game::Darkness(_))),
    )
}

fn resolve<T>(
    explicit: Option<&Path>,
    saved: Option<&Path>,
    open: impl Fn(&Path) -> Result<T>,
    choose: impl FnOnce() -> Result<Option<(PathBuf, T)>>,
    save: impl Fn(&Path, &T) -> Result<()>,
) -> Result<Option<(PathBuf, T)>> {
    let result = previous_or_choose(explicit, saved, open, choose)?;
    if let Some((path, game)) = &result
        && let Err(error) = save(path, game)
    {
        eprintln!("Game opened, but its disc path could not be saved: {error}");
    }
    Ok(result)
}

fn previous_or_choose<T>(
    explicit: Option<&Path>,
    saved: Option<&Path>,
    open: impl Fn(&Path) -> Result<T>,
    choose: impl FnOnce() -> Result<Option<(PathBuf, T)>>,
) -> Result<Option<(PathBuf, T)>> {
    let registered = saved.and_then(registered_path);
    let selected = if let Some(path) = explicit {
        Some((path.to_owned(), open(path)?))
    } else {
        let previous =
            registered
                .as_ref()
                .filter(|path| path.exists())
                .and_then(|path| match open(path) {
                    Ok(assets) => {
                        println!("Using previous disc: {}", path.display());
                        Some((path.clone(), assets))
                    }
                    Err(error) => {
                        eprintln!("Previous disc could not be opened; choose it again: {error}");
                        None
                    }
                });
        match previous {
            Some(previous) => Some(previous),
            None => choose()?,
        }
    };
    Ok(selected)
}

pub(crate) fn remembered_path(saved: &Path) -> Option<PathBuf> {
    registered_path(saved).filter(|path| path.exists())
}

fn registered_path(saved: &Path) -> Option<PathBuf> {
    let load = || {
        let bytes = match crate::storage::read(saved) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.to_string()),
        };
        let path: PathBuf = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        Ok(path.is_absolute().then_some(path))
    };
    load().unwrap_or_else(|error: String| {
        eprintln!(
            "Could not read previous disc path from {}: {error}",
            saved.display()
        );
        None
    })
}

#[cfg(not(target_os = "android"))]
fn choose() -> Result<Option<(PathBuf, Game)>> {
    eprintln!("{DISC_HELP}\n\nCommand line: tenchu-native play '/path/to/game.cue'");
    if cfg!(target_os = "linux")
        && std::env::var_os("DISPLAY").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
    {
        return Err("A graphical desktop is needed for the disc picker and game".into());
    }
    MessageDialog::new()
        .set_title("Tenchu Native — game disc required")
        .set_description(DISC_HELP)
        .show();
    let mut title = "Tenchu Native — select your game disc or archive";
    loop {
        let Some(path) = FileDialog::new()
            .set_title(title)
            .add_filter("Game disc or archive", source::DISC_EXTENSIONS)
            .pick_file()
        else {
            return Ok(None);
        };
        match open_game(&path) {
            Ok(assets) => return Ok(Some((path, assets))),
            Err(error) => {
                eprintln!("{error}");
                show_error(&error);
                title =
                    "Disc unsupported or damaged — select a Gaisen CUE or Return from Darkness ISO";
            }
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn show_error(error: &str) {
    MessageDialog::new()
        .set_title("Tenchu Native — unable to start")
        .set_level(MessageLevel::Error)
        .set_description(error)
        .show();
}

#[cfg(test)]
mod tests;

#[cfg(target_os = "android")]
fn choose() -> Result<Option<(PathBuf, Game)>> {
    Err("Import a disc from the Android launcher before starting the game".into())
}
#[cfg(target_os = "android")]
pub fn show_error(error: &str) {
    crate::android::show_error(error);
}
