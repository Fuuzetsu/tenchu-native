//! Storm illumination and the short lightning strike from the Izu effect.
mod bridge;
mod draw;
mod izu;

use crate::{effects::View, math::wrap, random::Random};
pub(crate) use bridge::Lightning;
use glam::Vec3;
use std::f32::consts::TAU;

#[derive(serde::Serialize, serde::Deserialize)]
struct Storm {
    source: u32,
    #[serde(with = "serde_big_array::BigArray")]
    points: [Vec3; 40],
    odd: bool,
    intensity: i16,
    delay: u16,
}

struct Sound {
    id: u16,
    levels: [u16; 2],
}

impl Storm {
    fn new(source: u32) -> Self {
        Self {
            source,
            points: [Vec3::ZERO; 40],
            odd: false,
            intensity: 10,
            delay: 0,
        }
    }

    fn tick(&mut self, origin: Vec3, height: impl FnOnce(Vec3) -> f32, rng: &mut Random) {
        if self.odd {
            let ground = height(origin);
            let angle = wrap((rng.unit() - 0.5) * TAU);
            let x = origin.x + (rng.unit() * 1500. + 1500.) * angle.cos();
            let z = origin.z + (rng.unit() * 1500. + 1500.) * angle.sin();
            let y = ground - 1400. - rng.unit() * 300.;
            self.points[0] = Vec3::new(x, y, z);
            for i in 1..40 {
                let mut p = self.points[i - 1];
                p.x += (rng.unit() - 0.5) * 48.;
                p.z += (rng.unit() - 0.5) * 48.;
                p.y += rng.unit() * 48.;
                self.points[i] = p;
            }
            self.intensity += if rng.unit() < 0.5 { -1 } else { 1 };
            self.intensity = self.intensity.clamp(0, 29);
        }
        self.odd = !self.odd;
        self.delay = self.delay.saturating_sub(1);
    }

    fn sound(&mut self, close_up: bool, rng: &mut Random) -> Option<Sound> {
        if self.intensity != 1 || self.delay != 0 {
            return None;
        }
        let pan = rng.below(8191) as u16;
        let id = 3022 + rng.below(2) as u16;
        let levels = if close_up {
            [pan, pan / 2]
        } else {
            [rng.below(32767) as u16, rng.below(32767) as u16]
        };
        self.delay = 300;
        Some(Sound { id, levels })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stereo_thunder_consumes_pan_even_with_independent_channels() {
        for (close, levels, seed) in [
            (true, [5332, 2666], 0x1c9d9bbb),
            (false, [23259, 26121], 0xe60a000d),
        ] {
            let mut rng = Random(0x1979);
            let mut storm = Storm::new(0);
            storm.intensity = 1;
            let sound = storm.sound(close, &mut rng).unwrap();
            assert_eq!(sound.id, 3022);
            assert_eq!(sound.levels, levels);
            assert!(storm.sound(close, &mut rng).is_none());
            assert_eq!(rng.0, seed);
        }
    }

    #[test]
    fn flash_tracks_the_camera_and_fades_at_the_horizon() {
        let mut view = View::new(crate::math::IDENTITY, crate::math::IDENTITY);
        let mut storm = Storm::new(0);
        storm.intensity = 1;
        storm.points.fill(Vec3::splat(5000.));
        storm.draw(&mut view, false);
        assert_eq!(view.offsets, [0]);
        let vertices = &view.words[22..];
        assert_eq!(f32::from_bits(vertices[2 * 7 + 1]), 240.);
        assert_eq!(vertices[4], 0x80ffffff);
        assert_eq!(vertices[2 * 7 + 4], 0xffffff);
    }
}
