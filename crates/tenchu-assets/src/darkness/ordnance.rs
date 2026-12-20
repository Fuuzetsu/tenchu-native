//! Explosion geometry and weapon impact timing from DEFAULT.XBE.
use super::{data_offset, positions};
use crate::{Result, u16_le, u32_le};
pub struct Tables {
    pub cocoon_lights: [super::lighting::Light; 2],
    pub cocoon_centers: [[f32; 4]; 2],
    pub vanish_joints: [i16; 16],
    pub vanish_duration: [i16; 16],
    pub death_duration: [i16; 16],
    pub power_joints: [u32; 6],
    pub corners: [[f32; 4]; 4],
    pub velocity: [[f32; 4]; 4],
    pub tile: [[f32; 2]; 4],
    pub texture: u32,
    pub delays: [i16; 9],
}
impl Tables {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let packet = data_offset(0x4ee1f8)?;
        let mut tile = [[0.; 2]; 4];
        for (i, uv) in tile.iter_mut().flatten().enumerate() {
            *uv = u16_le(exe, packet + 128 + i * 2)? as i16 as f32 / 4096.;
        }
        let mut delays = [0; 9];
        for (i, delay) in delays.iter_mut().enumerate() {
            *delay = u16_le(exe, data_offset(0x4ee478)? + i * 2)? as i16;
        }
        let mut power_joints = [0; 6];
        for (i, joint) in power_joints.iter_mut().enumerate() {
            *joint = u32_le(exe, data_offset(0x482a58)? + i * 4)?;
        }
        let shorts = |address| -> Result<[i16; 16]> {
            let mut values = [0; 16];
            for (i, value) in values.iter_mut().enumerate() {
                *value = u16_le(exe, data_offset(address)? + i * 2)? as i16;
            }
            Ok(values)
        };
        Ok(Self {
            cocoon_lights: [
                super::lighting::Light::read(exe, data_offset(0x482840)?)?,
                super::lighting::Light::read(exe, data_offset(0x482860)?)?,
            ],
            cocoon_centers: positions(exe, 0x482880)?,
            vanish_joints: shorts(0x4829dc)?,
            vanish_duration: shorts(0x4829fc)?,
            death_duration: shorts(0x482a1c)?,
            power_joints,
            corners: positions(exe, 0x482a70)?,
            velocity: positions(exe, 0x482ab0)?,
            tile,
            texture: u32_le(exe, packet + 148)?,
            delays,
        })
    }
}
