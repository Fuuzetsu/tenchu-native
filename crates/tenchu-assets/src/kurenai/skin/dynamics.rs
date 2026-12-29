use super::{Assets, at};
use crate::{
    ReadAt, Result,
    darkness::{collision::point, float},
    kurenai::motion::BONES,
    slice, u16_le, u32_le,
};

#[derive(Debug, Clone, Copy)]
pub struct Parameters {
    pub gravity: f32,
    pub wind: f32,
    pub stiffness: f32,
    pub inertia: f32,
    pub exclusion_radius_squared: f32,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn attachment_parameters(&self, archive: u16, index: usize) -> Result<Parameters> {
        // Costume selection has already resolved player resources 0/5 and
        // resident scene resources 16/19 to their actual archive slots.
        let kind = match archive {
            0 | 3 | 4 | 16 => 1 + index,
            1 => 2 + index,
            2 => 4 + index,
            5 | 9 | 19 | 21 => 5 + index,
            6 | 7 => 6 + index,
            8 | 22 => 8 + index,
            11 => 10 + index,
            12 => 12 + index,
            15 => 13 + index,
            17 => 14 + index,
            _ => 0,
        };
        let row = self
            .object(0x2b1530, 16)?
            .nth(kind)
            .ok_or("Missing Kurenai attachment parameters")?;
        Ok(Parameters {
            gravity: float(row, 0)?,
            wind: float(row, 4)?,
            stiffness: float(row, 8)?,
            inertia: float(row, 12)?,
            exclusion_radius_squared: if matches!(kind, 1 | 2 | 4) { 100. } else { 0. },
        })
    }
}

#[derive(Debug)]
pub struct Cloth {
    pub texture: usize,
    pub panels: Vec<[Strip; 2]>,
}

#[derive(Debug)]
pub struct Strip {
    pub bone: usize,
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub tension: f32,
    pub gravity: f32,
    pub wind: f32,
    pub uv: [[i16; 2]; 8],
}

impl Cloth {
    pub(super) fn parse(data: &[u8], slots: usize) -> Result<Self> {
        let texture = u32_le(data, 4)? as usize;
        if slice(data, 0, 4)? != b"KCLo" || texture >= slots {
            return Err("Invalid Kurenai cloth header".into());
        }
        Self::read_panels(data, texture)
    }

    pub(crate) fn background(data: &[u8]) -> Result<Self> {
        // Page 16 is a single K2Tx embedded in each background file.
        if slice(data, 0, 4)? != b"BCLo" || u32_le(data, 4)? != 0 {
            return Err("Invalid Kurenai background cloth header".into());
        }
        Self::read_panels(data, 0)
    }

    fn read_panels(data: &[u8], texture: usize) -> Result<Self> {
        let count = u32_le(data, 12)? as usize;
        let rows = at(data, u32_le(data, 16)?)?;
        let size = u32_le(data, 20)? as usize;
        let anchors = slice(rows, 0, size)?;
        if count > rows.len() / 64 {
            return Err("Invalid Kurenai cloth panel count".into());
        }
        let mut panels = Vec::with_capacity(count);
        for row in slice(rows, size, count * 64)?.chunks_exact(64) {
            let strip = |offset, uv_offset| -> Result<Strip> {
                let first = usize::from(u16_le(row, offset)?) * 16;
                let last = usize::from(u16_le(row, offset + 2)?) * 16;
                let bone = u32_le(anchors, first + 12)? as usize;
                if bone >= BONES {
                    return Err("Invalid Kurenai cloth anchor".into());
                }
                let mut uv = [[0; 2]; 8];
                let mut weight = 0f32;
                for pair in &mut uv {
                    for (i, c) in pair.iter_mut().enumerate() {
                        let field = uv_offset + i * 4;
                        let a = float(row, field)?;
                        let b = float(row, field + 16)?;
                        let value = if weight >= 1. {
                            b
                        } else {
                            a * (1. - weight) + b * weight
                        };
                        *c = (value * 4096.) as i32 as i16;
                    }
                    weight += 1. / 7.;
                }
                Ok(Strip {
                    bone,
                    start: point(anchors, first)?,
                    end: point(anchors, last)?,
                    tension: float(row, 32)?,
                    gravity: float(row, 36)?,
                    wind: float(row, 40)?,
                    uv,
                })
            };
            panels.push([strip(44, 0)?, strip(60, 8)?]);
        }
        Ok(Self { texture, panels })
    }
}
