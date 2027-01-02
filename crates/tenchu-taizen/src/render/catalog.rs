//! Walk the same archive ranges as the PSP model and map loaders. The
//! directory is in the verified executable, not in the texture files.
use super::{Game, Image, Texture, data, field, word};
use tenchu_assets::Result;

impl Game {
    pub fn scene_textures(&self, save: &mut dyn FnMut(&str, Image) -> Result<()>) -> Result<()> {
        let name = "ARC/NCTEX.BIN";
        let models = self.assets.file(self.language, name)?;
        for model in 0..73 {
            for slot in 0..4 {
                let entry = data::modelTextures + (model * 4 + slot) * 8;
                let size = self.u32(entry + field::ArchiveRange_size);
                if size != 0 {
                    let offset = self.u32(entry + field::ArchiveRange_offset);
                    let label = format!("{name}/model-{model}/slot-{slot}");
                    save(
                        &label,
                        page(&models, offset, size).map_err(|e| format!("{label}: {e}"))?,
                    )?;
                }
            }
        }

        let mut group = |name: &str, entries: i32, count: i32| -> Result<()> {
            let archive = self.assets.file(self.language, name)?;
            for i in 0..count {
                let entry = entries + 16 * i;
                let id = self.i32(entry + field::TextureEntry_id);
                let offset = self.u32(entry + field::TextureEntry_offset);
                let size = self.u32(entry + field::TextureEntry_size);
                let label = format!("{name}/id-{id}");
                save(
                    &label,
                    page(&archive, offset, size).map_err(|e| format!("{label}: {e}"))?,
                )?;
            }
            Ok(())
        };
        // The first twelve common pages contain interface artwork.
        group("ARC/ALWAYS.BIN", data::commonTextures + 12 * 16, 5)?;
        for stage in 0..13 {
            let map = data::mapFiles + stage * 64;
            let path = self.string(self.i32(map + field::MapFiles_texturePath));
            group(
                &path,
                self.i32(map + field::MapFiles_textures),
                self.i32(map + field::MapFiles_textureCount),
            )?;
        }
        Ok(())
    }
}

fn page(archive: &[u8], offset: u32, size: u32) -> Result<Image> {
    let bytes = archive
        .get(offset as usize..)
        .and_then(|tail| tail.get(..size as usize))
        .filter(|bytes| bytes.len() >= 64)
        .ok_or("Missing texture data")?;
    let width = u16::from_le_bytes([bytes[8], bytes[9]]) as usize;
    let height = u16::from_le_bytes([bytes[10], bytes[11]]) as usize;
    let base = word(bytes, 0) as usize;
    let palette = word(bytes, 4) as usize;
    if !(16..=512).contains(&width)
        || !width.is_power_of_two()
        || !(8..=512).contains(&height)
        || !height.is_power_of_two()
        || bytes[14] != 5
        || base != 64
        || palette != base + width * height
        || palette + 1024 > bytes.len()
    {
        return Err("Invalid swizzled indexed texture".into());
    }
    Ok(Texture {
        base,
        palette,
        width,
        height,
        stride: width,
        format: 5,
        swizzle: true,
        clamp: 0,
    }
    .image(bytes))
}
