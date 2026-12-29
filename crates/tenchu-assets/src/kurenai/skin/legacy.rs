use super::{Assets, Geometry, Skin, at, packets, textures};
use crate::{ReadAt, Result, slice, u32_le};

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
        if slice(&data, 0, 4)? != b"TgKP" {
            return Err(format!("Invalid Kurenai legacy archive {slot}"));
        }
        // The count excludes holes. Stop at the last present model, before
        // the first model header or alignment padding can look like a row.
        let mut remaining = u32_le(&data, 8)?;
        let mut offset = u32::MAX;
        for id in 0..=index {
            if remaining == 0 {
                return Ok(None);
            }
            offset = u32_le(&data, 16 + 4 * usize::from(id))?;
            if offset != u32::MAX {
                remaining -= 1;
            }
        }
        if offset == u32::MAX {
            return Ok(None);
        }
        let model = at(&data, offset)?;
        if slice(model, 0, 4)? != b"KMDv" {
            return Err("Invalid Kurenai legacy model".into());
        }
        let (textures, slots) = textures::decode(at(&data, u32_le(&data, 4)?)?, 1)?;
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
        let mesh = super::check_triangles(mesh, u32_le(model, 8)?)?;
        Ok(Some(Skin {
            resource: slot,
            textures,
            texture_slots: slots,
            geometry: Geometry::Object { index, mesh },
        }))
    }
}
