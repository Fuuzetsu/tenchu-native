use super::{Assets, Start, collision::Group};
use crate::{
    ReadAt, Result,
    darkness::{self, collision::Area, float},
    disc::Entry,
    i16_le, slice, u16_le, u32_le,
};

pub struct Stage {
    pub episode: u8,
    pub start: Start,
    pub background: String,
    pub initial: Vec<BackgroundBlock>,
    pub ground: Vec<GroundBank>,
    /// Only eight official entries, but Item_GetGroundPosition passes an unmasked byte.
    pub attributes: [u8; 256],
    pub foot_sounds: [[u16; 13]; 8],
    pub events: Vec<Area>,
    pub object_visibility: [u32; 32],
    pub pitfalls: Vec<super::Pitfall>,
    pub crawl: Vec<super::CrawlRegion>,
    pub groups: Vec<Group>,
}

impl Stage {
    pub fn object_visible(&self, viewer: [f32; 3], position: [f32; 3]) -> bool {
        let block = |p| self.events.first().map_or(0, |grid| grid.lookup(p));
        self.object_visibility
            .get(usize::from(block(viewer)))
            .is_some_and(|mask| mask & 1u32.wrapping_shl(u32::from(block(position))) != 0)
    }
}

pub fn stage_number(episode: u8) -> Option<u8> {
    Some(match episode {
        0..=2 => 0,
        3..=14 => (episode - 1) / 2,
        15..=17 => 7,
        20 => 8,
        21 | 23 | 24 | 35 => 21,
        22 | 33 | 34 => 20,
        25 => 22,
        26 | 27 | 36 => 23,
        28 | 37 => 24,
        29 | 38 => 25,
        30 | 31 | 39 => 26,
        32 => 50,
        99 => 19,
        _ => return None,
    })
}

#[derive(Debug)]
pub struct BackgroundBlock {
    pub bank: u8,
    pub block: u16,
    pub file: u8,
    pub offset: u32,
    pub bytes: u32,
}

pub struct GroundBank {
    pub origin: [f32; 2],
    pub dimensions: [usize; 2],
    pub spacing: f32,
    indices: Vec<u16>,
    heights: Vec<f32>,
    attributes: Vec<u8>,
}

impl GroundBank {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if slice(data, 0, 4)? != b"THIT" || u16_le(data, 4)? != 1 {
            return Err("Invalid Kurenai ground header".into());
        }
        let dimensions = [u16_le(data, 6)?, u16_le(data, 8)?].map(usize::from);
        let spacing = float(data, 24)?;
        if dimensions.iter().any(|&n| !(1..=2048).contains(&n))
            || !(1.0..=1024.0).contains(&spacing)
        {
            return Err("Invalid Kurenai ground grid".into());
        }
        let count = (dimensions[0] + 1) * (dimensions[1] + 1);
        let indices = slice(data, u32_le(data, 48)? as usize, count * 2)?
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect::<Vec<_>>();
        let attributes = slice(data, u32_le(data, 52)? as usize, count)?.to_vec();
        let len = usize::from(*indices.iter().max().unwrap()) + 1;
        let values = slice(data, u32_le(data, 56)? as usize, len * 4)?;
        let heights = (0..len)
            .map(|i| float(values, i * 4))
            .collect::<Result<_>>()?;
        Ok(Self {
            origin: [float(data, 28)?, float(data, 36)?],
            dimensions,
            spacing,
            indices,
            heights,
            attributes,
        })
    }

    pub fn vertex(&self, x: usize, z: usize) -> Option<(f32, i8)> {
        let [width, depth] = self.dimensions;
        if x > width || z > depth {
            return None;
        }
        let i = z * (width + 1) + x;
        Some((
            self.heights[usize::from(self.indices[i])],
            self.attributes[i] as i8,
        ))
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn stage(&self, episode: u8) -> Result<Stage> {
        // BackCtrlInitSet selects separate story, boss and extra tables.
        let (table, procedures, index) = match episode {
            0..=20 => (0x344c80, 0x344d30, episode),
            21..=31 => (0x344d00, 0x344db0, episode - 21),
            32..=39 => (0x344ce0, 0x344d90, episode - 32),
            _ => return Err(format!("Invalid Kurenai episode {episode}")),
        };
        let init = self.pointer(table + usize::from(index) * 4)?;
        if init == 0 {
            return Err(format!("No stage for Kurenai episode {episode}"));
        }
        let background = self.path(init)?;
        let entry = self.disc.find(&background)?;
        let initial = self.initial_blocks(&entry, self.pointer(init + 8)?)?;
        let material = darkness::read(&self.disc, &self.path(init + 4)?, 4 * 1024 * 1024)?;
        let events = event_blocks(&material)?;
        let visibility = self.table(self.pointer(init + 48)?, 128)?;
        let mut object_visibility = [0; 32];
        for (i, mask) in object_visibility.iter_mut().enumerate() {
            *mask = u32_le(visibility, i * 4)?;
        }
        let collision = self.disc.find(&self.path(init + 24)?)?;
        let count = self.pointer(init + 28)?;
        if !(1..=4).contains(&count) {
            return Err("Invalid Kurenai ground bank count".into());
        }
        let rows = self.table(self.pointer(init + 32)?, count * 12)?;
        let mut ground = Vec::with_capacity(count);
        for row in rows.chunks_exact(12) {
            let offset = u32_le(row, 0)?;
            let bytes = u32_le(row, 4)?;
            if bytes > u32_le(row, 8)? || bytes > 4 * 1024 * 1024 {
                return Err("Invalid Kurenai ground bank size".into());
            }
            let data = self
                .disc
                .file(&collision)
                .read(u64::from(offset), bytes as usize)?;
            ground.push(GroundBank::parse(&data)?);
        }
        let offset = 4 * super::episode_index(episode)?;
        let attributes = self
            .table(self.pointer(0x34bf50 + offset)?, 256)?
            .try_into()
            .unwrap();
        let mut foot_sounds = [[0; 13]; 8];
        let sounds = self.table(self.pointer(0x34bea0 + offset)?, 208)?;
        for (i, sound) in foot_sounds.iter_mut().flatten().enumerate() {
            *sound = u16_le(sounds, i * 2)?;
        }
        let procedures = self.pointer(procedures + usize::from(index) * 4)?;
        Ok(Stage {
            attributes,
            foot_sounds,
            episode,
            start: self.start(episode)?,
            background,
            initial,
            ground,
            events,
            object_visibility,
            pitfalls: self.pitfalls(init, procedures)?,
            crawl: self.crawl_regions(procedures)?,
            // Slot 19 has a background row but no gameGetStageNumber mapping.
            groups: match stage_number(episode) {
                Some(stage) => self.collision(stage)?,
                None => Vec::new(),
            },
        })
    }

    fn initial_blocks(&self, entry: &Entry, mut at: usize) -> Result<Vec<BackgroundBlock>> {
        let header = self.disc.file(entry).read(0, 2048)?;
        let mut blocks = Vec::new();
        loop {
            let row = self.table(at, 16)?;
            let kind = i16_le(row, 0)?;
            if kind < 0 {
                break;
            }
            let bank = u16_le(row, 2)?;
            let file = u32_le(row, 4)?;
            if kind != 1 || bank >= 8 || file >= 24 || blocks.len() >= 24 {
                return Err("Invalid initial Kurenai background block".into());
            }
            let index = 72 + file as usize * 8;
            let offset = u32_le(&header, index)?;
            let bytes = u32_le(&header, index + 4)?;
            if bytes == 0 || offset.checked_add(bytes).is_none_or(|end| end > entry.size) {
                return Err(format!("Background file {file} outside {}", entry.name));
            }
            blocks.push(BackgroundBlock {
                bank: bank as u8,
                block: u16_le(row, 8)?,
                file: file as u8,
                offset,
                bytes,
            });
            at += 16;
        }
        Ok(blocks)
    }
}

fn event_blocks(material: &[u8]) -> Result<Vec<Area>> {
    let offset = u32_le(material, 0x58)?;
    if offset == u32::MAX {
        return Ok(Vec::new());
    }
    let payload = material.get(0x80..).ok_or("Missing stage materials")?;
    let directory = payload
        .get(offset as usize..)
        .ok_or("Invalid Kurenai event directory")?;
    let count = u32_le(directory, 4)? as usize;
    if count > 8 {
        return Err("Excessive Kurenai event grids".into());
    }
    (0..count)
        .map(|i| {
            let at = u32_le(directory, 16 + i * 4)? as usize;
            let data = directory.get(at..).ok_or("Invalid Kurenai event grid")?;
            // The inclusive lower and right boundaries may read into the next grid.
            Area::parse_grid(data.to_vec(), true)
        })
        .collect()
}
