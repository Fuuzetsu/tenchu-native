//! MapStgMoonCreateSize uses resident placement vectors, independent
//! of the dome pattern and landscape slots.
use super::{Assets, vector};
use crate::{ReadAt, Result, kurenai::stage_number};

#[derive(Clone, Copy, Debug)]
pub struct Moon {
    pub position: [f32; 3],
    pub size: f32,
    pub page: usize,
    pub visibility: u32,
    pub fixed: bool,
    pub uv_end: f32,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn moons(&self, episode: u8) -> Result<Vec<Moon>> {
        let mut list = Vec::new();
        let mut add = |address, size, page, visibility, fixed, uv_end| -> Result<()> {
            list.push(Moon {
                position: vector(self.table(address, 16)?, 0)?,
                size,
                page,
                visibility,
                fixed,
                uv_end,
            });
            Ok(())
        };
        match stage_number(episode) {
            Some(1 | 20) => add(0x347ba0, 1800., 32, 0x7fff_ffff, false, 255.)?,
            Some(2 | 21) => {
                add(0x3546e0, 4000., 31, 1, true, 255.)?;
                add(0x3546f0, 4000., 32, 0x40, true, 255.)?;
            }
            Some(3 | 22) => add(0x345eb0, 474., 32, 0x1ff, false, 255.)?,
            Some(5) => add(0x3556d0, 948., 32, 0x7fff_ffff, false, 255.)?,
            Some(7 | 25 | 26) => {
                let address = if episode == 15 { 0x3550b0 } else { 0x3550c0 };
                add(address, 1250., 32, 0x7fff_ffff, true, 127.)?;
            }
            _ => {}
        }
        Ok(list)
    }
}
