use super::archive::Archive;
use crate::{ReadAt, Result, audio::stream::Clip, disc::Disc};

mod catalog;
pub use catalog::Catalog;
mod pcm;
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
            let frames = prefix[sample.resident]
                .chunks_exact(2)
                .chain(stream[sample.stream].chunks_exact(2))
                .map(|v| [i16::from_le_bytes([v[0], v[1]]); 2])
                .collect();
            Ok(Clip {
                rate: sample.rate,
                frames,
            })
        })
        .collect()
}
