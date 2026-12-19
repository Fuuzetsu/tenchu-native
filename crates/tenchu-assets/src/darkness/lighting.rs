//! Stage lighting data in the verified Return from Darkness executable.
pub mod flares;
pub mod rooms;
use super::{data_offset, float};
use crate::{Result, u32_le};

#[derive(Clone, Copy, Debug, Default)]
pub struct Patch {
    pub min_y: i32,
    pub max_y: i32,
    pub corners: [[f32; 3]; 4],
}

impl Patch {
    fn read(exe: &[u8], at: usize) -> Result<Self> {
        let mut corners = [[0.; 3]; 4];
        for (i, p) in corners.iter_mut().enumerate() {
            *p = xyz(exe, at + 8 + 16 * i)?;
        }
        Ok(Self {
            min_y: u32_le(exe, at)? as i32,
            max_y: u32_le(exe, at + 4)? as i32,
            corners,
        })
    }
}

#[derive(Default)]
pub struct Patches {
    stages: [Vec<Patch>; 27],
    pub raised: [[f32; 5]; 3],
}

impl Patches {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut result = Self::default();
        for (stage, address, count) in [
            (0, 0x4b60d8, 7),
            (1, 0x4b6bc8, 37),
            (2, 0x4b82c8, 1),
            (3, 0x4b9a58, 11),
            (4, 0x4ba210, 1),
            (5, 0x4bbe20, 27),
            (6, 0x4bd170, 1),
            (7, 0x4be438, 7),
            (17, 0x4bf510, 2),
            (26, 0x4bf728, 10),
        ] {
            let at = data_offset(address)?;
            result.stages[stage] = (0..count)
                .map(|i| Patch::read(exe, at + 72 * i))
                .collect::<Result<_>>()?;
        }
        let at = data_offset(0x4b89c0)?;
        for (i, component) in result.raised.iter_mut().flatten().enumerate() {
            *component = float(exe, at + 4 * i)?;
        }
        Ok(result)
    }
    pub fn stage(&self, stage: usize) -> &[Patch] {
        self.stages.get(stage).map_or(&[], Vec::as_slice)
    }
}

fn xyz(data: &[u8], at: usize) -> Result<[f32; 3]> {
    Ok([float(data, at)?, float(data, at + 4)?, float(data, at + 8)?])
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Light {
    pub position: [f32; 3],
    pub radius: f32,
    pub color: [f32; 3],
    pub enabled: u8,
    pub mode: u8,
    pub flags: u16,
}

impl Light {
    pub fn read(data: &[u8], at: usize) -> Result<Self> {
        let flags = u32_le(data, at + 28)?;
        Ok(Self {
            position: xyz(data, at)?,
            radius: float(data, at + 12)?,
            color: xyz(data, at + 16)?,
            enabled: flags as u8,
            mode: (flags >> 8) as u8,
            flags: (flags >> 16) as u16,
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Volume {
    pub position: [f32; 3],
    pub radius: f32,
    pub min_y: f32,
    pub mask: u32,
}

impl Volume {
    fn read(data: &[u8], at: usize) -> Result<Self> {
        Ok(Self {
            position: xyz(data, at)?,
            radius: float(data, at + 12)?,
            min_y: float(data, at + 16)?,
            mask: u32_le(data, at + 20)?,
        })
    }
}

pub struct Stage {
    pub ambient: [f32; 3],
    pub lights: Vec<Light>,
    // A non-null empty volume list still enables the actor light query.
    pub volumes: Option<Vec<Volume>>,
}

impl Stage {
    fn read(data: &[u8], at: usize) -> Result<Self> {
        let base = data_offset(u32_le(data, at + 16)?)?;
        let volume = u32_le(data, at + 20)?;
        let counts = u32_le(data, at + 24)?;
        let (n, m) = ((counts & 0xffff) as usize, (counts >> 16) as usize);
        if n > 64 || m > 32 || volume == 0 && m != 0 {
            return Err("Invalid RFD stage light counts".into());
        }
        // Stage 5 declares ten entries. Entries eight and nine span the
        // ambient vector and the beginning of the next group in the XBE.
        let lights = (0..n)
            .map(|i| Light::read(data, base + 32 * i))
            .collect::<Result<_>>()?;
        let volumes = if volume == 0 {
            None
        } else {
            let base = data_offset(volume)?;
            Some(
                (0..m)
                    .map(|i| Volume::read(data, base + 24 * i))
                    .collect::<Result<_>>()?,
            )
        };
        Ok(Self {
            ambient: xyz(data, at)?,
            lights,
            volumes,
        })
    }

    pub fn all(exe: &[u8]) -> Result<Vec<Self>> {
        let table = data_offset(0x4b4f10)?;
        (0..35).map(|i| Self::read(exe, table + 28 * i)).collect()
    }
}
