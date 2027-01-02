use super::Edition;
use crate::{storage::UserFile, visuals::pack::Pack};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
};

struct Connected {
    path: PathBuf,
    models: Arc<Pack>,
    movesets: Vec<super::movesets::Style>,
}
static CONNECTED: OnceLock<Mutex<Option<Connected>>> = OnceLock::new();

fn cache() -> &'static Mutex<Option<Connected>> {
    CONNECTED.get_or_init(Mutex::default)
}
use tenchu_assets::Result;

pub fn clear_cache() {
    if let Ok(mut cached) = cache().lock() {
        *cached = None;
    }
}

impl Edition {
    fn preference(self) -> Result<PathBuf> {
        match self {
            Self::Xbox => UserFile::Darkness,
            Self::Ps2 => UserFile::Wrath,
        }
        .path()
    }

    pub(super) fn remembered(self) -> Option<PathBuf> {
        let bytes = crate::storage::read(&self.preference().ok()?).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}

fn selection() -> Result<PathBuf> {
    Ok(UserFile::Darkness
        .path()?
        .with_file_name("resource-edition.txt"))
}

pub fn active() -> Option<(Edition, PathBuf)> {
    for (edition, key) in [
        (Edition::Xbox, "TENCHU_RFD_DISC"),
        (Edition::Ps2, "TENCHU_WOH_DISC"),
    ] {
        if let Some(path) = std::env::var_os(key) {
            return Some((edition, path.into()));
        }
    }
    let preference = selection()
        .ok()
        .and_then(|file| crate::storage::read(&file).ok());
    let mut editions = [Edition::Xbox, Edition::Ps2];
    if preference.as_deref() == Some(b"woh") {
        editions.reverse();
    }
    editions.into_iter().find_map(|edition| {
        let path = edition.remembered()?;
        path.exists().then_some((edition, path))
    })
}

pub fn known_discs() -> Vec<(Edition, PathBuf)> {
    let active = active();
    [Edition::Xbox, Edition::Ps2]
        .into_iter()
        .filter_map(|edition| {
            if let Some((current, path)) = &active
                && *current == edition
            {
                return Some((edition, path.clone()));
            }
            let key = match edition {
                Edition::Xbox => "TENCHU_RFD_DISC",
                Edition::Ps2 => "TENCHU_WOH_DISC",
            };
            let path = std::env::var_os(key)
                .map(PathBuf::from)
                .or_else(|| edition.remembered())?;
            path.exists().then_some((edition, path))
        })
        .collect()
}

pub fn path() -> Option<PathBuf> {
    active().map(|(_, path)| path)
}

pub fn connect(path: &Path) -> Result<usize> {
    let disc = crate::source::open_disc(path)?;
    let pack = super::models::load(&disc)?;
    let movesets = super::movesets::load(&disc)?;
    let edition = Edition::of(&disc);
    let previous = edition.remembered();
    crate::storage::atomic_write(
        &edition.preference()?,
        &serde_json::to_vec(path).map_err(|e| e.to_string())?,
    )?;
    crate::storage::atomic_write(&selection()?, edition.prefix().as_bytes())?;
    if let Some(old) = previous.filter(|p| p != path) {
        crate::disc_storage::discard_previous(&old);
    }
    let count = pack.player_models.len();
    *cache()
        .lock()
        .map_err(|_| "Resource model cache unavailable")? = Some(Connected {
        path: path.to_owned(),
        models: Arc::new(pack),
        movesets,
    });
    Ok(count)
}

pub fn connected_models() -> Result<Arc<Pack>> {
    let path = path().ok_or("Connect the T3 disc for this model")?;
    let mut cached = cache()
        .lock()
        .map_err(|_| "Resource model cache unavailable")?;
    if cached.as_ref().is_none_or(|c| c.path != path) {
        *cached = Some(load(path)?);
    }
    Ok(cached.as_ref().unwrap().models.clone())
}

pub fn include_models(pack: &mut Pack) -> Result<()> {
    if path().is_none() {
        return Ok(());
    }
    for (edition, disc) in known_discs() {
        if Some(&disc) != path().as_ref() {
            match crate::source::open_disc(&disc).and_then(|d| super::models::load(&d)) {
                Ok(other) => include_pack(pack, &other),
                Err(error) => eprintln!("{} models unavailable: {error}", edition.name()),
            }
        }
    }
    include_pack(pack, connected_models()?.as_ref());
    Ok(())
}

fn include_pack(pack: &mut Pack, source: &Pack) {
    pack.textures.extend(
        source
            .textures
            .iter()
            .map(|(id, value)| (id.clone(), value.clone())),
    );
    pack.images.extend(
        source
            .images
            .iter()
            .map(|(id, value)| (id.clone(), value.clone())),
    );
    pack.materials.extend(
        source
            .materials
            .iter()
            .map(|(id, value)| (id.clone(), value.clone())),
    );
    pack.models.extend(
        source
            .models
            .iter()
            .map(|(id, value)| (id.clone(), value.clone())),
    );
    pack.skins.extend(
        source
            .skins
            .iter()
            .map(|(id, value)| (id.clone(), value.clone())),
    );
    pack.player_models.extend(
        source
            .player_models
            .iter()
            .map(|(id, value)| (id.clone(), value.clone())),
    );
}

fn load(path: PathBuf) -> Result<Connected> {
    let disc = crate::source::open_disc(&path)?;
    Ok(Connected {
        models: Arc::new(super::models::load(&disc)?),
        movesets: super::movesets::load(&disc)?,
        path,
    })
}

pub fn include_movesets(library: &mut crate::visuals::appearance::library::Library) -> Result<()> {
    use super::movesets;
    use crate::startup::Destination;
    if let Some(path) = path() {
        for (edition, other) in known_discs() {
            if other != path {
                match crate::source::open_disc(&other)
                    .and_then(|disc| movesets::load(&disc))
                    .and_then(|styles| movesets::include(library, &styles))
                {
                    Ok(()) => {}
                    Err(e) => eprintln!("{} styles unavailable: {e}", edition.name()),
                }
            }
        }
        let mut cached = cache().lock().map_err(|_| "Resource cache unavailable")?;
        if cached.as_ref().is_none_or(|c| c.path != path) {
            *cached = Some(load(path)?);
        }
        movesets::include(library, &cached.as_ref().unwrap().movesets)?;
    }
    for game in [Destination::Kurenai, Destination::Taizen] {
        if let Err(e) = movesets::portable::include_styles(library, game) {
            eprintln!("Combat styles unavailable: {e}");
        }
    }
    Ok(())
}
