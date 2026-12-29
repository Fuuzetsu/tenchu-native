//! Stage crawl corridors. The procedure table can select a different map
//! from the episode's collision stage, notably in episode 25.
use super::{Assets, Stage};
use crate::{ReadAt, Result, darkness::float, u32_le};

#[derive(Debug, Clone, Copy)]
pub struct CrawlRegion {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub direction: u8,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn crawl_regions(&self, procedures: usize) -> Result<Vec<CrawlRegion>> {
        let (table, count) = match self.pointer(procedures + 28)? {
            0 => return Ok(Vec::new()),
            0x17a6e0 => (0x3451e0, 4),
            0x17b840 => (0x345900, 4),
            0x2334f0 => (0x355e60, 2),
            0x231010 => (0x354df0, 11),
            0x285270 => (0x375db0, 2),
            _ => return Err("Unknown Kurenai crawl procedure".into()),
        };
        self.table(table, 28 * count)?
            .chunks_exact(28)
            .map(|r| {
                let min = [float(r, 0)?, float(r, 12)?, float(r, 20)?];
                let max = [float(r, 4)?, float(r, 8)?, float(r, 16)?];
                let direction = u32_le(r, 24)?;
                if !(3..=6).contains(&direction) || (0..3).any(|i| min[i] > max[i]) {
                    return Err("Invalid Kurenai crawl region".into());
                }
                Ok(CrawlRegion {
                    min,
                    max,
                    direction: direction as u8,
                })
            })
            .collect()
    }
}

impl Stage {
    /// StgHofukuCheck snaps the probe even when the player is outside
    /// the narrower entrance bounds. The unsnapped player selects the result.
    pub fn crawl_region(&self, probe: &mut [f32; 3], player: [f32; 3], judgment: i16) -> u8 {
        let Some(grid) = self.events.get(1) else {
            return 0;
        };
        let block = grid.raw(*probe);
        match (self.episode, block) {
            (0..=2, 30 | 90..=93)
            | (7 | 8 | 25, 12 | 13 | 30 | 86 | 87)
            | (9 | 10 | 32, 30)
            | (15..=17, 30 | 81 | 83..=87) => return 1,
            (2, 31 | 32) if judgment == 2 => return 0,
            (16 | 17, 35 | 36) => return 0,
            (0..=2 | 9 | 10 | 32, 31 | 32) | (7 | 8 | 25, 31..=34) | (15..=17, 31..=41) => (),
            _ => return 0,
        }
        let Some(region) = self.crawl.get((block - 31) as usize) else {
            return 0;
        };
        let min = region.min;
        let max = region.max;
        if region.direction <= 4 {
            probe[2] = max[2] + (min[2] - max[2]) / 2.0;
        } else {
            probe[0] = min[0] + (max[0] - min[0]) / 2.0;
        }
        if (0..3).all(|i| min[i] <= player[i] && player[i] <= max[i]) {
            region.direction
        } else {
            1
        }
    }
}
