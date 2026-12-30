use super::*;
use crate::kurenai::ui::{Blend, Quad};

pub struct RoundGraphics {
    pub title: [Quad; 6],
    pub result: Vec<Quad>,
    pub digits: Vec<[f32; 4]>,
    pub small: Vec<[f32; 4]>,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn round_graphics(&self, practice: bool, page: usize) -> Result<RoundGraphics> {
        let sprites = |at| -> Result<Vec<Quad>> {
            self.object(at, 32)?
                .map(|row| {
                    let v = |i| -> Result<i32> { Ok(u32_le(row, i)? as i32) };
                    let xy = [v(0)?, v(4)? / 2, v(8)?, v(12)? / 2].map(|p| p as f32);
                    let uv = [v(16)?, v(20)?, v(24)?, v(28)?].map(|p| p as f32);
                    Ok(Quad::rect(page, xy, uv, [128; 4], Blend::Alpha))
                })
                .collect()
        };
        let digits = |at| -> Result<Vec<[f32; 4]>> {
            self.object(at, 16)?
                .map(|row| {
                    let n = |i| -> Result<f32> { Ok((u32_le(row, i)? as f32 + 8.) / 16.) };
                    Ok([n(0)?, n(4)?, n(8)?, n(12)?])
                })
                .collect()
        };
        Ok(RoundGraphics {
            title: sprites(if practice { 0x37f3f0 } else { 0x37f330 })?
                .try_into()
                .map_err(|_| "Wrong Kurenai result title count")?,
            result: sprites(if practice { 0x37f5f0 } else { 0x37f4b0 })?,
            digits: digits(if practice { 0x37f060 } else { 0x37eef0 })?,
            small: digits(if practice { 0x37efb0 } else { 0x37ee40 })?,
        })
    }
}
