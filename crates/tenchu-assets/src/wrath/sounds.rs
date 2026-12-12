use crate::{
    ReadAt, Result,
    audio::{adpcm::Sample, stream::Clip},
    disc::Disc,
    slice, u16_le, u32_le,
};

pub fn load(disc: &Disc<impl ReadAt>, bank: usize, japanese: bool) -> Result<Vec<Clip>> {
    let executable = super::executable(disc)?;
    if bank == 0 {
        return decode(&super::read(disc, "SOUND/SE_CM.KVB", 4 * 1024 * 1024)?);
    }
    let index = bank
        .checked_sub(1)
        .filter(|&i| i < 16)
        .ok_or("Missing WoH voice bank")?;
    let base = if japanese { 0x461f40 } else { 0x462c30 };
    let count = u16_le(super::address(&executable, base + index * 2, 2)?, 0)?;
    let at = u32_le(super::address(&executable, base + 0x20 + index * 4, 4)?, 0)?;
    let size = u32_le(super::address(&executable, base + 0x60 + index * 4, 4)?, 0)?;
    let file = disc.find(if japanese {
        "SOUND/PLAYERS.SJ1"
    } else {
        "SOUND/PLAYERS.SE1"
    })?;
    if size > 4 * 1024 * 1024 || at.checked_add(size).is_none_or(|end| end > file.size) {
        return Err("WoH voice bank exceeds its archive".into());
    }
    let data = disc.file(&file).read(u64::from(at), size as usize)?;
    if u32_le(&data, 0)? != u32::from(count) {
        return Err("WoH voice count differs from the source table".into());
    }
    decode(&data)
}

pub fn decode(data: &[u8]) -> Result<Vec<Clip>> {
    let count = u32_le(data, 0)? as usize;
    if count == 0 || count > 2047 {
        return Err("Invalid WoH sound count".into());
    }
    let start = ((count + 1) * 4).div_ceil(2048) * 2048;
    slice(data, 0, start)?;
    (0..count)
        .map(|index| {
            let offset = u32_le(data, 4 + index * 4)? as usize;
            let end = if index + 1 < count {
                u32_le(data, 8 + index * 4)? as usize
            } else {
                data.len() - start
            };
            if offset >= end || !offset.is_multiple_of(16) || !end.is_multiple_of(16) {
                return Err("Invalid WoH sound extent".into());
            }
            let source = slice(
                data,
                start
                    .checked_add(offset)
                    .ok_or("WoH sound offset overflow")?,
                end - offset,
            )?;
            if !source.chunks_exact(16).any(|block| block[1] & 1 != 0) {
                return Err("Unterminated WoH ADPCM sample".into());
            }
            let sample = Sample::decode(source)?;
            Ok(Clip {
                rate: 48000 * 0x3ad / 4096,
                frames: sample.frames.into_iter().map(|v| [v; 2]).collect(),
            })
        })
        .collect()
}

pub fn label(bank: usize) -> String {
    match bank {
        0 => "Shared effects".into(),
        1 => "Rikimaru".into(),
        2 => "Ayame".into(),
        3 => "Tesshu".into(),
        _ => format!("Character voice bank {bank:02}"),
    }
}
