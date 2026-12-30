//! Pause objectives and the shared game-control sprite tables for SLPS-25384.
use super::{Assets, menu::Sprite};
use crate::{ReadAt, Result, i16_le};

pub struct Messages {
    pub objectives: [Vec<u16>; 8],
    pub pause: [Sprite; 7],
    pub game_over: [Sprite; 6],
    pub pursuit: [Sprite; 2],
    pub elimination: [Sprite; 2],
    pub flames: [Sprite; 5],
}

impl<S: ReadAt> Assets<S> {
    pub fn messages(&self, episode: u8) -> Result<Messages> {
        let mut objectives: [Vec<u16>; 8] = Default::default();
        if episode < 18 {
            let table = self.pointer(0x2b3150 + usize::from(episode) * 4)?;
            let mut codes = self
                .object(table, 2)?
                .map(|row| u16::from_le_bytes([row[0], row[1]]));
            for line in &mut objectives {
                loop {
                    let code = codes.next().ok_or("Unterminated Kurenai objective")?;
                    if code == 0xffff {
                        break;
                    }
                    line.push(code);
                }
            }
        }
        let mut flames = [Sprite::default(); 5];
        for (tile, row) in flames.iter_mut().zip(self.object(0x353990, 8)?) {
            tile.uv = [i16_le(row, 0)?, i16_le(row, 2)?];
            tile.size = [i16_le(row, 4)?, i16_le(row, 6)?];
        }
        Ok(Messages {
            objectives,
            pause: self.menu_sprites(0x2b31a0)?,
            game_over: self.menu_sprites(0x353790)?,
            pursuit: self.menu_sprites(0x3537e0)?,
            elimination: self.menu_sprites(0x353970)?,
            flames,
        })
    }
}
