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
        if episode < 18 {
            let entry = self.disc.find("ARC/JSTR.BIN")?;
            let archive = self.disc.file(&entry);
            let table = self.pointer(0x2b88f0 + usize::from(episode) * 4)?;
            for row in self.object(table, 16)? {
                let alpha = u32_le(row, 8)?;
                if alpha == u32::MAX {
                    break;
                }
                let data = archive.read(u32_le(row, 0)?.into(), u32_le(row, 4)? as usize)?;
                textures.push(SceneTexture::decode(&data, -1, alpha)?);
            }
        }
        // Slots 200 and 201 use the executable's permanent K2Tx buffers.
        for (slot, addr) in [(200, 0x313ef0), (201, 0x2c36f0)] {
            textures.push(SceneTexture::decode(
                self.table(addr, self.object(addr, 1)?.len())?,
                slot,
                3,
            )?);
        }
        if episode == 32 {
            let entry = self.disc.find("ARC/EXTRA.BIN")?;
            let archive = self.disc.file(&entry);
            for (index, [offset, size]) in self.tutorial()?.textures.into_iter().enumerate() {
                let data = archive.read(offset.into(), size as usize)?;
                let slot = (crate::kurenai::tutorial::COMMON + index) as i32;
                textures.push(
                    SceneTexture::decode(&data, slot, 3)
                        .map_err(|e| format!("Tutorial EXTRA.BIN at {offset:#x}: {e}"))?,
                );
            }
        }
        Ok(textures)
    }
}
