//! Tutorial tables and the EXTRA.BIN lesson image directory.
use super::{Assets, menu::Sprite};
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};

/// Logical texture slots for the seven common images, then the lessons
/// in directory order. Each lesson ends with a strip of scrolling text.
pub const COMMON: usize = 256;

#[derive(Clone, Copy, Debug, Default)]
pub struct Lesson {
    pub first: usize,
    pub pages: usize,
    pub area: usize,
    pub lines: usize,
}

pub struct Tables {
    pub menu: [Sprite; 43],
    pub explanation: Sprite,
    pub lessons: [Lesson; 8],
    pub crawl_markers: [[f32; 3]; 2],
    pub target: [f32; 3],
    pub hit: [f32; 3],
    pub(super) textures: Vec<[u32; 2]>,
}

impl<S: ReadAt> Assets<S> {
    fn tutorial_images(&self, address: usize, textures: &mut Vec<[u32; 2]>) -> Result<()> {
        for row in self.object(address, 8)? {
            let offset = u32_le(row, 0)?;
            if offset == u32::MAX {
                return Ok(());
            }
            textures.push([offset, u32_le(row, 4)?]);
        }
        Err("Unterminated Kurenai tutorial directory".into())
    }

    pub fn tutorial(&self) -> Result<Tables> {
        let mut lessons = [Lesson::default(); 8];
        let mut textures = Vec::new();
        self.tutorial_images(self.pointer(0x4627b0)?, &mut textures)?;
        let rows = self.object(self.pointer(0x4627b4)?, 16)?;
        if textures.len() != 7 || rows.len() != lessons.len() {
            return Err("Invalid Kurenai tutorial table".into());
        }
        for (lesson, row) in lessons.iter_mut().zip(rows) {
            *lesson = Lesson {
                first: COMMON + textures.len(),
                pages: u32_le(row, 0)? as usize,
                area: usize::from(u16_le(row, 8)?),
                lines: u32_le(row, 12)? as usize,
            };
            self.tutorial_images(u32_le(row, 4)? as usize, &mut textures)?;
            if !(1..=12).contains(&lesson.lines)
                || !(1..=15).contains(&lesson.pages)
                || lesson.first + lesson.pages + 1 != COMMON + textures.len()
            {
                return Err("Invalid Kurenai tutorial lesson".into());
            }
        }
        let position = |address| -> Result<[f32; 3]> {
            let row = self.table(address, 12)?;
            Ok([float(row, 0)?, float(row, 4)?, float(row, 8)?])
        };
        Ok(Tables {
            menu: self.menu_sprites(0x375f90)?,
            explanation: self.menu_sprites::<1>(0x376198)?[0],
            lessons,
            crawl_markers: [position(0x3761b0)?, position(0x3761c0)?],
            target: position(0x3761d0)?,
            hit: position(0x3761e0)?,
            textures,
        })
    }
}
