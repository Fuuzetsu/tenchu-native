use super::*;

#[derive(Debug, Clone, Copy, Default)]
pub struct ItemSprite {
    pub id: u8,
    pub page: usize,
    pub xy: [i32; 2],
    pub uv: [i16; 2],
    pub size: [i16; 2],
}

pub struct ItemGraphics {
    pub head: [ItemSprite; 8],
    pub grid: [[ItemSprite; 36]; 2],
    pub icons: [[u8; 2]; 104],
    pub explanations: [[u8; 2]; 104],
    pub pos: [[f32; 3]; 36],
    pub active: [[bool; 36]; 2],
    pub cells: [[u8; 36]; 2],
}

impl<S: ReadAt> Assets<S> {
    fn item_sprites<const N: usize>(&self, at: usize) -> Result<[ItemSprite; N]> {
        let mut sprites = [ItemSprite::default(); N];
        for (sprite, row) in sprites
            .iter_mut()
            .zip(self.table(at, 24 * N)?.chunks_exact(24))
        {
            *sprite = ItemSprite {
                id: row[0],
                page: row[1] as usize,
                xy: [u32_le(row, 4)? as i32, u32_le(row, 8)? as i32],
                uv: [i16_le(row, 16)?, i16_le(row, 18)?],
                size: [i16_le(row, 20)?, i16_le(row, 22)?],
            };
        }
        Ok(sprites)
    }

    pub(super) fn item_graphics(&self) -> Result<ItemGraphics> {
        let mut pos = [[0.; 3]; 36];
        for (p, row) in pos
            .iter_mut()
            .zip(self.table(0x3e13a0, 36 * 12)?.chunks_exact(12))
        {
            *p = [float(row, 0)?, float(row, 4)?, float(row, 8)?];
        }
        let [ayame, first, rin, second] = self.save_rows::<4, 36>(0x3e1310)?;
        Ok(ItemGraphics {
            head: self.item_sprites(0x3e1c20)?,
            grid: [
                self.item_sprites(0x3e1560)?,
                self.item_sprites(0x3e1560 + 36 * 24)?,
            ],
            icons: self.save_rows(0x3e0eb0)?,
            explanations: self.save_rows(0x3e0f80)?,
            pos,
            active: [ayame, rin].map(|row| row.map(|i| i == 1)),
            cells: [first, second],
        })
    }
}
