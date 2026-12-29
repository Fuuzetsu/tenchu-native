use super::{
    Assets, Cloth, Geometry, Mesh, Parameters, ShapeCommand, Skin, at, initial_parts, packets,
    textures,
};
use crate::{
    ReadAt, Result,
    kurenai::motion::{BONES, Rig},
    slice, u32_le,
};

pub struct Character {
    pub shadow: Option<super::Shadow>,
    pub levels: [Option<Level>; 4],
    pub detail: [Option<Mesh>; 2],
    pub optional: [Option<Mesh>; 8],
    pub attachments: [Option<Attachment>; 4],
    pub cloth: Option<Cloth>,
    pub shapes: [[[Option<Mesh>; 9]; 4]; 2],
    pub scripts: [Vec<Vec<ShapeCommand>>; 2],
}

pub struct Level {
    pub rig: Box<Rig>,
    pub mesh: Mesh,
}

pub struct Attachment {
    pub parent: usize,
    pub parameters: Parameters,
    pub level: Level,
}

impl Character {
    pub fn level(&self, lod: usize) -> Option<&Level> {
        let order = [[0, 1, 2, 3], [1, 2, 0, 3], [2, 3, 1, 0], [3, 2, 1, 0]];
        order
            .get(lod)?
            .iter()
            .find_map(|&i| self.levels[i].as_ref())
    }

    pub fn shape(&self, lod: usize, channel: usize, index: usize) -> Option<&Mesh> {
        // _shapeGetAddressSkin always selects the near array for channels
        // 2 and 3. The mapping pass overwrites their missing-near fallback.
        let row = if channel >= 2 {
            0
        } else if self.levels.get(lod)?.is_none() {
            1usize.checked_sub(lod)?
        } else {
            lod
        };
        let shapes = self.shapes.get(row)?.get(channel)?;
        shapes
            .get(index)
            .and_then(Option::as_ref)
            .or(shapes[0].as_ref())
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn skin(&self, slot: u16) -> Result<Option<Skin>> {
        let Some(data) = self.character_file(slot, 0)? else {
            return Ok(None);
        };
        match slice(&data, 0, 4)? {
            b"TgKP" => return Ok(None),
            b"TgMD" => (),
            _ => return Err(format!("Invalid Kurenai character file {slot}")),
        }
        let parts = initial_parts(&data)?;
        let palettes = if matches!(slot, 23 | 26 | 40 | 42 | 61) {
            3
        } else {
            1
        };
        let (textures, slots) = textures::decode(at(&data, u32_le(&data, 0x148)?)?, palettes)?;
        let entry = |word: usize| -> Result<Option<&[u8]>> {
            let offset = u32_le(&data, word * 4)?;
            if offset == u32::MAX {
                Ok(None)
            } else {
                at(&data, offset).map(Some)
            }
        };
        let level = |row: &[u8]| -> Result<Level> {
            let mut rig = Box::new(Rig::parse(row)?);
            rig.parts = parts;
            Ok(Level {
                rig,
                mesh: packets::skin(row, false, slots)?,
            })
        };
        let mut levels = std::array::from_fn(|_| None);
        for (i, value) in levels.iter_mut().enumerate() {
            *value = entry(1 + i)?.map(level).transpose()?;
        }
        if levels.iter().all(Option::is_none) {
            // Slot 80 contains only replacement texture pages.
            return Ok(None);
        }
        let mesh = |word, shape| {
            entry(word)?
                .map(|row| packets::skin(row, shape, slots))
                .transpose()
        };
        let mut detail = std::array::from_fn(|_| None);
        for (i, value) in detail.iter_mut().enumerate() {
            *value = mesh(5 + i, false)?;
        }
        let mut optional = std::array::from_fn(|_| None);
        for (i, value) in optional.iter_mut().enumerate() {
            *value = mesh(84 + i, false)?;
        }
        let mut attachments = std::array::from_fn(|_| None);
        for (i, item) in attachments.iter_mut().enumerate() {
            if let Some(row) = entry(93 + 2 * i)? {
                let parent = u32_le(&data, (92 + 2 * i) * 4)? as usize;
                if parent >= BONES {
                    return Err("Invalid Kurenai attachment parent".into());
                }
                *item = Some(Attachment {
                    parent,
                    parameters: self.attachment_parameters(slot, i)?,
                    level: level(row)?,
                });
            }
        }
        let mut character = Box::new(Character {
            shadow: entry(7)?.map(super::Shadow::parse).transpose()?,
            levels,
            detail,
            optional,
            attachments,
            cloth: entry(9)?.map(|row| Cloth::parse(row, slots)).transpose()?,
            shapes: Default::default(),
            scripts: [self.shape_scripts(0x2b9660)?, self.shape_scripts(0x2b96a0)?],
        });
        for (lod, channels) in character.shapes.iter_mut().enumerate() {
            for (channel, shapes) in channels.iter_mut().enumerate() {
                let count = if channel < 2 {
                    9
                } else if lod == 0 {
                    7
                } else {
                    2
                };
                for (i, value) in shapes[..count].iter_mut().enumerate() {
                    *value = mesh(10 + 36 * lod + 9 * channel + i, true)?;
                }
                // shapeDataMixSkin walks both packets with the source stride.
                if let Some(first) = shapes.iter().flatten().next() {
                    for other in shapes.iter().flatten().skip(1) {
                        if first.len() != other.len()
                            || first.iter().zip(other).any(|(a, b)| {
                                a.points.len() != b.points.len()
                                    || a.corners.len() != b.corners.len()
                            })
                        {
                            return Err("Mismatched Kurenai shape packet layout".into());
                        }
                    }
                }
            }
        }
        Ok(Some(Skin {
            resource: slot,
            textures,
            texture_slots: slots,
            geometry: Geometry::Character(character),
        }))
    }
}
