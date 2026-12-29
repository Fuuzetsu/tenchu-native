use super::at;
use crate::{Result, darkness::texture, pixels::Image, slice, u16_le, u32_le};

pub(super) fn decode(table: &[u8], character: Option<u16>) -> Result<(Vec<Image>, usize)> {
    if slice(table, 0, 4)? != b"TEXx" {
        return Err("Invalid Kurenai model texture table".into());
    }
    let flags = u32_le(table, 4)?;
    let slots = (flags & 31) as usize;
    if !(1..=16).contains(&slots) {
        return Err("Invalid Kurenai model texture count".into());
    }
    // k2tex2GsAuto uploads consecutive CLUTs independently of the count
    // prepared by k2texAlphaSetNum. Episodes 16/17 select slot 12's second CLUT.
    let (palettes, prepared) = match character {
        Some(12) => (2, 1),
        Some(23 | 26 | 40 | 42 | 61) => (3, 3),
        _ => (1, 1),
    };
    let mut textures = Vec::with_capacity(slots * palettes);
    for bank in 0..palettes {
        for i in 0..slots {
            let row = at(table, u32_le(table, 8 + i * 4)?)?;
            let size = u32_le(row, 12)? as usize;
            let palette = u32_le(row, 8)? as usize;
            if palette.checked_add(1024) != Some(size) || u16_le(row, 26)? != 5 {
                return Err("Unsupported Kurenai model texture layout".into());
            }
            // Uploads read neighboring CLUTs past K2Tx.size. Slot 61 has only
            // two distinct tables on disk but still issues three uploads.
            let mut data = slice(row, 0, size)?.to_vec();
            let colors = &mut data[palette..];
            colors.copy_from_slice(slice(row, palette + bank * 1024, 1024)?);
            if flags & 0x40000000 == 0 && (bank == 0 || size == 0x10480 && bank < prepared) {
                for color in colors.chunks_exact_mut(4) {
                    if color[..3] == [0; 3] {
                        color[3] = 0;
                    }
                }
            }
            textures.push(texture::ps2(&data)?);
        }
    }
    Ok((textures, slots))
}
