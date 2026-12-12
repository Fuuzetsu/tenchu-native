use std::path::{Path, PathBuf};
use tenchu_assets::{Result, tenchu2::Edition};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Discs {
    pub(crate) selected: Option<PathBuf>,
    pub(crate) entries: Vec<(Edition, PathBuf)>,
    #[serde(default)]
    english_cinematics: bool,
}

impl Discs {
    fn save(&self) -> Result<()> {
        crate::storage::atomic_write(
            &crate::storage::UserFile::Tenchu2.path()?,
            &serde_json::to_vec(self).map_err(|e| e.to_string())?,
        )
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        if let Ok(discs) = serde_json::from_slice(bytes) {
            return Ok(discs);
        }
        Ok(Self {
            selected: Some(serde_json::from_slice(bytes).map_err(|e| e.to_string())?),
            ..Self::default()
        })
    }

    pub(crate) fn forget(&mut self, path: &Path) {
        self.entries.retain(|(_, p)| p != path);
        if self.selected.as_deref() == Some(path) {
            self.selected = self.entries.last().map(|(_, p)| p.clone());
        }
    }

    fn read() -> Self {
        let mut discs = crate::storage::UserFile::Tenchu2
            .path()
            .ok()
            .and_then(|p| crate::storage::read(&p).ok())
            .and_then(|bytes| Self::decode(&bytes).ok())
            .unwrap_or_default();
        if discs.entries.is_empty()
            && let Some(path) = discs.selected.take()
        {
            discs.include(path);
        }
        #[cfg(target_os = "android")]
        if let Some(path) = crate::android::data_dir()
            .ok()
            .and_then(|root| std::fs::read_to_string(root.join("tenchu2-path.txt")).ok())
            && !discs
                .entries
                .iter()
                .any(|(_, p)| p == Path::new(path.trim()))
        {
            discs.include(path.trim().into());
        }
        // A moved/missing disc stays remembered, so reconnecting it restores the library.
        discs.entries.truncate(2);
        discs
    }

    fn include(&mut self, path: PathBuf) {
        if !self.entries.iter().any(|(_, p)| *p == path)
            && let Ok(edition) = crate::source::open_disc(&path).and_then(|d| Edition::detect(&d))
        {
            self.entries.retain(|(old, _)| *old != edition);
            self.entries.push((edition, path.clone()));
        }
        self.selected = Some(path);
    }
}

pub fn disc_path() -> Option<PathBuf> {
    Discs::read().selected
}

pub fn known_discs() -> Vec<(Edition, PathBuf)> {
    let mut entries = Discs::read().entries;
    entries.sort_by_key(|(edition, _)| *edition == Edition::Japan);
    entries
}

pub fn open(edition: Edition) -> Option<tenchu_assets::disc::Disc<crate::source::DiscSource>> {
    let (_, path) = known_discs()
        .into_iter()
        .find(|(known, _)| *known == edition)?;
    let disc = crate::source::open_disc(&path).ok()?;
    (Edition::detect(&disc).ok()? == edition).then_some(disc)
}

pub fn english_cinematics() -> bool {
    Discs::read().english_cinematics
}

pub fn set_english_cinematics(enabled: bool) -> Result<()> {
    let mut discs = Discs::read();
    discs.english_cinematics = enabled;
    discs.save()
}

pub fn connect(path: &Path) -> Result<PathBuf> {
    let path = std::fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let disc = crate::source::open_disc(&path)?;
    tenchu_assets::tenchu2::layout::Layout::available(&disc)?;
    if tenchu_assets::tenchu2::level::Level::available(&disc)?.is_empty() {
        return Err("No Tenchu 2 areas found".into());
    }
    remember(&path)?;
    Ok(path)
}

pub fn remember(path: &Path) -> Result<()> {
    let edition = Edition::detect(&crate::source::open_disc(path)?)?;
    let mut discs = Discs::read();
    let previous = discs
        .entries
        .iter()
        .find(|(old, _)| *old == edition)
        .map(|(_, p)| p.clone());
    discs.entries.retain(|(old, _)| *old != edition);
    discs.entries.push((edition, path.into()));
    discs.selected = Some(path.into());
    discs.save()?;
    if let Some(old) = previous.filter(|p| p != path) {
        crate::disc_storage::discard_previous(&old);
    }
    Ok(())
}
