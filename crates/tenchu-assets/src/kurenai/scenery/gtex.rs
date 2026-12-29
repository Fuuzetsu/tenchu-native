use super::Assets;
use crate::{ReadAt, Result, darkness::texture, pixels::Image, u16_le, u32_le};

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
        if u16_le(data, 26)? != 5 {
            return Err("Unsupported Kurenai scene texture format".into());
        }
        let mut image = texture::ps2(data)?;
        match alpha {
            0 => {
                // k2texAlphaSet clears opaque black entries.
                for pixel in image.rgba.chunks_exact_mut(4) {
                    if pixel[..3] == [0; 3] {
                        pixel[3] = 0;
                    }
                }
            }
            3 => (),
            _ => return Err(format!("Unsupported Kurenai scene alpha mode {alpha}")),
        }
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
