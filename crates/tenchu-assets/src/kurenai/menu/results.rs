use super::*;
use crate::kurenai::ui::{Blend, Quad};

#[derive(Debug, Clone, Copy, Default)]
pub struct Label {
    pub texture: i16,
    pub condensed: bool,
    pub uv: [i32; 2],
    pub size: [i32; 2],
    pub xy: [i32; 2],
}

impl Label {
    /// A negative texture leaves the current GS page in place.
    pub fn quad(self, art: &Art, page: usize, offset: i32) -> Quad {
        let [u, v] = self.uv.map(|p| p as f32 + 0.5);
        let [w, h] = self.size.map(|s| (s - 1) as f32);
        let [x, y] = self.xy;
        let x = x as f32;
        let y = (y + offset) as f32 * 0.5;
        let width = if self.condensed {
            (w * 0.8 * 16.).trunc() / 16.
        } else {
            w
        };
        Quad::rect(
            if self.texture < 0 {
                art.page(page)
            } else {
                art.extra(self.texture as usize)
            },
            [x, y, x + width, y + h * 0.5],
            [u, v, u + w, v + h],
            [128; 4],
            Blend::Alpha,
        )
    }
}

pub struct ResultGraphics {
    /// Entries in the current result or ability read, excluding resident pages.
    pub scene_textures: usize,
    pub main: [Label; 11],
    pub details: [Label; 13],
    pub font: [[u8; 2]; 32],
    pub items: [Label; 7],
    pub special: [[Label; 3]; 12],
    pub icons: [[f32; 4]; 111],
    pub x: [[i16; 13]; 2],
    pub y: [[i16; 3]; 2],
    pub bg: [Sprite; 4],
    pub abilities: [Label; 15],
    pub names: [[Label; 13]; 2],
    pub explanation: [Label; 3],
    pub scroll_points: [i16; 5],
    pub mist: [Quad; 2],
}

impl<S: ReadAt> Assets<S> {
    fn labels<const N: usize>(&self, at: usize) -> Result<[Label; N]> {
        let mut out = [Label::default(); N];
        for (dst, row) in out.iter_mut().zip(self.table(at, N * 28)?.chunks_exact(28)) {
            let pair = |at| -> Result<[i32; 2]> {
                Ok([u32_le(row, at)? as i32, u32_le(row, at + 4)? as i32])
            };
            *dst = Label {
                texture: i16_le(row, 0)?,
                condensed: i16_le(row, 2)? == 1,
                uv: pair(4)?,
                size: pair(12)?,
                xy: pair(20)?,
            };
        }
        Ok(out)
    }

    pub(super) fn result_graphics(&self) -> Result<ResultGraphics> {
        let mut special = [[Label::default(); 3]; 12];
        for (i, row) in special.iter_mut().enumerate() {
            *row = self.labels(0x3676b0 + i * 84)?;
        }
        let mut icons = [[0.; 4]; 111];
        for (icon, row) in icons
            .iter_mut()
            .zip(self.table(0x350870, 111 * 16)?.chunks_exact(16))
        {
            for (i, n) in icon.iter_mut().enumerate() {
                *n = (u32_le(row, 4 * i)? as i32) as f32 / 16.;
            }
        }
        let mist = |at| -> Result<Quad> {
            let row = self.table(at, 32)?;
            let x = |i| -> Result<_> { Ok(u32_le(row, i)? as f32) };
            let uv = |i| -> Result<_> { Ok(f32::from(i16_le(row, i)?)) };
            let a = u32_le(row, 24)?.to_le_bytes();
            let b = u32_le(row, 28)?.to_le_bytes();
            let mut q = Quad::rect(
                0,
                [x(0)?, x(8)? / 2., x(4)?, x(12)? / 2.],
                [uv(16)?, uv(18)?, uv(20)?, uv(22)?],
                a,
                Blend::Alpha,
            );
            q.color = [a, b, a, b];
            Ok(q)
        };
        Ok(ResultGraphics {
            scene_textures: 0,
            main: self.labels(0x3672f0)?,
            details: self.labels(0x367430)?,
            font: self.save_rows(0x3675a0)?,
            items: self.labels(0x3675e0)?,
            special,
            icons,
            x: [
                self.save_rows(0x367ab0)?.map(i16::from_le_bytes),
                self.save_rows(0x367aca)?.map(i16::from_le_bytes),
            ],
            y: [
                self.save_rows(0x367aa0)?.map(i16::from_le_bytes),
                self.save_rows(0x367aa6)?.map(i16::from_le_bytes),
            ],
            bg: self.menu_sprites(0x367ce0)?,
            abilities: self.labels(0x367d10)?,
            names: [self.labels(0x367ec0)?, self.labels(0x368030)?],
            explanation: self.labels(0x3681a0)?,
            scroll_points: self.save_rows(0x368240)?.map(i16::from_le_bytes),
            mist: [mist(0x368250)?, mist(0x368270)?],
        })
    }
}
