use super::super::data_offset;
use crate::{Result, slice, u16_le, u32_le};

type Point = [f32; 3];

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct River {
    pub start: Point,
    pub end: Point,
    pub sound: u16,
    pub channel: u16,
    pub interval: u32,
    pub radius: i16,
}

fn number(bytes: &[u8], at: usize) -> Result<f32> {
    let n = f32::from_bits(u32_le(bytes, at)?);
    if !n.is_finite() {
        return Err("Invalid RFD sound position".into());
    }
    Ok(n)
}

fn rivers(exe: &[u8], at: u32, count: usize) -> Result<Vec<River>> {
    slice(exe, data_offset(at)?, count * 32)?
        .chunks_exact(32)
        .map(|row| {
            let y = number(row, 16)?;
            Ok(River {
                start: [number(row, 0)?, y, number(row, 4)?],
                end: [number(row, 8)?, y, number(row, 12)?],
                sound: u16_le(row, 20)?,
                channel: u16_le(row, 22)?,
                interval: u32_le(row, 24)?,
                radius: u16_le(row, 28)? as i16,
            })
        })
        .collect()
}

fn points(exe: &[u8], at: u32, count: usize) -> Result<Vec<Point>> {
    slice(exe, data_offset(at)?, count * 12)?
        .chunks_exact(12)
        .map(|row| Ok([number(row, 0)?, number(row, 4)?, number(row, 8)?]))
        .collect()
}

pub struct Locations {
    rivers: [Vec<River>; 5],
    stage3: Vec<Point>,
    stage6: Vec<Point>,
    pub waterfalls: Vec<Point>,
    pub stage17: [u16; 2],
    pub stage3_scale: f32,
    pub camera_scale: f32,
    pub waterfall_scale: f32,
}

impl Locations {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let sounds = data_offset(0x4f7408)?;
        Ok(Self {
            rivers: [
                rivers(exe, 0x4f7160, 12)?,
                rivers(exe, 0x4f7340, 1)?,
                Vec::new(),
                rivers(exe, 0x4f72e0, 3)?,
                rivers(exe, 0x4f7360, 3)?,
            ],
            stage3: points(exe, 0x4f73c0, 2)?,
            stage6: points(exe, 0x4f73d8, 1)?,
            waterfalls: points(exe, 0x4f73e4, 3)?,
            stage17: [u16_le(exe, sounds)?, u16_le(exe, sounds + 2)?],
            stage3_scale: number(exe, data_offset(0x4f7410)?)?,
            camera_scale: number(exe, data_offset(0x4f7414)?)?,
            waterfall_scale: number(exe, data_offset(0x4f7418)?)?,
        })
    }

    pub fn rivers(&self, stage: usize) -> &[River] {
        self.rivers
            .get(stage)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn hives(&self, stage: usize) -> &[Point] {
        match stage {
            3 => &self.stage3,
            6 => &self.stage6,
            _ => &[],
        }
    }
}
