use super::Assets;
use crate::{ReadAt, Result, darkness::float, i16_le, u32_le};

#[derive(Debug, Clone, Copy)]
pub struct ShapeCommand {
    pub opcode: i16,
    pub frames: i16,
    pub source: i16,
    pub target: i16,
    pub blend: f32,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn shape_scripts(&self, table: usize) -> Result<Vec<Vec<ShapeCommand>>> {
        self.object(table, 4)?
            .map(|entry| {
                self.object(u32_le(entry, 0)? as usize, 12)?
                    .map(|row| {
                        Ok(ShapeCommand {
                            opcode: i16_le(row, 0)?,
                            frames: i16_le(row, 2)?,
                            source: i16_le(row, 4)?,
                            target: i16_le(row, 6)?,
                            blend: float(row, 8)?,
                        })
                    })
                    .collect()
            })
            .collect()
    }
}
