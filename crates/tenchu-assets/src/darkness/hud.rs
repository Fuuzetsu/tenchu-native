//! HUD atlas rectangles and the versus character substitutions from DEFAULT.XBE.
use super::data_offset;
use crate::{Result, i16_le, u32_le};

pub struct Atlas {
    pub items: [[i16; 4]; 66],
    pub digits: [[i16; 4]; 20],
    pub versus: [i16; 20],
}

impl Atlas {
    pub fn read(executable: &[u8]) -> Result<Self> {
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
            items,
            digits,
            versus,
        })
    }
}
