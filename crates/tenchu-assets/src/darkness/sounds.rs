use super::archive::Archive;
use crate::{ReadAt, Result, audio::stream::Clip, disc::Disc};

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

pub fn stage_effects(
    disc: &Disc<impl ReadAt>,
    name: &str,
    japanese: bool,
    ids: &[u16],
) -> Result<Vec<StageEffect>> {
    let (archive, folder) = if japanese {
        ("MEDIA/S.CON", "japan")
    } else {
        ("MEDIA/E.CON", "english")
    };
    let files = Archive::open(disc, archive)?;
    let base = format!("{folder}/{}", name.to_ascii_lowercase());
    let mapping = files.read(disc, &format!("{base}.ext"))?;
    let resident = files.read(disc, &format!("{base}.mlp"))?;
    let tail = files.find(&format!("{base}.mls"))?;
    let samples = Sample::bank(&resident, tail.size as usize)?;
    let mut selected = Vec::new();
    let mut end = 0;
    for &id in ids {
        let offset = usize::from(id.checked_sub(3001).ok_or("Invalid RFD stage cue")?) * 2;
        let index = mapping
            .get(offset..offset + 2)
            .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]) % 1000)
            .and_then(|n| n.checked_sub(1));
        if let Some(sample) = index.and_then(|i| samples.get(usize::from(i))) {
            end = end.max(sample.stream.end);
            selected.push((id, sample));
        }
    }
    let stream = files.prefix(disc, tail, end)?;
    Ok(selected
        .into_iter()
        .map(|(id, sample)| {
            let mut pcm = resident[sample.resident.clone()].to_vec();
            pcm.extend_from_slice(&stream[sample.stream.clone()]);
            StageEffect {
                id,
                rate: sample.rate,
                pcm,
            }
        })
        .collect())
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
