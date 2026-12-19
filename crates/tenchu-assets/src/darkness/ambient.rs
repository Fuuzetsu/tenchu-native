//! Stage volumes and particle emitters from the player's executable.
use super::{data_offset, float};
use crate::Result;

#[derive(Default)]
pub struct Draft {
    pub origin: [f32; 3],
    pub motion: [f32; 3],
    pub width: f32,
    pub height: f32,
}

#[derive(Default)]
pub struct Ambient {
    pub flame_joints: [[u16; 11]; 2],
    pub smoke_regions: [[f32; 5]; 7],
    pub temple: [Draft; 10],
    pub crystals: [Draft; 3],
    pub maple_regions: [[f32; 6]; 6],
    pub dust: [[f32; 3]; 2],
}

fn coordinates<const N: usize>(exe: &[u8], start: usize) -> Result<[f32; N]> {
    let mut xyz = [0.; N];
    for (i, v) in xyz.iter_mut().enumerate() {
        *v = float(exe, start + 4 * i)?;
    }
    Ok(xyz)
}

fn drafts(exe: &[u8], base: u32, sites: &mut [Draft]) -> Result<()> {
    // Consecutive arrays of positions, velocities, widths and heights.
    let n = sites.len();
    let base = data_offset(base)?;
    for (i, site) in sites.iter_mut().enumerate() {
        site.origin = coordinates(exe, base + i * 16)?;
        site.motion = coordinates(exe, base + (n + i) * 16)?;
        site.width = float(exe, base + n * 32 + i * 4)?;
        site.height = float(exe, base + n * 36 + i * 4)?;
        if site.width <= 0. || site.height <= 0. {
            return Err("Invalid RFD wind emitter".into());
        }
    }
    Ok(())
}

impl Ambient {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut data = Self::default();
        for (joints, base) in data.flame_joints.iter_mut().zip([0x47fee0, 0x4828fc]) {
            let start = data_offset(base)?;
            for (i, joint) in joints.iter_mut().enumerate() {
                *joint = crate::u16_le(exe, start + 2 * i)?;
            }
        }
        // Stage0Regions overlaps the last two wind records with the stage boxes.
        for (i, area) in data.smoke_regions.iter_mut().enumerate() {
            *area = coordinates(exe, data_offset(0x4b5fc0)? + 20 * i)?;
        }
        drafts(exe, 0x480d18, &mut data.temple)?;
        drafts(exe, 0x48175c, &mut data.crystals)?;
        for (i, bounds) in data.maple_regions.iter_mut().enumerate() {
            *bounds = coordinates(exe, data_offset(0x480c88)? + 24 * i)?;
            if bounds.chunks_exact(2).any(|range| range[0] > range[1]) {
                return Err("Invalid RFD maple region".into());
            }
        }
        for (i, p) in data.dust.iter_mut().enumerate() {
            *p = coordinates(exe, data_offset(0x482468)? + 16 * i)?;
        }
        Ok(data)
    }
}
