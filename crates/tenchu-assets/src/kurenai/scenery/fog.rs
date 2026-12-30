use super::Assets;
use crate::{ReadAt, Result, darkness::float, u32_le};

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fog {
    pub color: [u8; 3],
    pub depth: f32,
    pub rate: i32,
    pub effects: u8,
    pub blur: [u8; 4],
    pub crtc_alpha: u8,
    pub far_defocus: f32,
    pub near_defocus: f32,
}

impl Fog {
    /// Fraction of scene color retained by scFogSet at the given camera Z.
    /// The depth-to-alpha pass uses the high byte of the low depth halfword.
    pub fn scene_factor(&self, camera_z: f32) -> f32 {
        let near = 0.5;
        let far = 6_553_600.;
        let a = -self.depth * near / (far - near);
        let b = far * near * self.depth / (far - near);
        let depth = ((a * camera_z + b) * (1. / camera_z)) as i32;
        if !(2..0x8000).contains(&depth) {
            1.
        } else {
            (depth >> 8).max(self.rate) as f32 / 128.
        }
    }
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn fog_data(&self, episode: u8) -> Result<([Fog; 64], [u8; 8])> {
        let mut presets = [Fog::default(); 64];
        for (preset, row) in presets.iter_mut().zip(self.object(0x2b3650, 60)?) {
            *preset = Fog {
                color: [row[8], row[12], row[16]],
                depth: f32::from_bits(u32_le(row, 0)?),
                rate: u32_le(row, 4)? as i32,
                effects: row[20],
                blur: [row[24], row[28], row[32], row[36]],
                crtc_alpha: row[40],
                far_defocus: float(row, 44)?,
                near_defocus: float(row, 48)?,
            };
        }
        let (base, index) = match episode {
            0..=20 => (0x2b4550, episode),
            21..=31 => (0x2b4930, episode - 21),
            _ => (0x2b4830, episode - 32),
        };
        let row = self.table(base + 32 * usize::from(index), 32)?;
        Ok((presets, std::array::from_fn(|i| row[i * 4])))
    }
}
