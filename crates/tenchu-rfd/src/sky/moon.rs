use crate::effects::Point;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Billboard {
    pub origin: [f32; 3],
    pub extent: f32,
    pub color: u32,
}

impl Billboard {
    pub fn update(
        &mut self,
        kind: u16,
        eye: [f32; 3],
        visible: bool,
        opening: bool,
    ) -> Result<u32> {
        let (origin, extent, color) = match kind {
            3 => {
                if !visible {
                    return Ok(0);
                }
                let [x, y, z] = eye;
                if opening {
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
