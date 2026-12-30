//! Packed fixed-point coordinates for the Japanese cockpit and item list.
use super::{Assets, items::BASE, scenery::SceneTexture};
use crate::{ReadAt, Result, darkness::float, u32_le};

pub struct HudData {
    pub small: [[f32; 4]; 11],
    pub tall: [[f32; 4]; 10],
    pub lock_point: [f32; 4],
    icons: [[f32; 4]; 111],
}

impl HudData {
    pub fn icon(&self, code: i16) -> Option<[f32; 4]> {
        self.icons.get(code.checked_sub(BASE)? as usize).copied()
    }

    /// Page zero is restored from slot 9 before selecting the digits or cursor.
    /// Other pages use the temporary uploads made during scene loading.
    pub fn texture(textures: &[SceneTexture], page: usize) -> Option<&SceneTexture> {
        textures
            .iter()
            .find(|tex| usize::from(tex.page) == page && tex.slot == if page == 0 { 9 } else { -1 })
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn hud(&self) -> Result<HudData> {
        fn coordinates<const N: usize>(data: &[u8]) -> Result<[[f32; 4]; N]> {
            let mut result = [[0.; 4]; N];
            for (rect, row) in result.iter_mut().zip(data.chunks_exact(16)) {
                for (i, v) in rect.iter_mut().enumerate() {
                    *v = u32_le(row, i * 4)? as i32 as f32 / 16.;
                }
            }
            Ok(result)
        }
        let lock = self.table(0x34ff70, 16)?;
        Ok(HudData {
            small: coordinates(self.table(0x34fe20, 11 * 16)?)?,
            tall: coordinates(self.table(0x34fed0, 10 * 16)?)?,
            lock_point: [
                float(lock, 0)?,
                float(lock, 4)?,
                float(lock, 8)?,
                float(lock, 12)?,
            ],
            icons: coordinates(self.table(0x350870, 111 * 16)?)?,
        })
    }
}
