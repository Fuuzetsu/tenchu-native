use crate::{
    source,
    storage::{self, UserFile},
};
#[cfg(not(target_os = "android"))]
use rfd::{FileDialog, MessageDialog, MessageLevel};
use std::path::{Path, PathBuf};
use tenchu_assets::{Result, game::GameAssets, tenchu2::Edition};

#[cfg(not(target_os = "android"))]
pub(crate) mod chooser;

type Assets = GameAssets<source::DiscSource>;

const DISC_HELP: &str = "Select one game disc. Each game works on its own.\n\n• Shinobi Gaisen (Japan, SLPS-019.01)\n• Tenchu 2 (Japan, SLPS-030.40)\n• Return from Darkness (Xbox USA/Asia, 41560026)\n• Tenchu Kurenai (PS2 Japan, SLPS-25384)\n• Shinobi Taizen (PSP Japan, ULJS-00018)\n\nFor Taizen, select the UMD ISO or CHD. For Kurenai, select the PS2 ISO or DVD CHD. For PlayStation 1 games, select the CUE with its BIN files nearby or a raw CD CHD. For Xbox, select the full ISO or game-partition XISO. Disc folders and ZIP, TAR, TAR.GZ, TAR.XZ or TAR.ZST archives are accepted. Game assets are not included.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    Gaisen,
    Tenchu2,
    Darkness,
    Kurenai,
    Taizen,
}

impl Destination {
    pub(crate) const ALL: [Self; 5] = [
        Self::Gaisen,
        Self::Tenchu2,
        Self::Darkness,
        Self::Kurenai,
        Self::Taizen,
    ];

    pub(crate) fn adjacent(self, right: bool) -> Self {
        let index = Self::ALL.iter().position(|&game| game == self).unwrap();
        let offset = if right { 1 } else { Self::ALL.len() - 1 };
        Self::ALL[(index + offset) % Self::ALL.len()]
    }

    pub(crate) fn title_buttons(self, ui: &mut egui::Ui) -> Option<Self> {
        let left = self.adjacent(false);
        let right = self.adjacent(true);
        let mut clicked = None;
        if ui.button(format!("◀ {}", left.name())).clicked() {
            clicked = Some(left);
        }
        if ui.button(format!("{} ▶", right.name())).clicked() {
            clicked = Some(right);
        }
        for game in Self::ALL {
            if game != self && game != left && game != right && ui.button(game.name()).clicked() {
                clicked = Some(game);
            }
        }
        clicked
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Gaisen => "Shinobi Gaisen",
            Self::Tenchu2 => "Tenchu 2",
            Self::Darkness => "Return from Darkness",
            Self::Kurenai => "Tenchu Kurenai",
            Self::Taizen => "Tenchu Shinobi Taizen",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn pick_disc(self) -> Option<PathBuf> {
        FileDialog::new()
            .set_title(match self {
                Self::Taizen => "Select Shinobi Taizen · Japanese PSP ULJS-00018",
                Self::Kurenai => "Select Tenchu Kurenai · Japanese PS2 SLPS-25384",
                Self::Darkness => "Select Return from Darkness · Xbox ISO or XISO",
                Self::Tenchu2 => "Select Tenchu 2 · Japanese SLPS-030.40",
                Self::Gaisen => "Select Shinobi Gaisen · SLPS-019.01",
            })
            .add_filter("Game disc or archive", source::DISC_EXTENSIONS)
            .pick_file()
    }

    pub(crate) fn last_played() -> Option<Self> {
        let bytes = storage::read(&UserFile::LaunchTitle.path().ok()?).ok()?;
        Self::from_key(&bytes)
    }

    pub(crate) fn from_key(bytes: &[u8]) -> Option<Self> {
        Self::ALL.into_iter().find(|title| title.key() == bytes)
    }

    pub(crate) fn played(self) {
        if let Err(error) = UserFile::LaunchTitle
            .path()
            .and_then(|file| storage::atomic_write(&file, self.key()))
        {
            eprintln!("Could not save the last game played: {error}");
        }
    }

    pub(crate) fn registered(self) -> Option<PathBuf> {
        match self {
            Self::Gaisen => registered_path(&UserFile::LastDisc.path().ok()?),
            Self::Taizen => registered_path(&UserFile::Taizen.path().ok()?),
            Self::Kurenai => registered_path(&UserFile::Kurenai.path().ok()?),
            Self::Darkness => registered_path(&UserFile::Darkness.path().ok()?),
            Self::Tenchu2 => crate::tenchu2::menu::known_discs()
                .into_iter()
                .find_map(|(edition, path)| (edition == Edition::Japan).then_some(path)),
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn android_key(self) -> &'static str {
        match self {
            Self::Gaisen => "disc-path",
            Self::Tenchu2 => "tenchu2-japan-path",
            Self::Darkness => "darkness-path",
            Self::Kurenai => "kurenai-path",
            Self::Taizen => "taizen-path",
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn imported(self, root: &Path) -> Option<PathBuf> {
        let path =
            std::fs::read_to_string(root.join(format!("{}.txt", self.android_key()))).ok()?;
        Some(PathBuf::from(path.trim()))
    }

    fn key(self) -> &'static [u8] {
        match self {
            Self::Gaisen => b"gaisen",
            Self::Tenchu2 => b"tenchu2",
            Self::Darkness => b"rfd",
            Self::Kurenai => b"kurenai",
            Self::Taizen => b"taizen",
        }
    }
}

pub enum Game {
    Gaisen(Box<Assets>),
    Tenchu2(tenchu_assets::disc::Disc<source::DiscSource>),
    Darkness(tenchu_assets::disc::Disc<source::DiscSource>),
    Taizen(tenchu_taizen::Assets),
    Kurenai(Box<tenchu_kurenai::Assets<source::DiscSource>>),
}

impl Game {
    pub(crate) fn destination(&self) -> Destination {
        match self {
            Self::Gaisen(_) => Destination::Gaisen,
            Self::Tenchu2(_) => Destination::Tenchu2,
            Self::Darkness(_) => Destination::Darkness,
            Self::Taizen(_) => Destination::Taizen,
            Self::Kurenai(_) => Destination::Kurenai,
        }
    }
}

pub fn open_game(path: &Path) -> Result<Game> {
    load_game(path).map_err(|error| format!("{error}\n\n{DISC_HELP}"))
}

fn open_kurenai(
    disc: tenchu_assets::disc::Disc<source::DiscSource>,
) -> Result<Box<tenchu_kurenai::Assets<source::DiscSource>>> {
    let assets = tenchu_kurenai::Assets::open(disc)?;
    assets.menu_art(tenchu_assets::kurenai::menu::Screen::Title)?;
    assets.input_tables()?;
    assets.save_tables()?;
    Ok(Box::new(assets))
}

pub(crate) fn is_kurenai(disc: &tenchu_assets::disc::Disc<source::DiscSource>) -> bool {
    disc.find("SLPS_253.84").is_ok()
}

pub(crate) fn connect_kurenai(
    path: &Path,
    disc: tenchu_assets::disc::Disc<source::DiscSource>,
) -> Result<()> {
    open_kurenai(disc)?;
    register(path, Destination::Kurenai)
}

fn load_game(path: &Path) -> Result<Game> {
    source::open_disc(path)
        .and_then(identify)
        .map_err(|error| format!("{}\n{error}", path.display()))
}

pub(crate) fn identify(disc: tenchu_assets::disc::Disc<source::DiscSource>) -> Result<Game> {
    if disc.is_xbox() {
        tenchu_rfd::verify(&disc)?;
        return Ok(Game::Darkness(disc));
    }
    if disc.find("UMD_DATA.BIN").is_ok() {
        if tenchu_taizen::Localization::recognizes(&disc) {
            return Err("Time of the Assassins supplies five languages. Import it with import-assassins or from F1 in Shinobi Taizen (ULJS-00018).".into());
        }
        return Ok(Game::Taizen(tenchu_taizen::Assets::open(disc)?));
    }
    if is_kurenai(&disc) {
        return Ok(Game::Kurenai(open_kurenai(disc)?));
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
}

pub fn open(path: &Path) -> Result<Assets> {
    match open_game(path)? {
        Game::Gaisen(game) => Ok(*game),
        Game::Darkness(_) | Game::Tenchu2(_) | Game::Kurenai(_) | Game::Taizen(_) => {
            Err("Select Shinobi Gaisen for this mode".into())
        }
    }
}

pub(crate) fn remember(path: &Path, title: Destination) {
    if let Err(error) = register(path, title) {
        eprintln!("Game opened, but its disc path could not be saved: {error}");
    }
    title.played();
}

fn register(path: &Path, title: Destination) -> Result<()> {
    match title {
        Destination::Gaisen => save_path(&UserFile::LastDisc.path()?, path)?,
        Destination::Taizen => save_path(&UserFile::Taizen.path()?, path)?,
        Destination::Kurenai => save_path(&UserFile::Kurenai.path()?, path)?,
        Destination::Darkness => save_path(&UserFile::Darkness.path()?, path)?,
        Destination::Tenchu2 => {
            let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
            crate::tenchu2::menu::remember(&absolute)?;
        }
    }
    Ok(())
}

pub(crate) fn save_path(file: &Path, path: &Path) -> Result<()> {
    let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
    let previous = registered_path(file);
    let bytes = serde_json::to_vec(&absolute).map_err(|e| e.to_string())?;
    storage::atomic_write(file, &bytes)?;
    if let Some(old) = previous.filter(|old| *old != absolute) {
        crate::disc_storage::discard_previous(&old);
    }
    Ok(())
}

pub(crate) fn select(
    explicit: Option<&Path>,
    expected: Option<Destination>,
    dropped: bool,
    pick: impl FnOnce(&[Destination], crate::settings::MenuButtons) -> Result<Option<Destination>>,
) -> Result<Option<(PathBuf, Game)>> {
    if let Some(title) = expected {
        let path = explicit.ok_or("Pass a disc path before --game")?;
        return Ok(Some((path.to_owned(), open_registered(title, path)?)));
    }
    resolve(
        explicit,
        dropped,
        load_game,
        || {
            let (preferred, buttons) = preferences();
            let candidates = Destination::ALL
                .into_iter()
                .filter_map(|title| title.registered().map(|path| (title, path)));
            previous_or_choose(
                candidates,
                preferred,
                open_registered,
                |titles| pick(titles, buttons),
                choose,
                recovered,
            )
        },
        |problem| choose(DiscRequest::Any(problem)),
    )
}

// An explicit command must fail on the requested path. A dropped file can
// instead be corrected in the disc picker. Neither goes through the game menu.
fn resolve<T>(
    explicit: Option<&Path>,
    dropped: bool,
    open: impl FnOnce(&Path) -> Result<T>,
    saved: impl FnOnce() -> Result<Option<(PathBuf, T)>>,
    choose: impl FnOnce(Option<&str>) -> Result<Option<(PathBuf, T)>>,
) -> Result<Option<(PathBuf, T)>> {
    let Some(path) = explicit else { return saved() };
    match open(path) {
        Ok(game) => Ok(Some((path.to_owned(), game))),
        Err(error) if dropped => choose(Some(&error)),
        Err(error) => Err(error),
    }
}

fn open_registered(title: Destination, path: &Path) -> Result<Game> {
    let game = load_game(path)?;
    if game.destination() != title {
        return Err(format!(
            "Expected {} but found {}. Reconnect the correct disc.",
            title.name(),
            game.destination().name()
        ));
    }
    Ok(game)
}

fn preferences() -> (Option<Destination>, crate::settings::MenuButtons) {
    let settings = crate::settings::Store::new()
        .and_then(|s| s.load())
        .unwrap_or_default();
    (
        preferred(settings.ask_which_game, Destination::last_played()),
        settings.menu_buttons(),
    )
}

fn preferred(ask: bool, last: Option<Destination>) -> Option<Destination> {
    if ask { None } else { last }
}

// Imported PS1 discs on Android have already passed the import checks and
// live in private storage. An Xbox import can also be a resource-only build.
#[cfg(target_os = "android")]
pub(crate) fn android_games(root: &Path) -> Vec<Destination> {
    let candidates = Destination::ALL
        .into_iter()
        .filter_map(|title| title.imported(root).map(|path| (title, path)));
    available_games(
        candidates,
        preferences().0,
        |title, path| {
            if matches!(
                title,
                Destination::Darkness | Destination::Kurenai | Destination::Taizen
            ) {
                open_registered(title, path)?;
            }
            Ok(())
        },
        |_, _| {},
    )
    .into_iter()
    .map(|(title, ..)| title)
    .collect()
}

fn available_games<T>(
    candidates: impl IntoIterator<Item = (Destination, PathBuf)>,
    preferred: Option<Destination>,
    open: impl Fn(Destination, &Path) -> Result<T>,
    mut failed: impl FnMut(Destination, String),
) -> Vec<(Destination, PathBuf, T)> {
    let mut candidates: Vec<_> = candidates.into_iter().collect();
    candidates.sort_by_key(|(title, _)| Some(*title) != preferred);
    let mut games = Vec::new();
    for (title, path) in candidates {
        let result = if path.exists() {
            open(title, &path)
        } else {
            Err(format!("Cannot find the disc at {}", path.display()))
        };
        match result {
            // Normal launches only open one disc, even with multiple archives.
            Ok(game) => {
                games.push((title, path, game));
                if Some(title) == preferred {
                    break;
                }
            }
            Err(error) => {
                eprintln!("Could not open saved disc: {error}");
                failed(title, error);
            }
        }
    }
    games
}

enum DiscRequest<'a> {
    Any(Option<&'a str>),
    Connect(Destination),
}

fn previous_or_choose<T>(
    candidates: impl IntoIterator<Item = (Destination, PathBuf)>,
    preferred: Option<Destination>,
    open: impl Fn(Destination, &Path) -> Result<T>,
    pick: impl FnOnce(&[Destination]) -> Result<Option<Destination>>,
    choose: impl FnOnce(DiscRequest<'_>) -> Result<Option<(PathBuf, T)>>,
    recovered: impl FnOnce(&str, &Path),
) -> Result<Option<(PathBuf, T)>> {
    let mut errors = Vec::new();
    let mut games = available_games(candidates, preferred, open, |title, error| {
        errors.push((title, error))
    });
    match games.len() {
        0 => {
            let errors = errors
                .into_iter()
                .map(|(_, e)| e)
                .collect::<Vec<_>>()
                .join("\n\n");
            choose(DiscRequest::Any(
                (!errors.is_empty()).then_some(errors.as_str()),
            ))
        }
        1 => {
            let (_, path, game) = games.pop().unwrap();
            if let Some((_, error)) = errors.iter().find(|(t, _)| Some(*t) == preferred) {
                recovered(error, &path);
            }
            Ok(Some((path, game)))
        }
        _ => {
            let titles: Vec<_> = games.iter().map(|(title, ..)| *title).collect();
            let Some(selection) = pick(&titles)? else {
                return Ok(None);
            };
            if let Some((_, path, game)) = games.into_iter().find(|(title, ..)| *title == selection)
            {
                return Ok(Some((path, game)));
            }
            choose(DiscRequest::Connect(selection))
        }
    }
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

pub(crate) fn assassins_disc() -> Option<PathBuf> {
    std::env::var_os("TENCHU_ASSASSINS_DISC")
        .map(PathBuf::from)
        .or_else(|| remembered_path(&UserFile::Assassins.path().ok()?))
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
fn choose(request: DiscRequest<'_>) -> Result<Option<(PathBuf, Game)>> {
    let problem = match request {
        DiscRequest::Connect(title) => {
            while let Some(path) = title.pick_disc() {
                match open_game(&path) {
                    Ok(game) if game.destination() == title => return Ok(Some((path, game))),
                    Ok(other) => show_error(&format!(
                        "Found {}. Select the disc for {} or cancel.",
                        other.destination().name(),
                        title.name()
                    )),
                    Err(error) => show_error(&error),
                }
            }
            return Ok(None);
        }
        DiscRequest::Any(problem) => problem,
    };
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
            Some(error) => format!("{error}\n\nChoose a different Gaisen or Japanese Tenchu 2 CUE, Japanese Kurenai ISO or Return from Darkness ISO or XISO. Cancelling keeps your saved paths."),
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
                title = "Disc unsupported or damaged — select a Gaisen or Japanese Tenchu 2 CUE, Japanese Kurenai ISO or Xbox ISO or XISO";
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
fn choose(request: DiscRequest<'_>) -> Result<Option<(PathBuf, Game)>> {
    let detail = match request {
        DiscRequest::Any(error) => error.unwrap_or("No usable game disc"),
        DiscRequest::Connect(title) => title.name(),
    };
    Err(format!(
        "{detail}. Import a disc from the Android launcher before starting the game"
    ))
}
#[cfg(target_os = "android")]
pub fn show_error(error: &str) {
    crate::android::show_error(error);
}
