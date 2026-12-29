//! Texture packets are built when the background reaches model display.
//! Their phases and frame-water random draws therefore follow visible
//! resident slots, including the late group, even without a host renderer.
use std::f32::consts::PI;
use tenchu_assets::kurenai::{
    scenery::{Chunk, Layout, Model, Residency},
    ui::{Blend, Quad, SOLID},
};

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Animations {
    slots: [Animation; 24],
    water: [Vec<WaterRow>; 24],
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Animation {
    pub frame: i16,
    pub phase: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WaterRow {
    /// Left and right source endpoints in 512 by 224 framebuffer pixels.
    pub uv: [[f32; 2]; 2],
}

impl Animations {
    pub fn install(&mut self, model: &Model) {
        let i = usize::from(model.model);
        self.slots[i] = Animation::default();
        self.water[i].clear();
    }

    /// Pass a zero background mask when glbFadeAlpha == 128. Either pause
    /// or glbTSK_StepRunTRG freezes UV clocks but not the water pass.
    pub fn tick(
        &mut self,
        layout: &Layout,
        resident: &Residency,
        mask: u32,
        paused: bool,
        mut random: impl FnMut(i32) -> i32,
    ) {
        for rows in &mut self.water {
            rows.clear();
        }
        for model in layout.visible_models(resident, mask) {
            let i = usize::from(model.model);
            self.slots[i].advance(model.material, model.flags, model.speed, paused);
            if model.flags & 0x80000000 != 0 {
                frame_water(&mut self.water[i], 112, 16, 6, &mut random);
            }
        }
    }

    pub fn get(&self, model: u8) -> Animation {
        self.slots
            .get(usize::from(model))
            .copied()
            .unwrap_or_default()
    }

    /// One horizontal textured line per scanline in the 128 by 112 stage
    /// accumulation buffer. Empty for hidden or dry models.
    pub fn water(&self, model: u8) -> &[WaterRow] {
        self.water
            .get(usize::from(model))
            .map_or(&[], Vec::as_slice)
    }
}

impl Animation {
    fn advance(&mut self, material: u16, flags: u32, speed: f32, paused: bool) {
        match material {
            8..=11 if flags & 0x40000000 != 0 => {
                let factor = match self.frame {
                    ..180 => 1.,
                    180..300 => (PI * f32::from(self.frame - 180) / 120.).cos(),
                    300..420 => -1.,
                    420..480 => -(PI * f32::from(self.frame - 420) / 60.).cos(),
                    _ => {
                        self.frame = 0;
                        1.
                    }
                };
                if !paused {
                    self.phase += speed * factor;
                    self.frame += 1;
                }
            }
            8..=11 if !paused => self.phase += speed,
            12..=15 if !paused => self.frame = self.frame.wrapping_add(1),
            _ => (),
        }
    }

    /// Source draw order for the chunk's single animated SMP texture.
    /// Destination and UV endpoints are texture pixels. Both scroll layers
    /// require a repeating sampler, with the second added at half opacity.
    pub fn quads(self, chunk: &Chunk, size: [u32; 2]) -> Vec<Quad> {
        let Some(page) = chunk.batches.first().and_then(|batch| batch.texture) else {
            return Vec::new();
        };
        let [w, h] = size.map(|n| n as i32);
        if !(1..=256).contains(&w) || !(1..=256).contains(&h) {
            return Vec::new();
        }
        let xy = [0., 0., w as f32, h as f32];
        let clear = |alpha| Quad::rect(SOLID, xy, [0.; 4], [0, 0, 0, alpha], Blend::Opaque);
        let mut result = Vec::new();
        match chunk.material {
            8..=11 => {
                let wave = chunk.flags & 0x40000000 != 0;
                let (width, height) = (w as f32, h as f32);
                let index = self.phase as i32;
                let fraction = self.phase - index as f32;
                let phase = (index & (h - 1)) as f32 + fraction;
                let fixed = |v: f32| (v * 16.) as i32 as f32 / 16.;
                let blend = if wave {
                    result.push(clear(128));
                    Blend::Add
                } else {
                    Blend::Opaque
                };
                result.push(Quad::rect(
                    page,
                    xy,
                    [
                        0.,
                        fixed(height - phase),
                        width - 1.,
                        fixed(2. * height - 1. - phase),
                    ],
                    [128; 4],
                    blend,
                ));
                let v = if wave {
                    phase
                } else {
                    0.25 * ((index & (h * 4 - 1)) as f32 + fraction)
                };
                let u = (w >> 1) as f32;
                result.push(Quad::rect(
                    page,
                    xy,
                    [u, fixed(v), width + u - 1., fixed(v + height)],
                    [128, 128, 128, 64],
                    Blend::Add,
                ));
            }
            12..=15 => {
                let [tw, th] = chunk.pattern.map(|n| (n & 255) as i32);
                let rate = i32::from(chunk.speed as i32 as i16);
                if tw == 0 || th == 0 || rate == 0 {
                    return Vec::new();
                }
                let columns = w / tw;
                let rows = h / th;
                let count = columns * rows;
                if count == 0 {
                    return Vec::new();
                }
                result.push(clear(0));
                let mut tile = (i32::from(self.frame) / rate) % count;
                for row in 0..rows {
                    for column in 0..columns {
                        let (x, y) = (column * tw, row * th);
                        let (u, v) = (
                            (tw * (tile % columns)) as f32 + 0.5,
                            (th * (tile / columns)) as f32,
                        );
                        result.push(Quad::rect(
                            page,
                            [x, y, x + tw, y + th].map(|n| n as f32),
                            [u, v, u + (tw - 1) as f32, v + (th - 1) as f32],
                            [128; 4],
                            Blend::Opaque,
                        ));
                        tile = (tile + 1) % count;
                    }
                }
            }
            _ => (),
        }
        result
    }
}

/// Stage water uses (112,16,6), while the results screen changes these to
/// (224,7,2). Edge repairs occur after both vertical samples.
pub fn frame_water(
    rows: &mut Vec<WaterRow>,
    height: i32,
    range_x: i32,
    range_y: i32,
    mut random: impl FnMut(i32) -> i32,
) {
    rows.clear();
    let scale = 224. / height as f32;
    let half = range_y >> 1;
    for row in 0..height {
        let y = (row as f32 * scale) as i32;
        let mut bounds = [y + random(range_y) - half, y + random(range_y) - half];
        for v in &mut bounds {
            if *v < 2 {
                *v = random(half) + 1;
            } else if *v >= 224 {
                *v = 224 - random(half);
            }
        }
        rows.push(WaterRow {
            uv: [
                [random(range_x << 4) as f32 / 16., bounds[0] as f32],
                [
                    (0x1ff8 - random(range_x << 4)) as f32 / 16.,
                    bounds[1] as f32,
                ],
            ],
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_resets_even_when_paused_and_patterns_use_signed_frames() {
        let mut state = Animation {
            frame: 300,
            phase: 0.,
        };
        for _ in 300..420 {
            state.advance(9, 0x40000000, 0.5, false);
        }
        assert_eq!(state.phase, -60.);
        for _ in 420..480 {
            state.advance(9, 0x40000000, 0.5, false);
        }
        let end = state.phase;
        assert!(end < -60.49 && end > -60.51);
        state.advance(9, 0x40000000, 0.5, true);
        assert_eq!((state.frame, state.phase), (0, end));
        state.frame = i16::MAX;
        state.advance(12, 0, 5., false);
        assert_eq!(state.frame, i16::MIN);
    }

    #[test]
    fn water_repairs_low_and_high_samples_after_both_vertical_draws() {
        let mut rows = Vec::new();
        let mut sequence = Vec::new();
        frame_water(&mut rows, 112, 16, 6, |n| {
            sequence.push(n);
            n - 1
        });
        assert_eq!(rows.len(), 112);
        assert_eq!(rows[0].uv, [[15.9375, 2.], [495.5625, 2.]]);
        assert_eq!(rows[111].uv, [[15.9375, 222.], [495.5625, 222.]]);
        assert_eq!(&sequence[444..], &[6, 6, 3, 3, 256, 256]);
        sequence.clear();
        frame_water(&mut rows, 112, 16, 6, |n| {
            sequence.push(n);
            0
        });
        assert_eq!(&sequence[..6], &[6, 6, 3, 3, 256, 256]);
        assert_eq!(rows[0].uv, [[0., 1.], [511.5, 1.]]);
        assert_eq!(sequence.len(), 454);
    }
}
