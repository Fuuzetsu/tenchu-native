//! Camera settings and fixed views stored in the Xbox executable.
use super::{data_offset, float};
use crate::{Result, slice, u32_le};

type Point = [f32; 4];

#[derive(Clone, Copy)]
pub struct Mode {
    pub pose: usize,
    pub offset: usize,
    pub track: bool,
    pub transition: u8,
    pub step: f32,
    pub rate: f32,
}

pub struct Profile {
    pub modes: Vec<Mode>,
    pub offsets: Vec<Point>,
    pub poses: Vec<[Point; 2]>,
}

pub struct Region {
    pub min: Point,
    pub max: Point,
    pub eye: Point,
    pub target: Point,
    pub end_eye: Point,
    pub end_target: Point,
    pub motion: u8,
}

pub struct Cameras {
    pub profiles: [Profile; 3],
    pub pitch: [Point; 3],
    zones: Vec<Vec<Vec<Region>>>,
    pub shakes: [[u8; 8]; 15],
    pub events: [i32; 31],
    pub shots: [i32; 4],
    pub fallback: [[u8; 28]; 2],
}

fn point(exe: &[u8], at: usize) -> Result<Point> {
    Ok([
        float(exe, at)?,
        float(exe, at + 4)?,
        float(exe, at + 8)?,
        float(exe, at + 12)?,
    ])
}
fn table(exe: &[u8], at: usize) -> Result<usize> {
    data_offset(u32_le(exe, at)?)
}
impl Profile {
    fn read(exe: &[u8], at: usize) -> Result<Self> {
        let modes = table(exe, at)?;
        let offsets = table(exe, at + 4)?;
        let poses = table(exe, at + 8)?;
        let mut settings = Vec::with_capacity(51);
        for i in 0..51 {
            let row = modes + 12 * i;
            let flags = slice(exe, row, 4)?;
            if flags[0] >= 62 || flags[1] >= 8 {
                return Err("RFD camera preset index out of range".into());
            }
            settings.push(Mode {
                pose: flags[0] as usize,
                offset: flags[1] as usize,
                track: flags[2] == 1,
                transition: flags[3],
                step: float(exe, row + 4)?,
                rate: float(exe, row + 8)?,
            });
        }
        Ok(Self {
            modes: settings,
            offsets: (0..8)
                .map(|i| point(exe, offsets + 16 * i))
                .collect::<Result<_>>()?,
            poses: (0..62)
                .map(|i| {
                    Ok([
                        point(exe, poses + 32 * i)?,
                        point(exe, poses + 32 * i + 16)?,
                    ])
                })
                .collect::<Result<_>>()?,
        })
    }
}
impl Cameras {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let profiles = data_offset(0x4d8c54)?;
        let pitch = data_offset(0x4d8c78)?;
        let stages = data_offset(0x4d9228)?;
        let mut zones = Vec::with_capacity(31);
        for i in 0..31 {
            let mut stage = Vec::new();
            let at = stages + i * 8;
            let count = u32_le(exe, at + 4)?;
            if count > 5 {
                return Err("Invalid RFD camera zone count".into());
            }
            for j in 0..count as usize {
                let zone = table(exe, at)? + j * 8;
                let mut regions = Vec::new();
                // The original also reads index count when the subject
                // misses all regions. Preserve those bytes from the image.
                let count = slice(exe, zone + 4, 1)?[0];
                if count > 3 {
                    return Err("Invalid RFD camera region count".into());
                }
                for k in 0..=count as usize {
                    let record = table(exe, zone)? + k * 100;
                    regions.push(Region {
                        min: point(exe, record)?,
                        max: point(exe, record + 16)?,
                        eye: point(exe, record + 32)?,
                        target: point(exe, record + 48)?,
                        end_eye: point(exe, record + 64)?,
                        end_target: point(exe, record + 80)?,
                        motion: slice(exe, record + 96, 1)?[0],
                    });
                }
                stage.push(regions);
            }
            zones.push(stage);
        }
        // The final stage index reads through the end of the 30-entry
        // event directory into the first shot offset. Stage 17's offset
        // also differs from the archive boundary by one byte.
        let mut events = [0; 31];
        for (i, offset) in events.iter_mut().enumerate() {
            *offset = u32_le(exe, data_offset(0x4db248)? + 4 * i)? as i32;
        }
        let mut shots = [0; 4];
        for (i, offset) in shots.iter_mut().enumerate() {
            *offset = u32_le(exe, data_offset(0x4db2c4)? + 4 * i)? as i32;
        }
        let mut fallback = [[0; 28]; 2];
        for (i, record) in fallback.iter_mut().enumerate() {
            record.copy_from_slice(slice(exe, data_offset(0x4db354)? + 28 * i, 28)?);
        }
        let mut shakes = [[0; 8]; 15];
        for (i, record) in shakes.iter_mut().enumerate() {
            record.copy_from_slice(slice(exe, data_offset(0x4db2d4)? + 8 * i, 8)?);
        }
        Ok(Self {
            profiles: [
                Profile::read(exe, profiles)?,
                Profile::read(exe, profiles + 12)?,
                Profile::read(exe, profiles + 24)?,
            ],
            pitch: [
                point(exe, pitch)?,
                point(exe, pitch + 16)?,
                point(exe, pitch + 32)?,
            ],
            zones,
            shakes,
            events,
            shots,
            fallback,
        })
    }
    pub fn regions(&self, stage: usize, zone: usize) -> Result<(&[Region], &Region)> {
        self.zones
            .get(stage)
            .and_then(|s| s.get(zone))
            .and_then(|v| v.split_last())
            .map(|(miss, regions)| (regions, miss))
            .ok_or_else(|| "Missing RFD camera zone".into())
    }
}
