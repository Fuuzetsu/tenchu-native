//! Result scene directories share the game's stage numbering. The stage
//! subscript can cross a row, including in the two Xbox bonus missions.
use super::*;

pub struct Results {
    pub paths: [String; 6],
    pub groups: Vec<[u32; 2]>,
    pub master: [[[u32; 4]; 3]; 7],
    pub monzen: [[[[u32; 4]; 6]; 3]; 6],
    pub labels: [SpriteLayout; 17],
    pub ranks: [[SpriteLayout; 5]; 2],
    pub verdict: SpriteLayout,
    pub tesshu: [SpriteLayout; 3],
    pub stage: [SpriteLayout; 16],
    pub grand_master: SpriteLayout,
    pub sequence: [[i16; 5]; 16],
    pub rewards: [SpriteLayout; 13],
    pub money: [SpriteLayout; 15],
    pub awards: [SpriteLayout; 120],
    pub cues: [[i16; 2]; 9],
}

fn entry(exe: &[u8], at: usize) -> Result<[u32; 4]> {
    Ok([
        u32_le(exe, at)?,
        u32_le(exe, at + 4)?,
        u32_le(exe, at + 8)?,
        u32_le(exe, at + 12)?,
    ])
}

impl Results {
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        let mut paths: [String; 6] = Default::default();
        for (i, path) in paths.iter_mut().enumerate() {
            let offset = u32_le(exe, data_offset(0x4db468)? + 4 * i)?;
            let bytes = super::super::xbox_address(exe, offset as usize, 32)?;
            let end = bytes
                .iter()
                .position(|v| *v == 0)
                .ok_or("Unterminated RFD result path")?;
            *path = std::str::from_utf8(&bytes[..end])
                .map_err(|_| "Invalid RFD result path")?
                .to_owned();
        }
        let mut groups = Vec::new();
        for i in 0..(6 * 3 - 1) * 13 + 31 {
            let at = data_offset(0x4db480)? + i * 8;
            groups.push([u32_le(exe, at)?, u32_le(exe, at + 4)?]);
        }
        let mut master = [[[0; 4]; 3]; 7];
        for (i, page) in master.iter_mut().flatten().enumerate() {
            *page = entry(exe, data_offset(0x4ea730)? + (14 * i + 11) * 16)?;
        }
        let mut monzen = [[[[0; 4]; 6]; 3]; 6];
        for (i, pages) in monzen.iter_mut().flatten().enumerate() {
            for (j, page) in pages.iter_mut().enumerate() {
                *page = entry(exe, data_offset(0x4eb990)? + (12 * i + 6 + j) * 16)?;
            }
        }
        let mut sequence = [[0; 5]; 16];
        for (i, v) in sequence.iter_mut().flatten().enumerate() {
            *v = i16_le(exe, data_offset(0x4ecd20)? + i * 2)?;
        }
        let mut cues = [[0; 2]; 9];
        for (i, cue) in cues.iter_mut().enumerate() {
            let at = data_offset(0x4ed228)? + i * 8;
            *cue = [i16_le(exe, at)?, i16_le(exe, at + 2)?];
        }
        Ok(Self {
            paths,
            groups,
            master,
            monzen,
            sequence,
            cues,
            labels: layouts(exe, 0x4ec9c0)?,
            ranks: [layouts(exe, 0x4ecbe0)?, layouts(exe, 0x4ecc80)?],
            tesshu: layouts(exe, 0x4ec730)?,
            stage: layouts(exe, 0x4ec790)?,
            grand_master: layouts::<1>(exe, 0x4ec990)?[0],
            verdict: layouts::<1>(exe, 0x4ec710)?[0],
            rewards: layouts(exe, 0x4ecea8)?,
            money: layouts(exe, 0x4ed048)?,
            awards: layouts(exe, 0x4ed270)?,
        })
    }
}
