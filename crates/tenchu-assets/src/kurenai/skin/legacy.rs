use super::{Assets, Geometry, Skin, at, packets, textures};
use crate::{ReadAt, Result, darkness, pixels::Image, slice, u32_le};

impl<S: ReadAt> Assets<S> {
    pub fn weapon_skin(&self, kind: u16) -> Result<Option<Skin>> {
        let index = self
            .weapons()?
            .get(usize::from(kind))
            .ok_or_else(|| format!("Invalid Kurenai weapon kind {kind}"))?
            .model;
        self.legacy_skin(
            77,
            index
                .try_into()
                .map_err(|_| "Invalid Kurenai weapon model")?,
        )
    }

    /// TgKP packs for weapons (77), general objects (78) and scene props (79).
    pub fn legacy_skin(&self, slot: u16, index: u16) -> Result<Option<Skin>> {
        let Some(data) = self.character_file(slot, 0)? else {
            return Ok(None);
        };
        legacy(&data, slot, index)
    }

    /// Scene props use either the stage's SSP directory or the episode's
    /// separate ARC/CMDL.BIN archive. The model IDs are sparse in both.
    pub fn prop_skin(&self, episode: u8, model: u32, stage: bool) -> Result<Option<Skin>> {
        let index = u16::try_from(model).map_err(|_| "Invalid Kurenai prop model")?;
        self.read_props(episode, stage, |data| legacy(data, 0x800, index))
    }

    /// All models in one TgKP directory bind the same TEXx table.
    pub fn legacy_textures(&self, slot: u16) -> Result<Option<Vec<Image>>> {
        self.character_file(slot, 0)?
            .as_deref()
            .map(legacy_pages)
            .transpose()
    }

    pub fn prop_textures(&self, episode: u8, stage: bool) -> Result<Option<Vec<Image>>> {
        self.read_props(episode, stage, |data| legacy_pages(data).map(Some))
    }

    fn read_props<T>(
        &self,
        episode: u8,
        stage: bool,
        read: impl FnOnce(&[u8]) -> Result<Option<T>>,
    ) -> Result<Option<T>> {
        if stage {
            let ssp = darkness::read(
                &self.disc,
                &self.stage_material_path(episode)?,
                4 * 1024 * 1024,
            )?;
            let offset = u32_le(&ssp, 8)?;
            if offset == u32::MAX {
                return Ok(None);
            }
            let size = u32_le(&ssp, 12)? as usize;
            let directory = slice(at(&ssp, 128)?, offset as usize, size)?;
            read(directory)
        } else {
            if episode >= 18 {
                return Ok(None);
            }
            let row = 0x2b9510 + usize::from(episode) * 8;
            let size = self.pointer(row + 4)?;
            if size == 0 {
                return Ok(None);
            }
            let file = self.disc.find("ARC/CMDL.BIN")?;
            let data = self
                .disc
                .file(&file)
                .read(self.pointer(row)? as u64, size)?;
            read(&data)
        }
    }
}

fn legacy_pages(data: &[u8]) -> Result<Vec<Image>> {
    if slice(data, 0, 4)? != b"TgKP" {
        return Err("Invalid Kurenai legacy texture archive".into());
    }
    let table = u32_le(data, 4)?;
    if table == u32::MAX {
        return Ok(Vec::new());
    }
    textures::decode(at(data, table)?, None).map(|t| t.0)
}

fn legacy_model(data: &[u8], slot: u16, index: u16) -> Result<Option<&[u8]>> {
    if slice(data, 0, 4)? != b"TgKP" {
        return Err(format!("Invalid Kurenai legacy archive {slot}"));
    }
    // The count excludes holes. Stop at the last present model, before
    // the first model header or alignment padding can look like a row.
    let mut remaining = u32_le(data, 8)?;
    let mut offset = u32::MAX;
    for id in 0..=index {
        if remaining == 0 {
            return Ok(None);
        }
        offset = u32_le(data, 16 + 4 * usize::from(id))?;
        if offset != u32::MAX {
            remaining -= 1;
        }
    }
    if offset == u32::MAX {
        return Ok(None);
    }
    let model = at(data, offset)?;
    if slice(model, 0, 4)? != b"KMDv" {
        return Err("Invalid Kurenai legacy model".into());
    }
    Ok(Some(model))
}

impl<S: ReadAt> Assets<S> {
    pub(crate) fn legacy_bounds(&self, slot: u16, index: u16) -> Result<[[f32; 3]; 2]> {
        let data = self
            .character_file(slot, 0)?
            .ok_or("Missing Kurenai legacy archive")?;
        let model = legacy_model(&data, slot, index)?.ok_or("Missing Kurenai legacy model")?;
        bounds(model)
    }
}

pub(in crate::kurenai) fn item_loop_bounds(data: &[u8], index: u16) -> Result<[[f32; 3]; 2]> {
    let model = legacy_model(data, 78, index)?.ok_or("Missing Kurenai loop model")?;
    bounds(model)
}

fn bounds(model: &[u8]) -> Result<[[f32; 3]; 2]> {
    use crate::kurenai::vector;
    Ok([vector(model, 32)?, vector(model, 16)?])
}

fn legacy(data: &[u8], slot: u16, index: u16) -> Result<Option<Skin>> {
    let Some(model) = legacy_model(data, slot, index)? else {
        return Ok(None);
    };
    let textures = legacy_pages(data)?;
    let slots = textures.len();
    if slots == 0 {
        return Err("Missing Kurenai legacy model textures".into());
    }
    let group = at(model, u32_le(model, 60)?)?;
    let table = at(model, u32_le(group, 4)?)?;
    let count = u32_le(table, 0)? as usize;
    let mut mesh = Vec::new();
    for i in 0..count {
        let offset = u32_le(table, 4 + 4 * i)?;
        if offset != u32::MAX {
            packets::legacy(at(model, offset)?, slots, &mut mesh)?;
        }
    }
    // LegacyModelData.unknown8 is not a packet limit. The SSP for episodes
    // 19/20 has a 300 entry here but submits all 1,200 triangles.
    Ok(Some(Skin {
        resource: slot,
        textures,
        texture_slots: slots,
        geometry: Geometry::Object {
            index,
            flags: model[4],
            bounds: bounds(model)?,
            mesh,
        },
    }))
}
