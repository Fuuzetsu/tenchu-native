//! Pitfall checks and continue positions use different event indices on map 06.
use super::{Assets, Stage, Start};
use crate::{ReadAt, Result, darkness::float};

#[derive(Clone, Copy, Debug)]
pub struct Pitfall {
    pub block: i8,
    pub limit: f32,
    pub rebirth: Start,
    pub rebirth_limit: f32,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn pitfalls(&self, init: usize, procedures: usize) -> Result<Vec<Pitfall>> {
        let count = match self.pointer(procedures + 24)? {
            0 => return Ok(Vec::new()),
            0x2305a0 => 4,
            0x233450 => 2,
            0x2328f0 => 10,
            _ => return Err("Unknown Kurenai pitfall procedure".into()),
        };
        let table = self.pointer(init + 52)?;
        let record = |block: i8| {
            let at = table
                .checked_add_signed((isize::from(block) - 50) * 48)
                .ok_or("Invalid Kurenai pitfall table")?;
            self.table(at, 48)
        };
        let mut regions = Vec::new();
        let mut add = |block, check| -> Result<()> {
            let row = record(block)?;
            regions.push(Pitfall {
                block,
                limit: float(record(check)?, 32)?,
                rebirth: Start {
                    position: [float(row, 0)?, float(row, 4)?, float(row, 8)?],
                    yaw: float(row, 20)?,
                },
                rebirth_limit: float(row, 32)?,
            });
            Ok(())
        };
        for block in 50..50 + count {
            add(block, block)?;
        }
        // GetHellJudgStage06 remaps these. BasicStageGetRebirthPos
        // still indexes relative to the actual event, outside the array.
        if count == 10 {
            for (block, check) in [(6, 50), (100, 52), (105, 56)] {
                add(block, check)?;
            }
        }
        Ok(regions)
    }
}

impl Stage {
    pub fn pitfall(&self, position: [f32; 3]) -> Option<&Pitfall> {
        let block = self.events.get(1)?.raw(position);
        self.pitfalls.iter().find(|p| p.block == block)
    }
}
