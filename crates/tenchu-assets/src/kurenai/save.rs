//! Unlock conditions, item selection and result tables from Japanese SLPS-25384.
use super::{Assets, items::BASE};
use crate::{ReadAt, Result, i16_le};

#[derive(Debug)]
pub struct Tables {
    pub boss_gallery: [[u8; 2]; 9],
    pub completion_items: [[u8; 25]; 2],
    pub movie_codes: [i16; 32],
    pub cutscene_codes: [u8; 41],
    pub item_menu: ItemMenu,
}

#[derive(Debug)]
pub struct ItemMenu {
    pub cells: [[u8; 36]; 2],
    pub status: [[u8; 36]; 2],
    pub links: [[u8; 4]; 36],
    pub fallback: [[u8; 4]; 36],
    pub diagonal: [[u8; 4]; 36],
    pub limits: [[u8; 2]; 105],
}

impl<S: ReadAt> Assets<S> {
    fn save_rows<const N: usize, const WIDTH: usize>(&self, at: usize) -> Result<[[u8; WIDTH]; N]> {
        let bytes = self.table(at, N * WIDTH)?;
        Ok(*bytes.as_chunks::<WIDTH>().0.first_chunk().unwrap())
    }

    pub fn save_tables(&self) -> Result<Tables> {
        let mut completion_items = [[0; 25]; 2];
        for (hero, items) in completion_items.iter_mut().enumerate() {
            for (address, group) in [(0x36ce90, 0..9), (0x36cec0, 9..17), (0x36cee0, 17..25)] {
                let size = 2 * group.len();
                let codes = self.table(address + hero * size, size)?;
                for (i, item) in items[group].iter_mut().enumerate() {
                    let code = i16_le(codes, 2 * i)?;
                    if !(BASE..BASE + 100).contains(&code) {
                        return Err("Invalid Kurenai completion item".into());
                    }
                    *item = (code - BASE) as u8;
                }
            }
        }
        let [ayame_status, ayame, rin_status, rin] = self.save_rows(0x3e1310)?;
        Ok(Tables {
            boss_gallery: self.save_rows(0x36d6c0)?,
            completion_items,
            movie_codes: self.save_rows(0x36d6e0)?.map(i16::from_le_bytes),
            cutscene_codes: self
                .save_rows(0x36d720)?
                .map(|bytes| i16::from_le_bytes(bytes) as u8),
            item_menu: ItemMenu {
                cells: [ayame, rin],
                status: [ayame_status, rin_status],
                links: self.save_rows(0x3e1130)?,
                fallback: self.save_rows(0x3e11d0)?,
                diagonal: self.save_rows(0x3e1270)?,
                limits: self.save_rows(0x3e1050)?,
            },
        })
    }
}
