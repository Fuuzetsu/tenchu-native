use crate::storage::{self, UserFile};
use std::path::{Path, PathBuf};
use tenchu_assets::{
    Result,
    tenchu1::{Edition, Resources},
};

pub fn path(edition: Edition) -> Option<PathBuf> {
    let bytes = storage::read(&UserFile::Tenchu1(edition).path().ok()?).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn patrol_disc(
    edition: Edition,
) -> Result<tenchu_assets::disc::Disc<crate::source::DiscSource>> {
    path(edition)
        .ok_or_else(|| format!("Connect {} to play these patrols", edition.name()))
        .and_then(|path| crate::source::open_disc(&path))
}

pub fn connect(path: &Path) -> Result<Edition> {
    let path = path.canonicalize().map_err(|e| e.to_string())?;
    let disc = crate::source::open_disc(&path)?;
    let resources = Resources::open(&disc)?;
    resources.hud()?;
    if resources.edition == Edition::Demo {
        resources.demo_bodies()?;
    }
    let previous = self::path(resources.edition);
    storage::atomic_write(
        &UserFile::Tenchu1(resources.edition).path()?,
        &serde_json::to_vec(&path).map_err(|e| e.to_string())?,
    )?;
    if let Some(old) = previous.filter(|old| *old != path) {
        crate::disc_storage::discard_previous(&old);
    }
    Ok(resources.edition)
}

pub fn hud(style: super::HudArt) -> Option<tenchu_assets::tenchu1::Hud> {
    let editions: &[_] = match style {
        super::HudArt::Gaisen => return None,
        super::HudArt::StealthAssassins => {
            &[Edition::StealthAssassinsUs, Edition::StealthAssassinsEurope]
        }
        super::HudArt::Rittai => &[Edition::Rittai],
    };
    editions
        .iter()
        .find_map(|&edition| resource(edition, |res| res.hud()))
}

pub(crate) fn resource<T>(
    edition: Edition,
    read: impl FnOnce(&Resources<'_, crate::source::DiscSource>) -> Result<T>,
) -> Option<T> {
    let path = path(edition)?;
    let load = || {
        let disc = crate::source::open_disc(&path)?;
        let resources = Resources::open(&disc)?;
        if resources.edition != edition {
            return Err("Resource disc edition changed".into());
        }
        read(&resources)
    };
    load()
        .map_err(|e| eprintln!("{}: {e}", edition.name()))
        .ok()
}

pub(crate) fn patrol_sources() -> Vec<Edition> {
    use Edition::*;
    let connected =
        |edition: &Edition| crate::tenchu1::discs::path(*edition).is_some_and(|p| p.exists());
    [StealthAssassinsUs, StealthAssassinsEurope]
        .into_iter()
        .find(connected)
        .into_iter()
        .chain(Some(Rittai).filter(connected))
        .collect()
}
