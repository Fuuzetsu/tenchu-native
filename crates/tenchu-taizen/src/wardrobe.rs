//! Alternative meshes are kept beyond the game heap and display memory.
//! Only drawSceneModel uses their bind poses, materials and vertex lists.
use crate::{Game, data, retail::field};
use tenchu_assets::Result;

pub(crate) const FIRST: i32 = 0x1c00000;
const STRIDE: i32 = 0x100000;
const MATERIAL: i32 = 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wardrobe {
    pub player: Option<u8>,
    pub others: Option<u8>,
}
impl Game {
    pub fn set_wardrobe(&mut self, selection: Wardrobe) -> Result<()> {
        for (i, id) in [selection.player, selection.others].into_iter().enumerate() {
            let Some(id) = id else { continue };
            self.load_costume(id, i as i32)?;
        }
        self.wardrobe = selection;
        Ok(())
    }
    pub(crate) fn load_costume(&self, id: u8, i: i32) -> Result<i32> {
        if id >= 33 {
            return Err("Invalid character for costume".into());
        }
        let profile = self.i32(data::actorProfiles + i32::from(id) * 4);
        let index = i32::from(self.u16(profile + field::ActorProfile_model));
        let resource = FIRST + i * STRIDE;
        let pack = resource + 0x200;
        let mut cursor = pack;
        let mut load = |table: i32, name: &str| -> Result<i32> {
            let size = self.i32(table + 4);
            if size <= 0 {
                return Ok(0);
            }
            let p = cursor;
            if size > resource + STRIDE - p {
                return Err(format!("Invalid {name} length"));
            }
            cursor += size;
            self.assets.read(
                self.language,
                name,
                u64::from(self.u32(table)),
                &mut self.memory.borrow_mut()[p as usize..cursor as usize],
            )?;
            Ok(p)
        };
        load(data::modelFiles + index * 24, "ARC/NCHARA.BIN")?;
        if self.register_pack_at(pack, resource) == 0 {
            return Err("Invalid costume geometry".into());
        }
        self.put_i32(
            resource + field::ModelResource_textureBase,
            MATERIAL + i * 4,
        );
        for t in 0..4 {
            let texture = load(data::modelTextures + index * 32 + t * 8, "ARC/NCTEX.BIN")?;
            self.put_i32(resource + 0x180 + t * 4, texture);
        }
        Ok(resource)
    }
    pub(crate) fn model_geometry(&self, model: i32) -> (i32, i32) {
        let player = self.i32(data::primaryPlayer);
        let replacement = if player != 0 && model == player + field::Actor_model {
            self.wardrobe.player.map(|_| FIRST)
        } else {
            self.wardrobe.others.map(|_| FIRST + STRIDE)
        };
        if let Some(resource) = replacement {
            return (resource, self.i32(resource + field::ModelResource_sets));
        }
        let id = self.u16(model + field::ActorModel_resourceIndex);
        (
            data::modelResources + i32::from(id) * 340,
            self.i32(model + field::ActorModel_skeleton),
        )
    }
    pub(crate) fn model_texture(&self, id: i32) -> i32 {
        if (MATERIAL..MATERIAL + 8).contains(&id) {
            let i = id - MATERIAL;
            self.i32(FIRST + i / 4 * STRIDE + 0x180 + (i % 4) * 4)
        } else {
            self.getTexture(id)
        }
    }
}
