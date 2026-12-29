use super::Assets;
use crate::{ReadAt, Result, kurenai::ui, pixels::Image, u16_le, u32_le};

pub struct SceneTexture {
    pub page: u16,
    pub id: u16,
    /// Nonnegative slots can be uploaded again by k2texMem2GsP2.
    pub slot: i32,
    pub origin: [u16; 2],
    pub image: Image,
}

impl SceneTexture {
    fn decode(data: &[u8], slot: i32, alpha: u32) -> Result<Self> {
        let image = ui::texture(data, alpha)?;
        Ok(Self {
            page: u16_le(data, 24)?,
            id: u16_le(data, 30)?,
            slot,
            origin: [u16_le(data, 20)?, u16_le(data, 22)?],
            image,
        })
    }
}

impl<S: ReadAt> Assets<S> {
    /// Common and episode graphics from _sceneALWAYS_Read, in load order.
    pub fn scene_textures(&self, episode: u8) -> Result<Vec<SceneTexture>> {
        let address = match episode {
            0..=20 => 0x2b68d0 + usize::from(episode.min(18)) * 4,
            21..=31 => 0x2b8470 + usize::from(episode - 21) * 4,
            32 => 0x462238,
            33..=39 => 0x2b7fc0 + usize::from(episode - 33) * 4,
            _ => return Err(format!("Invalid Kurenai graphics episode {episode}")),
        };
        let entry = self.disc.find("ARC/GTEX.BIN")?;
        let archive = self.disc.file(&entry);
        let mut textures = Vec::new();
        for table in [0x2b5af0, self.pointer(address)?] {
            for row in self.object(table, 16)? {
                let alpha = u32_le(row, 8)?;
                if alpha == u32::MAX {
                    break;
                }
                let offset = u32_le(row, 0)?;
                let size = u32_le(row, 4)?;
                let data = archive.read(u64::from(offset), size as usize)?;
                let texture = SceneTexture::decode(&data, u32_le(row, 12)? as i32, alpha)
                    .map_err(|e| format!("GTEX.BIN at {offset:#x}: {e}"))?;
                textures.push(texture);
            }
        }
        Ok(textures)
    }
}
