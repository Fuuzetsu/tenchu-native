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

fn remembered() -> Option<PathBuf> {
    let bytes = crate::storage::read(&UserFile::Darkness.path().ok()?).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn path() -> Option<PathBuf> {
    std::env::var_os("TENCHU_RFD_DISC")
        .map(PathBuf::from)
        .or_else(remembered)
}

pub fn connect(path: &Path) -> Result<usize> {
    let disc = crate::source::open_disc(path)?;
    let pack = super::models::load(&disc)?;
    let movesets = super::movesets::load(&disc)?;
    let previous = remembered();
    crate::storage::atomic_write(
        &UserFile::Darkness.path()?,
        &serde_json::to_vec(path).map_err(|e| e.to_string())?,
    )?;
    if let Some(old) = previous.filter(|p| p != path) {
        crate::disc_storage::discard_previous(&old);
    }
    let count = pack.player_models.len();
    *cache()
        .lock()
        .map_err(|_| "Return from Darkness model cache unavailable")? = Some(Connected {
        path: path.to_owned(),
        models: Arc::new(pack),
        movesets,
    });
    Ok(count)
}

pub fn include_models(pack: &mut Pack) -> Result<()> {
    let Some(path) = path() else { return Ok(()) };
    let mut cached = cache()
        .lock()
        .map_err(|_| "Return from Darkness model cache unavailable")?;
    if cached.as_ref().is_none_or(|c| c.path != path) {
        *cached = Some(load(path)?);
    }
    let source = &cached.as_ref().unwrap().models;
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
    Ok(())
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
    let Some(path) = path() else { return Ok(()) };
    let mut cached = cache()
        .lock()
        .map_err(|_| "Return from Darkness cache unavailable")?;
    if cached.as_ref().is_none_or(|c| c.path != path) {
        *cached = Some(load(path)?);
    }
    super::movesets::include(library, &cached.as_ref().unwrap().movesets)
}
