use crate::{ReadAt, Result, disc::Disc, slice, u32_le};

pub const EXECUTABLE: &str = "e7a2909056a56f38f857d9abb23724a10ae377b7dc39de3522ecac9e8915faef";

pub mod ambient;
pub mod animals;
pub mod archive;
pub mod areas;
pub mod blood;
pub mod camera;
pub mod characters;
pub mod collision;
pub mod events;
pub mod expressions;
pub mod hud;
pub mod items;
pub mod lava;
pub mod layout;
pub mod lighting;
pub mod map;
pub mod motions;
pub mod movies;
pub mod music;
pub mod night;
pub mod objectives;
pub mod ordnance;
pub mod rain;
pub mod scene;
pub mod sky;
pub mod snow;
pub mod sounds;
pub mod splash;
pub mod stages;
pub mod terrain;
pub mod texture;

pub fn read(disc: &Disc<impl ReadAt>, path: &str, limit: usize) -> Result<Vec<u8>> {
    let entry = disc.find(path)?;
    if entry.size as usize > limit {
        return Err(format!("Disc resource exceeds its limit: {path}"));
    }
    disc.file(&entry).read(0, entry.size as usize)
}

pub fn executable(disc: &Disc<impl ReadAt>) -> Result<Vec<u8>> {
    if !disc.is_xbox() {
        let data = read(disc, "SLUS_203.97", 8 * 1024 * 1024)?;
        if slice(&data, 0, 5)? != b"\x7fELF\x01" || u32_le(&data, 24)? != 0x100008 {
            return Err("Connect the USA Wrath of Heaven PS2 disc (SLUS-20397)".into());
        }
        return Ok(data);
    }
    let data = read(disc, "DEFAULT.XBE", 8 * 1024 * 1024)?;
    if slice(&data, 0, 4)? != b"XBEH" || data.len() != 0x502000 {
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

pub fn supports(disc: &Disc<impl ReadAt>) -> bool {
    disc.is_xbox() || disc.find("SLUS_203.97").is_ok()
}

pub(crate) fn xbox_address(data: &[u8], address: usize, size: usize) -> Result<&[u8]> {
    let base = u32_le(data, 0x104)? as usize;
    let count = u32_le(data, 0x11c)? as usize;
    let table = (u32_le(data, 0x120)? as usize)
        .checked_sub(base)
        .ok_or("Invalid XBE section table")?;
    if count > 64 {
        return Err("Excessive XBE sections".into());
    }
    for row in slice(data, table, count * 56)?.chunks_exact(56) {
        let start = u32_le(row, 4)? as usize;
        let length = u32_le(row, 16)? as usize;
        if let Some(offset) = address.checked_sub(start)
            && offset.checked_add(size).is_some_and(|end| end <= length)
        {
            return slice(data, u32_le(row, 12)? as usize + offset, size);
        }
    }
    Err("Stage table outside XBE sections".into())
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

fn positions<const N: usize>(exe: &[u8], address: u32) -> Result<[[f32; 4]; N]> {
    let mut output = [[0.; 4]; N];
    let base = data_offset(address)?;
    for (i, value) in output.iter_mut().flatten().enumerate() {
        *value = float(exe, base + 4 * i)?;
    }
    Ok(output)
}

pub(crate) fn float(data: &[u8], at: usize) -> Result<f32> {
    let value = f32::from_bits(u32_le(data, at)?);
    if !value.is_finite() || value.abs() > 10_000_000.0 {
        return Err("Invalid model coordinate".into());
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
