use crate::{
    source,
    storage::{self, UserFile},
};
#[cfg(not(target_os = "android"))]
use rfd::{FileDialog, MessageDialog, MessageLevel};
use std::path::{Path, PathBuf};
use tenchu_assets::{Result, game::GameAssets, tenchu2::Edition};

type Assets = GameAssets<source::DiscSource>;

const DISC_HELP: &str = "Select one game disc. Each game works on its own.\n\n• Shinobi Gaisen (Japan, SLPS-019.01)\n• Tenchu 2 (Japan, SLPS-030.40)\n• Return from Darkness (Xbox USA/Asia, 41560026)\n\nFor PlayStation games, select the CUE with its BIN files nearby. For Xbox, select the full ISO or game-partition XISO. Disc folders and ZIP, TAR, TAR.GZ, TAR.XZ or TAR.ZST archives are accepted. Game assets are not included.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    Gaisen,
    Tenchu2,
    Darkness,
}

impl Destination {
    pub(crate) fn registered(self) -> Option<PathBuf> {
        match self {
            Self::Gaisen => registered_path(&UserFile::LastDisc.path().ok()?),
            Self::Darkness => registered_path(&UserFile::Darkness.path().ok()?),
            Self::Tenchu2 => crate::tenchu2::menu::known_discs()
                .into_iter()
                .find_map(|(edition, path)| (edition == Edition::Japan).then_some(path)),
        }
    }

    fn key(self) -> &'static [u8] {
        match self {
            Self::Gaisen => b"gaisen",
            Self::Tenchu2 => b"tenchu2",
            Self::Darkness => b"rfd",
        }
    }
}

pub enum Game {
    Gaisen(Box<Assets>),
    Tenchu2(tenchu_assets::disc::Disc<source::DiscSource>),
    Darkness(tenchu_assets::disc::Disc<source::DiscSource>),
}

impl Game {
    pub(crate) fn destination(&self) -> Destination {
        match self {
            Self::Gaisen(_) => Destination::Gaisen,
            Self::Tenchu2(_) => Destination::Tenchu2,
            Self::Darkness(_) => Destination::Darkness,
        }
    }
}

pub fn open_game(path: &Path) -> Result<Game> {
    load_game(path).map_err(|error| format!("{error}\n\n{DISC_HELP}"))
}

fn load_game(path: &Path) -> Result<Game> {
    let load = || {
        let disc = source::open_disc(path)?;
        if disc.is_xbox() {
            tenchu_rfd::verify(&disc)?;
            return Ok(Game::Darkness(disc));
        }
        if disc.find("VIDEO_TS").is_ok_and(|entry| entry.directory) {
            return Err("Found DVD video but no Xbox game partition. Select a complete Xbox disc image or the game partition (XISO).".into());
        }
        match Edition::detect(&disc) {
            Ok(Edition::Japan) => {
                tenchu_assets::tenchu2::campaign::Campaign::load(&disc)?;
                tenchu_assets::tenchu2::title::Resources::load(&disc)?;
                tenchu_assets::tenchu2::audio::menu(&disc)?;
                return Ok(Game::Tenchu2(disc));
            }
            Ok(Edition::Europe) => return Err("This European Tenchu 2 disc provides optional voices and cinematics. Select Japanese Tenchu 2 (SLPS-030.40) to play the campaign.".into()),
            Err(_) => {}
        }
        let assets = GameAssets::open(disc)?;
        assets.verify_contents()?;
        Ok(Game::Gaisen(Box::new(assets)))
    };
    load().map_err(|error: String| format!("{}\n{error}", path.display()))
}

pub fn open(path: &Path) -> Result<Assets> {
    match open_game(path)? {
        Game::Gaisen(game) => Ok(*game),
        Game::Darkness(_) | Game::Tenchu2(_) => Err("Select Shinobi Gaisen for this mode".into()),
    }
}

pub(crate) fn remember(path: &Path, title: Destination) -> Result<()> {
    match title {
        Destination::Gaisen => save_path(&UserFile::LastDisc.path()?, path)?,
        Destination::Darkness => save_path(&UserFile::Darkness.path()?, path)?,
        Destination::Tenchu2 => {
            let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
            crate::tenchu2::menu::remember(&absolute)?;
        }
    }
    storage::atomic_write(&UserFile::LaunchTitle.path()?, title.key())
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

pub fn select(explicit: Option<&Path>, dropped: bool) -> Result<Option<(PathBuf, Game)>> {
    let last = UserFile::LaunchTitle
        .path()
        .ok()
        .and_then(|p| storage::read(&p).ok());
    let mut saved = [
        Destination::Gaisen,
        Destination::Darkness,
        Destination::Tenchu2,
    ];
    saved.sort_by_key(|title| Some(title.key()) != last.as_deref());
    // A dropped file can be corrected in the picker. Explicit CLI commands
    // must fail on the requested path, even if another disc is playable.
    let candidates: Vec<_> = if dropped {
        explicit.into_iter().map(Path::to_owned).collect()
    } else if explicit.is_some() {
        Vec::new()
    } else {
        saved
            .into_iter()
            .filter_map(Destination::registered)
            .collect()
    };
    resolve(
        explicit.filter(|_| !dropped),
        candidates,
        load_game,
        choose,
        recovered,
        |path, game| remember(path, game.destination()),
    )
}

fn resolve<T>(
    explicit: Option<&Path>,
    candidates: impl IntoIterator<Item = PathBuf>,
    open: impl Fn(&Path) -> Result<T>,
    choose: impl FnOnce(Option<&str>) -> Result<Option<(PathBuf, T)>>,
    recovered: impl FnOnce(&str, &Path),
    save: impl Fn(&Path, &T) -> Result<()>,
) -> Result<Option<(PathBuf, T)>> {
    let result = match explicit {
        Some(path) => Some((path.to_owned(), open(path)?)),
        None => previous_or_choose(candidates, open, choose, recovered)?,
    };
    if let Some((path, game)) = &result
        && let Err(error) = save(path, game)
    {
        eprintln!("Game opened, but its disc path could not be saved: {error}");
    }
    Ok(result)
}

fn previous_or_choose<T>(
    candidates: impl IntoIterator<Item = PathBuf>,
    open: impl Fn(&Path) -> Result<T>,
    choose: impl FnOnce(Option<&str>) -> Result<Option<(PathBuf, T)>>,
    recovered: impl FnOnce(&str, &Path),
) -> Result<Option<(PathBuf, T)>> {
    let mut errors = Vec::new();
    for path in candidates {
        if !path.exists() {
            errors.push(format!("Cannot find the disc at {}", path.display()));
            continue;
        }
        match open(&path) {
            Ok(game) => {
                if !errors.is_empty() {
                    recovered(&errors.join("\n\n"), &path);
                }
                println!("Using previous disc: {}", path.display());
                return Ok(Some((path, game)));
            }
            Err(error) => {
                eprintln!("Could not open saved disc: {error}");
                errors.push(error);
            }
        }
    }
    let message = errors.join("\n\n");
    choose((!message.is_empty()).then_some(message.as_str()))
}

fn recovered(problem: &str, path: &Path) {
    let message = format!(
        "{problem}\n\nOpening {}. You can reconnect the other disc from the title screen.",
        path.display()
    );
    #[cfg(not(target_os = "android"))]
    MessageDialog::new()
        .set_title("Tenchu Native — using another saved disc")
        .set_level(MessageLevel::Warning)
        .set_description(message)
        .show();
    #[cfg(target_os = "android")]
    eprintln!("{message}");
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
fn choose(problem: Option<&str>) -> Result<Option<(PathBuf, Game)>> {
    eprintln!("{DISC_HELP}\n\nCommand line: tenchu-native play '/path/to/game.cue'");
    if cfg!(target_os = "linux")
        && std::env::var_os("DISPLAY").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
    {
        return Err("A graphical desktop is needed for the disc picker and game".into());
    }
    MessageDialog::new()
        .set_title("Tenchu Native — game disc required")
        .set_description(match problem {
            Some(error) => format!("{error}\n\nChoose a different Gaisen or Japanese Tenchu 2 CUE, or a Return from Darkness ISO or XISO. Cancelling keeps your saved paths."),
            None => DISC_HELP.to_owned()
        })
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
                title = "Disc unsupported or damaged — select a Gaisen or Japanese Tenchu 2 CUE, or an Xbox ISO or XISO";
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
fn choose(_: Option<&str>) -> Result<Option<(PathBuf, Game)>> {
    Err("Import a disc from the Android launcher before starting the game".into())
}
#[cfg(target_os = "android")]
pub fn show_error(error: &str) {
    crate::android::show_error(error);
}
