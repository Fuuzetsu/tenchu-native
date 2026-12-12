use super::archive::Archive;
use crate::{ReadAt, Result, audio::stream::Clip, disc::Disc, slice, u32_le};

mod ps2;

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
    let count = u32_le(prefix, 0)? as usize;
    if !(1..=128).contains(&count) {
        return Err("Invalid RFD sound count".into());
    }
    slice(prefix, 4, count * 36)?
        .chunks_exact(36)
        .map(|row| {
            let rate = u32_le(row, 16)?;
            if u32_le(row, 12)? != 0x10001
                || u32_le(row, 24)? != 0x100002
                || !(8000..=48000).contains(&rate)
            {
                return Err("Unsupported RFD sound format".into());
            }
            let len = u32_le(row, 32)? as usize;
            if len == 0 || len > 500000 {
                return Err("Invalid RFD recording length".into());
            }
            // MLP holds the initial audio of each sample. The MLS file streams the tail.
            let start = slice(prefix, u32_le(row, 0)? as usize, u32_le(row, 4)? as usize)?;
            let rest = slice(
                stream,
                u32_le(row, 8)? as usize,
                (len * 2)
                    .checked_sub(start.len())
                    .ok_or("Invalid RFD sound prefix")?,
            )?;
            let frames = start
                .chunks_exact(2)
                .chain(rest.chunks_exact(2))
                .map(|v| [i16::from_le_bytes([v[0], v[1]]); 2])
                .collect();
            Ok(Clip { rate, frames })
        })
        .collect()
}
