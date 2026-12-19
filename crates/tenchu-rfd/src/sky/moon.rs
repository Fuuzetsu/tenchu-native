use crate::{effects::Point, host::Memory};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    eye: [f32; 4],
    player_x: f32,
    suspended: u32,
    cutscene: u32,
    cut: u32,
    event: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Billboard {
    pub origin: [f32; 3],
    pub extent: f32,
    pub color: u32,
}

impl Billboard {
    pub fn update(&mut self, ram: &Memory<'_>, kind: u32, address: u32) -> Result<u32> {
        let (origin, extent, color) = match kind {
            3 => {
                let scene: Scene = ram.read(address)?;
                if scene.player_x >= 10500. || scene.suspended != 0 {
                    return Ok(0);
                }
                let [x, y, z, _] = scene.eye;
                if scene.cutscene != 0 && scene.cut == 0 && scene.event == 0 {
                    ([7746.768, -3405.2195, -7706.836], 1600., 0xff808080)
                } else {
                    ([x - 4000., y - 4000., z + 4000.], 237., 0xff808080)
                }
            }
            13 => ([-3600., -4200., 3000.], 200., 0xff808080),
            29 => ([-10000., -5600., 2900.], 1000., 0x40808080),
            30 => ([-1693., -6112., 1243.], 1600., 0x40808080),
            _ => return Err("Invalid RFD moon task".into()),
        };
        *self = Self {
            origin,
            extent,
            color,
        };
        Ok(1)
    }

    pub fn points(&self) -> [Point; 4] {
        std::array::from_fn(|i| Point {
            position: [
                if i & 1 == 0 {
                    -self.extent
                } else {
                    self.extent
                },
                if i & 2 == 0 {
                    -self.extent
                } else {
                    self.extent
                },
                0.,
            ],
            color: self.color,
            uv: [
                if i & 1 == 0 { 1. } else { 255. },
                if i & 2 == 0 { 1. } else { 255. },
            ]
            .map(|v| v / 256.),
        })
    }
}
