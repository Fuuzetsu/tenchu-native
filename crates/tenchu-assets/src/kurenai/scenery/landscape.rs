use super::{Assets, difference, sky};
use crate::{ReadAt, Result, u32_le};
use std::f32::consts::{PI, TAU};

pub struct Landscape {
    pub color: [f32; 4],
    pub alpha: u8,
    episode: u8,
    origin: [f32; 2],
    size: [f32; 2],
    slots: Vec<i32>,
    rows: usize,
    repeats: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct LandscapeQuad {
    pub slot: i32,
    /// Left, top, right, bottom in 512 by 224 framebuffer coordinates.
    pub rect: [f32; 4],
    pub uv: [f32; 4],
}

impl Landscape {
    pub fn slots(&self) -> &[i32] {
        &self.slots
    }

    /// GetMiniMapStage00 uses the player's event grid 3 for both visits.
    pub fn visible(&self, eye: [f32; 3], yaw: f32, minimap_part: u8) -> bool {
        match self.episode {
            1 | 2 => minimap_part == 4,
            11 => {
                let angle = (yaw * 57.29578) as i32;
                angle <= -90 || angle >= 90
            }
            12 => eye[1] <= -590.,
            _ => true,
        }
    }

    /// Rows within each texture are horizontally adjacent in the panorama.
    /// center_y includes the GS offset (2048 without camera shake).
    pub fn quads(
        &self,
        eye: [f32; 3],
        target: [f32; 3],
        center_y: f32,
    ) -> impl Iterator<Item = LandscapeQuad> {
        self.quads_from(eye, target, center_y, 0.)
    }

    /// Include the previous strip when a wider host viewport exposes
    /// pixels to the left of the source framebuffer.
    pub fn quads_from(
        &self,
        eye: [f32; 3],
        target: [f32; 3],
        center_y: f32,
        left_edge: f32,
    ) -> impl Iterator<Item = LandscapeQuad> {
        let [x, y, z] = difference(target, eye);
        let mut yaw = x.atan2(z);
        let (s, c) = (-yaw).sin_cos();
        let pitch = (-y).atan2(-s * x + c * z);
        if yaw < 0. {
            yaw += TAU;
        }
        let columns = self.rows * self.slots.len();
        let count = columns * self.repeats;
        let [width, height] = self.size;
        let span = count as f32 * width;
        let mut origin = self.origin[0] + span * -(yaw / TAU);
        let mut top = 800. * (pitch / PI) + self.origin[1];
        top += center_y - 2048.;
        if origin < 0. {
            origin += span;
        } else if span <= origin {
            origin -= span;
        }
        let bottom = top + height;
        let row_height = 256 / self.rows;
        let fixed = |v: f32, base: f32| ((base + v) * 16.) as i32 as f32 / 16. - base;
        (0..count).filter_map(move |i| {
            let mut left = origin + i as f32 * width;
            let mut right = left + width;
            if left > 640. {
                left -= span;
                right -= span;
            } else if right < left_edge {
                left += span;
                right += span;
            }
            if left > 640. || right < left_edge {
                return None;
            }
            let column = i % columns;
            let row = column % self.rows;
            let v = (row * row_height) as f32;
            Some(LandscapeQuad {
                slot: self.slots[column / self.rows],
                rect: [
                    fixed(left, 1792.),
                    fixed(top, 1936.),
                    fixed(right, 1792.),
                    fixed(bottom, 1936.),
                ],
                uv: [0.5, v + 0.5, 255.5, v + row_height as f32 - 0.5].map(|v| v / 256.),
            })
        })
    }
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn landscape(&self, episode: u8, pattern: usize) -> Result<Option<Landscape>> {
        let Some(index) = self.sky_pattern(episode, [0x3534e0, 0x353540, 0x353570], pattern)?
        else {
            return Ok(None);
        };
        let row = self
            .object(0x353240, 28)?
            .nth(index)
            .ok_or("Invalid Kurenai landscape index")?;
        let textures = usize::from(row[20]);
        let rows = usize::from(row[21]);
        let repeats = usize::from(row[22]);
        if !(1..=2).contains(&textures) || rows == 0 || repeats > 127 {
            return Err("Invalid Kurenai panorama layout".into());
        }
        let slots = if row[23] == 0 { [1, 2] } else { [2, 1] };
        Ok(Some(Landscape {
            color: u32_le(row, 16)?.to_le_bytes().map(|v| f32::from(v) / 128.),
            alpha: sky::blend(row[24] >> 1),
            episode,
            origin: [
                u32_le(row, 0)? as i32 as f32,
                u32_le(row, 12)? as i32 as f32,
            ],
            size: [u32_le(row, 8)? as i32 as f32, u32_le(row, 4)? as i32 as f32],
            slots: slots[..textures].to_vec(),
            rows,
            repeats,
        }))
    }
}
