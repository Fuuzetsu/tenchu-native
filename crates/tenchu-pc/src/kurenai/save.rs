//! One Japanese Kurenai card data file per named campaign.
use crate::{
    campaign_saves::{Catalog, Game},
    storage,
};
use chrono::{Datelike, Local, Timelike};
use std::{cell::RefCell, path::PathBuf};
use tenchu_assets::Result;
use tenchu_kurenai::{
    menu::{CardReply, CardRequest, Menu},
    save::Save,
};

enum Slot {
    File(PathBuf),
    Volatile(RefCell<Option<Box<Save>>>),
}

pub struct Storage {
    slot: Slot,
}

impl Storage {
    pub fn new() -> Result<Self> {
        Ok(Self::at(Catalog::active_path(Game::Kurenai.path()?)?))
    }

    pub fn at(path: PathBuf) -> Self {
        Self {
            slot: Slot::File(path),
        }
    }

    /// An isolated network room starts empty and never samples a local clock.
    pub fn volatile() -> Self {
        Self {
            slot: Slot::Volatile(RefCell::default()),
        }
    }

    fn read_slot(&self) -> std::result::Result<Option<Save>, (CardReply, String)> {
        let path = match &self.slot {
            Slot::File(path) => path,
            Slot::Volatile(slot) => return Ok(slot.borrow().as_deref().cloned()),
        };
        match storage::read(path) {
            Ok(bytes) => Save::decode(&bytes)
                .map(Some)
                .map_err(|error| (CardReply::Damaged, format!("{}: {error}", path.display()))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err((
                CardReply::Unavailable,
                format!("{}: {error}", path.display()),
            )),
        }
    }

    pub fn load(&self) -> Result<Option<Save>> {
        self.read_slot().map_err(|(_, error)| error)
    }

    /// Service the options dialog after Menu::tick. A quick launch or
    /// unavailable campaign has no active slot. Keep the previous profile on
    /// every load failure, and never overwrite a damaged card image.
    pub fn service_card(&self, menu: &mut Menu, save: &mut Save, available: bool) {
        let Some(request) = menu.card_request() else {
            return;
        };
        let reply = if available {
            self.card_operation(request, save)
        } else {
            CardReply::Unavailable
        };
        menu.card_reply(reply);
    }

    fn card_operation(&self, request: CardRequest, save: &mut Save) -> CardReply {
        let profile = match self.read_slot() {
            Ok(profile) => profile,
            Err((reply, _)) => return reply,
        };
        match request {
            CardRequest::Check if profile.is_some() => CardReply::Present,
            CardRequest::Check => CardReply::Empty,
            CardRequest::Load => {
                if let Some(loaded) = profile {
                    *save = loaded;
                    CardReply::Complete
                } else {
                    CardReply::Failed
                }
            }
            CardRequest::Save { overwrite } => {
                if profile.is_some() == overwrite && self.store(save).is_ok() {
                    CardReply::Complete
                } else {
                    CardReply::Failed
                }
            }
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
        self.store(save)
    }

    fn store(&self, save: &mut Save) -> Result<()> {
        match &self.slot {
            Slot::File(path) => {
                let mut image = save.clone();
                image.game.time = clock(Local::now());
                storage::atomic_write(path, &image.encode())?;
                save.game.time = image.game.time;
            }
            Slot::Volatile(slot) => *slot.borrow_mut() = Some(Box::new(save.clone())),
        }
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
