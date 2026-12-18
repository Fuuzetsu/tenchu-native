//! Cutscene directories, per-language resource sizes and spatial triggers
//! in the Return from Darkness executable.
use super::{data_offset, float};
use crate::{Result, slice, text, u16_le, u32_le};

pub struct Scene {
    pub flags: u32,
    pub name: String,
    pub bytes: [u32; 6],
}

pub struct Scenes {
    pub directory: u16,
    pub files: Vec<Scene>,
}

impl Scenes {
    fn read(data: &[u8], address: u32) -> Result<Self> {
        let at = data_offset(address)?;
        let count = match address {
            // The unused Ayame and Tesshu entries for stage 16 report five
            // clips but point to Rikimaru's four-entry list.
            0x476448 | 0x4767e8 => 4,
            _ => usize::from(u16_le(data, at)?),
        };
        if count > 127 {
            return Err("Invalid RFD scene count".into());
        }
        let directory = u16_le(data, at + 2)?;
        let mut files = Vec::with_capacity(count);
        if count > 0 {
            let pointers = data_offset(u32_le(data, at + 4)?)?;
            for i in 0..count {
                let file = data_offset(u32_le(data, pointers + i * 4)?)?;
                let name = text(slice(data, file + 4, 8)?)?;
                if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    return Err("Invalid RFD scene name".into());
                }
                let mut bytes = [0; 6];
                for (i, size) in bytes.iter_mut().enumerate() {
                    *size = u32_le(data, file + 12 + 4 * i)?;
                }
                files.push(Scene {
                    flags: u32_le(data, file)?,
                    name,
                    bytes,
                });
            }
        }
        Ok(Self { directory, files })
    }
}

#[derive(Clone, Copy, Default)]
pub struct Captions {
    pub offset: u32,
    pub bytes: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds {
    pub low: [f32; 3],
    pub high: [f32; 3],
}

impl Bounds {
    pub(super) fn read(data: &[u8], address: u32) -> Result<Self> {
        let at = data_offset(address)?;
        let mut record = [0.; 6];
        for (i, v) in record.iter_mut().enumerate() {
            *v = float(data, at + 4 * i)?;
        }
        Ok(Self::from_record(record))
    }

    pub fn from_record([x0, x1, y1, y0, z1, z0]: [f32; 6]) -> Self {
        Self {
            low: [x0, y0, z0],
            high: [x1, y1, z1],
        }
    }

    pub fn contains(&self, p: [f32; 3]) -> bool {
        (0..3).all(|i| p[i] >= self.low[i] && p[i] <= self.high[i])
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Door {
    pub axis: u32,
    pub max_x: f32,
    pub min_z: f32,
    pub min_x: f32,
    pub max_z: f32,
    pub margin: f32,
}

impl Door {
    fn read(data: &[u8], address: u32) -> Result<Self> {
        let at = data_offset(address)?;
        Ok(Self {
            axis: u32_le(data, at)?,
            max_x: float(data, at + 4)?,
            min_z: float(data, at + 8)?,
            min_x: float(data, at + 12)?,
            max_z: float(data, at + 16)?,
            margin: float(data, at + 20)?,
        })
    }
}

#[derive(Default)]
pub struct Triggers {
    pub stage3: Bounds,
    pub stage6: [Bounds; 2],
    pub estate: Door,
    pub bonus: Door,
}

pub struct Events {
    pub triggers: Triggers,
    lists: Vec<Scenes>,
    captions: Vec<[[Captions; 3]; 17]>,
}

impl Events {
    pub fn read(data: &[u8]) -> Result<Self> {
        let mut lists = Vec::new();
        for base in [0x475d50, 0x4763c8, 0x476768] {
            for stage in 0..31 {
                lists.push(Scenes::read(data, base + stage * 8)?);
            }
        }
        for address in [
            0x475bdc, 0x475c10, 0x475d28, 0x475d44, 0x4762a8, 0x4762dc, 0x476384, 0x4763bc,
        ] {
            lists.push(Scenes::read(data, address)?);
        }
        let mut captions = Vec::new();
        let languages = data_offset(0x4755f8)?;
        for language in 0..7 {
            let table = data_offset(u32_le(data, languages + 4 * language)?)?;
            let mut rows = [[Captions::default(); 3]; 17];
            for (i, entry) in rows.iter_mut().flatten().enumerate() {
                entry.offset = u32_le(data, table + 8 * i)?;
                entry.bytes = u32_le(data, table + 8 * i + 4)?;
            }
            captions.push(rows);
        }
        Ok(Self {
            lists,
            captions,
            triggers: Triggers {
                stage3: Bounds::read(data, 0x4b8978)?,
                stage6: [Bounds::read(data, 0x4bd1d4)?, Bounds::read(data, 0x4bd1ec)?],
                estate: Door::read(data, 0x4b5c70 + 4 * 24)?,
                bonus: Door::read(data, 0x4bf488)?,
            },
        })
    }

    /// Route-dependent lists exist only for stages 8 and 9. None selects
    /// the default directory, also used by the death check on both routes.
    pub fn scenes(&self, stage: usize, layout: usize, route: Option<u8>) -> Result<&Scenes> {
        if stage >= 31 || layout >= 3 {
            return Err("Invalid RFD scene selection".into());
        }
        let index = match (stage, layout, route) {
            (8 | 9, 0 | 1, Some(value)) => {
                93 + 4 * layout + 2 * (stage - 8) + usize::from(value != 1)
            }
            _ => 31 * layout + stage,
        };
        Ok(&self.lists[index])
    }

    pub fn captions(&self, language: usize, row: usize, layout: usize) -> Result<Captions> {
        self.captions
            .get(language)
            .and_then(|rows| rows.get(row))
            .and_then(|actors| actors.get(layout))
            .copied()
            .ok_or_else(|| "Invalid RFD caption selection".into())
    }
}
