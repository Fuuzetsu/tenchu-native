//! Model loads requested by map events, including full-area warp destinations.
use super::{Assets, BackgroundBlock, Stage, Start, stage_number};
use crate::{ReadAt, Result, darkness::float, i16_le, u16_le, u32_le};

#[derive(Default)]
pub struct Plan {
    pub first: u8,
    pub last: u8,
    pub dynamic: Vec<BackgroundBlock>,
    pub completion: Vec<[u8; 2]>,
    pub routes: Vec<Route>,
    pub stage03_gate: Vec<BackgroundBlock>,
}

pub struct Route {
    pub blocks: Vec<BackgroundBlock>,
    pub minimum_height: f32,
    pub directions: u32,
    pub warp: Start,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn load_blocks(
        &self,
        header: &[u8],
        size: u32,
        at: usize,
    ) -> Result<Vec<BackgroundBlock>> {
        let mut blocks = Vec::new();
        if at == 0 {
            return Ok(blocks);
        }
        for row in self.object(at, 16)? {
            let kind = i16_le(row, 0)?;
            if kind < 0 {
                break;
            }
            let bank = u16_le(row, 2)?;
            let file = u32_le(row, 4)?;
            if kind != 1 || bank >= 8 || file >= 24 {
                return Err("Invalid Kurenai stage load".into());
            }
            let index = 72 + file as usize * 8;
            let offset = u32_le(header, index)?;
            let bytes = u32_le(header, index + 4)?;
            if bytes == 0 || offset.checked_add(bytes).is_none_or(|end| end > size) {
                return Err(format!("Kurenai background file {file} outside archive"));
            }
            let evict = u32_le(row, 12)? as usize;
            let mut evictions = 0;
            if evict != 0 {
                for model in self.object(evict, 1)? {
                    match model[0] {
                        255 => break,
                        n @ 0..24 => evictions |= 1 << n,
                        n => return Err(format!("Invalid Kurenai background eviction {n}")),
                    }
                }
            }
            blocks.push(BackgroundBlock {
                bank: bank as u8,
                block: u16_le(row, 8)?,
                file: file as u8,
                evictions,
                offset,
                bytes,
            });
        }
        Ok(blocks)
    }

    pub fn streaming(&self, stage: &Stage) -> Result<Plan> {
        let init = self.stage_init(stage.episode)?;
        let entry = self.disc.find(&stage.background)?;
        let header = self.disc.file(&entry).read(0, 2048)?;
        let blocks = |at| self.load_blocks(&header, entry.size, at);
        let mut plan = Plan {
            first: self.table(init + 16, 1)?[0],
            last: self.table(init + 17, 1)?[0],
            ..Plan::default()
        };
        // Boss arenas retain a story map's block pointer but explicitly
        // disable those events. The corresponding files do not exist there.
        if plan.first != 0xff {
            plan.dynamic = blocks(self.pointer(init + 12)?)?;
        }
        let completion = self.pointer(init + 20)?;
        if completion != 0 {
            plan.completion = self.object(completion, 2)?.map(|b| [b[0], b[1]]).collect();
        }
        let (loads, warps) = match stage_number(stage.episode) {
            Some(0) => (0x3450b0, 0x3450f0),
            Some(1) => (0x3479d0, 0x347a00),
            Some(2) => (0x3543f0, 0x354410),
            Some(3) => {
                plan.stage03_gate = blocks(0x3456a0)?;
                (0x3456c0, 0x345740)
            }
            Some(5) => (0x355520, 0x355530),
            Some(6) => (0x355770, 0x355780),
            Some(7) => (0x354be0, 0x354ca0),
            Some(50) => (0x375c90, 0x375cf0),
            _ => return Ok(plan),
        };
        let loads = self.object(loads, 12)?;
        let warps = self.object(warps, 16)?;
        if loads.len() != warps.len() {
            return Err("Inconsistent Kurenai full-load tables".into());
        }
        for (row, warp) in loads.zip(warps) {
            let blocks = blocks(u32_le(row, 0)? as usize)?;
            if blocks.is_empty() {
                return Err("Empty Kurenai full load".into());
            }
            plan.routes.push(Route {
                blocks,
                minimum_height: float(row, 4)?,
                directions: u32_le(row, 8)?,
                warp: Start {
                    position: [float(warp, 0)?, float(warp, 4)?, float(warp, 8)?],
                    yaw: float(warp, 12)?,
                },
            });
        }
        Ok(plan)
    }
}
