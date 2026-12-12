use crate::{ReadAt, Result, disc::Disc, slice, u32_le};

mod archive;
pub mod characters;
pub mod collision;
pub mod motions;
pub mod music;
pub mod scene;
pub mod sounds;
pub mod stages;
pub mod terrain;
pub mod texture;

pub fn read(disc: &Disc<impl ReadAt>, path: &str, limit: usize) -> Result<Vec<u8>> {
    let entry = disc.find(path)?;
    if entry.size as usize > limit {
        return Err(format!(
            "Return from Darkness resource exceeds its limit: {path}"
        ));
    }
    disc.file(&entry).read(0, entry.size as usize)
}

pub fn executable(disc: &Disc<impl ReadAt>) -> Result<Vec<u8>> {
    let data = read(disc, "DEFAULT.XBE", 8 * 1024 * 1024)?;
    if !disc.is_xbox() || slice(&data, 0, 4)? != b"XBEH" || data.len() != 0x502000 {
        return Err("Connect the retail Return from Darkness Xbox game partition".into());
    }
    let certificate = u32_le(&data, 0x118)?
        .checked_sub(u32_le(&data, 0x104)?)
        .ok_or("Invalid XBE certificate")? as usize;
    if u32_le(slice(&data, certificate, 12)?, 8)? != 0x41560026
        || slice(&data, 0x4bfa40, 4)? != [0, 2, 2, 0]
    {
        return Err("Unsupported Return from Darkness disc edition".into());
    }
    Ok(data)
}

pub(crate) fn float(data: &[u8], at: usize) -> Result<f32> {
    let value = f32::from_bits(u32_le(data, at)?);
    if !value.is_finite() || value.abs() > 10_000_000.0 {
        return Err("Invalid Return from Darkness coordinate".into());
    }
    Ok(value)
}

// Virtual addresses in this build's .data section start at 0x434ba0.
pub(crate) fn data_offset(address: u32) -> Result<usize> {
    if !(0x434ba0..0x500ef8).contains(&address) {
        return Err("Invalid RFD data address".into());
    }
    Ok(address as usize - 0xfba0)
}
