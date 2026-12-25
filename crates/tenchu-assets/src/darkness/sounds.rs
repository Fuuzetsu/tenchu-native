use super::archive::Archive;
use crate::{ReadAt, Result, audio::stream::Clip, disc::Disc};
use std::collections::BTreeSet;

mod catalog;
pub use catalog::Catalog;
mod pcm;
pub mod places;
mod ps2;
pub use pcm::Sample;

pub fn bank_count(xbox: bool) -> usize {
    if xbox { BANKS.len() } else { 17 }
}

const BANKS: [(&str, &str); 19] = [
    ("Shared effects", "common"),
    ("Rikimaru", "playrikimaru"),
    ("Ayame", "playayame"),
    ("Tesshu", "playtetusyu"),
    ("Bose", "playbose"),
    ("Dog", "playdog"),
    ("Hamada", "playhama"),
    ("Jinnai", "playjinnai"),
    ("Kagura", "playkagura"),
    ("Karakuri", "playkarakuri"),
    ("Kunoichi", "playkuno"),
    ("Kyonin", "playkyonin"),
    ("Mifuyu", "playmifuyu"),
    ("Mrd", "playmrd"),
    ("Nasu", "playnasu"),
    ("Onikage", "playonikage"),
    ("Tajima", "playtajima"),
    ("Tatsumaru", "playtatumaru"),
    ("Yuge", "playyuge"),
];

pub fn label(bank: usize, xbox: bool) -> String {
    if xbox || bank < 4 {
        BANKS.get(bank).map_or("Unknown bank", |b| b.0).to_owned()
    } else {
        format!("Character voice bank {bank:02}")
    }
}

pub fn load(disc: &Disc<impl ReadAt>, bank: usize, japanese: bool) -> Result<Vec<Clip>> {
    if !disc.is_xbox() {
        return ps2::load(disc, bank, japanese);
    }
    let (_, name) = BANKS.get(bank).ok_or("Missing RFD voice bank")?;
    let (archive, folder) = if bank != 0 && japanese {
        ("MEDIA/S.CON", "japan")
    } else {
        ("MEDIA/E.CON", "english")
    };
    let files = Archive::open(disc, archive)?;
    let prefix = files.read(disc, &format!("{folder}/{name}.mlp"))?;
    let stream = files.read(disc, &format!("{folder}/{name}.mls"))?;
    decode(&prefix, &stream)
}

/// Read selected effects from another stage without replacing the loaded
/// stage's sounds. The EXT file uses one-based stage-local cue numbers.
pub struct StageEffect {
    pub id: u16,
    pub rate: u32,
    pub pcm: Vec<u8>,
}

/// Resolve only the requested cues, in the active voice language. Prefer
/// the Versus bank for shared effects. Some campaign actors split their
/// recordings across several stages, so a single donor is not sufficient.
pub fn stage_effects(
    disc: &Disc<impl ReadAt>,
    catalog: &Catalog,
    japanese: bool,
    mut missing: BTreeSet<u16>,
) -> Result<Vec<StageEffect>> {
    missing.retain(|id| (3001..4000).contains(id));
    if missing.is_empty() {
        return Ok(Vec::new());
    }
    let (archive, folder) = if japanese {
        ("MEDIA/S.CON", "japan")
    } else {
        ("MEDIA/E.CON", "english")
    };
    let files = Archive::open(disc, archive)?;
    let versus = catalog.stage(0, 10, 0)?;
    let mut effects = Vec::new();
    for name in std::iter::once(versus).chain(
        catalog
            .stages
            .iter()
            .map(String::as_str)
            .filter(|&n| n != versus),
    ) {
        let base = format!("{folder}/{}", name.to_ascii_lowercase());
        let Ok(ext) = files.find(&format!("{base}.ext")) else {
            continue;
        };
        let mapping = files.prefix(disc, ext, ext.size as usize)?;
        let selected: Vec<_> = missing
            .iter()
            .filter_map(|&id| {
                let offset = usize::from(id - 3001) * 2;
                let bytes = mapping.get(offset..offset + 2)?;
                let cue = u16::from_le_bytes([bytes[0], bytes[1]]) % 1000;
                Some((id, usize::from(cue.checked_sub(1)?)))
            })
            .collect();
        if selected.is_empty() {
            continue;
        }
        let resident = files.read(disc, &format!("{base}.mlp"))?;
        let tail = files.find(&format!("{base}.mls"))?;
        let samples = Sample::bank(&resident, tail.size as usize)?;
        let end = selected
            .iter()
            .filter_map(|&(_, i)| samples.get(i))
            .map(|s| s.stream.end)
            .max()
            .unwrap_or(0);
        let stream = files.prefix(disc, tail, end)?;
        for (id, index) in selected {
            if let Some(sample) = samples.get(index) {
                let mut pcm = resident[sample.resident.clone()].to_vec();
                pcm.extend_from_slice(&stream[sample.stream.clone()]);
                effects.push(StageEffect {
                    id,
                    rate: sample.rate,
                    pcm,
                });
                missing.remove(&id);
            }
        }
        if missing.is_empty() {
            break;
        }
    }
    Ok(effects)
}

fn decode(prefix: &[u8], stream: &[u8]) -> Result<Vec<Clip>> {
    let samples = Sample::bank(prefix, stream.len())?;
    if samples.len() > 128 {
        return Err("Invalid RFD sound count".into());
    }
    samples
        .into_iter()
        .map(|sample| {
            if sample.bytes() > 1_000_000 {
                return Err("Invalid RFD recording length".into());
            }
            sample.clip(prefix, stream)
        })
        .collect()
}
