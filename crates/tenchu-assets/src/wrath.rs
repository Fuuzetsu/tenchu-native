use crate::{ReadAt, Result, disc::Disc, slice, u32_le};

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
            "Wrath of Heaven resource exceeds its limit: {path}"
        ));
    }
    disc.file(&entry).read(0, entry.size as usize)
}

pub fn executable(disc: &Disc<impl ReadAt>) -> Result<Vec<u8>> {
    let data = read(disc, "SLUS_203.97", 8 * 1024 * 1024)?;
    if slice(&data, 0, 5)? != b"\x7fELF\x01" || u32_le(&data, 24)? != 0x100008 {
        return Err("Connect the USA Wrath of Heaven PS2 disc (SLUS-20397)".into());
    }
    Ok(data)
}

pub(crate) fn float(data: &[u8], at: usize) -> Result<f32> {
    let value = f32::from_bits(u32_le(data, at)?);
    if !value.is_finite() || value.abs() > 10_000_000.0 {
        return Err("Invalid Wrath of Heaven coordinate".into());
    }
    Ok(value)
}

pub(crate) fn address(data: &[u8], address: usize, size: usize) -> Result<&[u8]> {
    slice(
        data,
        address
            .checked_sub(0x0fff80)
            .ok_or("Invalid WoH executable address")?,
        size,
    )
}
