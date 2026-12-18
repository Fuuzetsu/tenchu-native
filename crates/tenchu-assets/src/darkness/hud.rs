//! HUD atlas rectangles and the versus character substitutions from DEFAULT.XBE.
use super::data_offset;
use crate::{Result, i16_le, slice, u16_le, u32_le};

pub struct Font {
    pub widths: [[i8; 192]; 2],
    pub rows: [[u16; 2]; 8],
}

impl Font {
    fn read(executable: &[u8]) -> Result<Self> {
        let mut widths = [[0; 192]; 2];
        let start = data_offset(0x478a50)?;
        for (target, &width) in widths
            .iter_mut()
            .flatten()
            .zip(slice(executable, start, 384)?)
        {
            *target = width as i8;
        }
        let start = data_offset(0x478bd0)?;
        let mut rows = [[0; 2]; 8];
        for (i, word) in rows.iter_mut().flatten().enumerate() {
            *word = u16_le(executable, start + 2 * i)?;
        }
        Ok(Self { widths, rows })
    }
}

pub struct Atlas {
    pub font: Font,
    pub explosives: [Vec<u8>; 5],
    pub items: [[i16; 4]; 66],
    pub digits: [[i16; 4]; 20],
    pub versus: [i16; 20],
}

impl Atlas {
    pub fn read(executable: &[u8]) -> Result<Self> {
        // Localized pickup labels in .rdata, in release language order.
        let label = |offset| -> Result<Vec<u8>> {
            let bytes = slice(executable, offset, 24)?;
            let len = bytes
                .iter()
                .position(|&b| b == 0)
                .ok_or("Unterminated RFD pickup label")?;
            Ok(bytes[..len].to_vec())
        };
        let explosives = [
            label(0x3fb300)?,
            label(0x3fb2ec)?,
            label(0x3fb2a8)?,
            label(0x3fb2d8)?,
            label(0x3fb2c0)?,
        ];
        let mut items = [[0; 4]; 66];
        let mut digits = [[0; 4]; 20];
        // The two digit tables follow the last item tile.
        let start = data_offset(0x4f2c68)?;
        for (i, word) in items.iter_mut().chain(&mut digits).flatten().enumerate() {
            *word = u32_le(executable, start + 4 * i)? as i16;
        }
        let mut versus = [0; 20];
        let start = data_offset(0x4f3280)?;
        for (i, tile) in versus.iter_mut().enumerate() {
            *tile = i16_le(executable, start + 2 * i)?;
        }
        Ok(Self {
            font: Font::read(executable)?,
            explosives,
            items,
            digits,
            versus,
        })
    }
}
