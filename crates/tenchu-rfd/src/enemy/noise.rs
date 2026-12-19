//! The four most recent noises share a ring with the enemy master.
use crate::host::Memory;
use bytemuck::bytes_of;
use tenchu_assets::Result;

pub(crate) fn record(
    ram: &mut Memory<'_>,
    stage: u32,
    pal: bool,
    point: u32,
    squared: f32,
) -> Result<()> {
    let i = u32::from(ram.read::<u8>(stage + 0x2d8)?);
    ram.write(stage + 0x2a8 + 2 * i, bytes_of(&1i16))?;
    ram.write(stage + 0x2a0 + 2 * i, bytes_of(&if pal { 4i16 } else { 5 }))?;
    ram.write(stage + 0x280 + 4 * i, bytes_of(&squared))?;
    let p = ram.read::<[f32; 4]>(point)?;
    ram.write(stage + 0x240 + 16 * i, bytes_of(&p))?;
    ram.write(stage + 0x2d8, &[if i >= 3 { 0 } else { i as u8 + 1 }])
}
