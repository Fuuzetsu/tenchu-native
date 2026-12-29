//! SSP effect records have a directory relative to the lights section.
//! Block visibility selects a whole group, including repeated emitters.
use super::{Assets, vector};
use crate::{ReadAt, Result, kurenai::stage_number, slice, u32_le};

#[derive(Debug)]
pub struct EffectGroup {
    pub block: u8,
    pub kind: u16,
    pub flags: u8,
    pub positions: Vec<[f32; 3]>,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn stage_effects(&self, episode: u8, lights: &[u8]) -> Result<Vec<EffectGroup>> {
        let offset = u32_le(lights, 8)?;
        if offset == u32::MAX {
            return Ok(Vec::new());
        }
        let directory = lights
            .get(offset as usize..)
            .ok_or("Invalid Kurenai stage effect directory")?;
        let count = u32_le(directory, 4)?;
        if count > 32 {
            return Err(format!("Invalid Kurenai effect group count {count}"));
        }
        let stage = stage_number(episode).ok_or("Missing Kurenai effect stage")?;
        let table = self.pointer(0x344e60 + usize::from(stage) * 4)?;
        let types = self.object(table, 4)?;
        let mut groups = Vec::with_capacity(count as usize);
        for entry in slice(directory, 8, count as usize * 8)?.chunks_exact(8) {
            let block = entry[1];
            if block >= 32 {
                return Err(format!("Invalid Kurenai effect block {block}"));
            }
            let kind = match entry[2] {
                0 => 1,
                1 => 4,
                2 => 9,
                id => {
                    let ty = types
                        .clone()
                        .nth(usize::from(id - 3))
                        .ok_or("Missing Kurenai stage effect type")?;
                    u16::try_from(u32_le(ty, 0)?)
                        .map_err(|_| "Invalid Kurenai stage effect type")?
                }
            };
            let data = slice(
                directory,
                u32_le(entry, 4)? as usize,
                usize::from(entry[0]) * 16,
            )?;
            groups.push(EffectGroup {
                block,
                kind,
                flags: entry[3],
                positions: data
                    .chunks_exact(16)
                    .map(|p| vector(p, 0))
                    .collect::<Result<_>>()?,
            });
        }
        Ok(groups)
    }
}
