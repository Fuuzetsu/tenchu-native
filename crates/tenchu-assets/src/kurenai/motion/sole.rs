//! Reference skeletons used by motionGetSoleOffset when geometry was not loaded.
use super::{Assets, BONES, ReadAt, Result, Rig, u16_le, u32_le};
use std::collections::BTreeMap;

pub struct SoleReferences {
    defaults: BTreeMap<u16, Rig>,
    resident: [u64; 40],
}

impl<S: ReadAt> Assets<S> {
    pub fn sole_references(&self) -> Result<SoleReferences> {
        let links = self.table(0x2b1fb0, BONES * 4)?;
        let mut defaults = BTreeMap::new();
        for (index, slot) in [0, 5, 23, 26, 27, 34].into_iter().enumerate() {
            // The default tables have 28 rows. motionInitalize consumes the
            // model's 27 joints before duplicating the two hand joints.
            let offsets = self.table(0x2b17d0 + index * 28 * 12, BONES * 12)?;
            defaults.insert(slot, Rig::skeleton(links, offsets)?);
        }
        let mut resident = [0u64; 40];
        // _sceneStageRead uses separate tables for missions, Boss Practice and Extras.
        for (first, table) in [(0, 0x2b5890), (21, 0x2b5ab0), (32, 0x2b58f0)] {
            for (i, pointer) in self.object(table, 4)?.enumerate() {
                for entry in self.object(u32_le(pointer, 0)? as usize, 4)? {
                    let slot = u16_le(entry, 0)?;
                    if slot == u16::MAX {
                        break;
                    }
                    // SCENE_MODEL_SKIP_GEOMETRY keeps only motion and sequence data.
                    if defaults.contains_key(&slot) && u16_le(entry, 2)? & 1 == 0 {
                        resident[first + i] |= 1 << slot;
                    }
                }
            }
        }
        Ok(SoleReferences { defaults, resident })
    }
}

impl SoleReferences {
    /// The selected player's model is always loaded separately from the stage.
    pub fn load_player(&mut self, slot: u16) {
        self.defaults.remove(&slot);
    }

    /// These poses carry only the hierarchy and joint offsets, no bind matrices.
    pub fn fallback(&self, episode: i16, slot: u16) -> Option<&Rig> {
        let pose = self.defaults.get(&slot)?;
        (self.resident.get(episode as usize)? & (1 << slot) == 0).then_some(pose)
    }
}
