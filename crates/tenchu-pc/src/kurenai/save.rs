//! One Japanese Kurenai card data file per named campaign.
use crate::{
    campaign_saves::{Catalog, Game},
    storage,
};
use chrono::{Datelike, Local, Timelike};
use std::path::PathBuf;
use tenchu_assets::Result;
use tenchu_kurenai::save::Save;

pub struct Storage {
    path: PathBuf,
}

impl Storage {
    pub fn new() -> Result<Self> {
        Ok(Self::at(Catalog::active_path(Game::Kurenai.path()?)?))
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<Option<Save>> {
        match storage::read(&self.path) {
            Ok(bytes) => Save::decode(&bytes)
                .map(Some)
                .map_err(|error| format!("{}: {error}", self.path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("{}: {error}", self.path.display())),
        }
    }

    pub fn auto_save(
        &self,
        save: &mut Save,
        tables: &tenchu_assets::kurenai::save::Tables,
    ) -> Result<bool> {
        if !save.settings.auto_save {
            return Ok(false);
        }
        save.game.check_gallery(tables);
        self.write(save)?;
        Ok(true)
    }

    pub fn write(&self, save: &mut Save) -> Result<()> {
        // Never turn a damaged or unrelated file into a new campaign.
        self.load()?;
        let mut image = save.clone();
        image.game.time = clock(Local::now());
        storage::atomic_write(&self.path, &image.encode())?;
        save.game.time = image.game.time;
        Ok(())
    }
}

fn clock(date: impl Datelike + Timelike) -> [u8; 8] {
    let bcd = |n: u32| ((n / 10) << 4 | (n % 10)) as u8;
    [
        0,
        bcd(date.second()),
        bcd(date.minute()),
        bcd(date.hour()),
        0,
        bcd(date.day()),
        bcd(date.month()),
        bcd(date.year().rem_euclid(100) as u32),
    ]
}

pub(crate) fn summary(bytes: &[u8]) -> Result<Vec<String>> {
    let progress = Save::decode(bytes)?.game;
    let cleared = progress
        .missions
        .iter()
        .filter(|m| m.available == 1)
        .count();
    let mut lines = vec![format!("{cleared} / 18 episodes cleared")];
    for (hero, name) in ["Ayame", "Rin"].into_iter().enumerate() {
        let masters = progress
            .missions
            .iter()
            .filter(|m| m.rank[hero].iter().any(|layout| layout.contains(&4)))
            .count();
        let skills = (progress.characters[hero].unlocks & 0x1fff).count_ones();
        lines.push(format!(
            "{name} · {skills} / 13 abilities · Top rank in {masters} / 18"
        ));
    }
    Ok(lines)
}

#[cfg(test)]
mod tests;
