//! Source random streams. Each gameplay draw takes the Timer 0 COUNT value
//! sampled at that call, independent of the presentation clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Random {
    seed: u32,
    // wtexcnt follows this four-draw stream across menu, mission and
    // results handoffs. A pause uses the fixed 96 tint without a draw.
    weapon_x: i16,
}

impl Random {
    pub fn add_seed(&mut self, seed: i32) {
        self.seed = self.seed.wrapping_add(seed as u32);
    }

    pub fn draw(&mut self, count: u16) -> i32 {
        self.seed = self
            .seed
            .wrapping_mul(1103515245)
            .wrapping_add(u32::from(count));
        (self.seed & 0x7fff_ffff) as i32
    }

    pub fn integer(&mut self, limit: i32, count: u16) -> i32 {
        limit.wrapping_mul(self.draw(count) & 0xffff) >> 16
    }

    pub fn fraction(&mut self, count: u16) -> f32 {
        0.00001525878 * (self.draw(count) & 0xffff) as f32
    }

    // modelListDisplay rolls all four corners before inspecting the first
    // request. This includes frames that only have 2D menu sprites.
    pub(crate) fn weapon_highlights(&mut self, timer: &mut dyn FnMut() -> u16) -> [u8; 4] {
        self.weapon_x = self.weapon_x.wrapping_sub(4);
        if self.weapon_x < -20 {
            self.weapon_x = 290;
        }
        std::array::from_fn(|_| 90 + self.integer(38, timer()) as u8)
    }

    pub fn weapon_x(self) -> i16 {
        self.weapon_x
    }
}

pub fn khaos(state: &mut u32) -> f32 {
    let quotient = *state / 127773;
    *state = 16807u32
        .wrapping_mul(*state - quotient * 127773)
        .wrapping_sub(2836 * quotient)
        & 0x7fff_ffff;
    *state as f32 * (1.0 / 2147483648.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additive_seeding_sign_and_overflow() {
        let mut r = Random::default();
        r.add_seed(i32::MAX);
        r.add_seed(-1);
        assert_eq!(r.draw(1234), 0x7c73_67f8);
        assert_eq!(r.seed, 0xfc73_67f8);
        assert_eq!(r.integer(65536, 65535), -11113);
        assert_eq!(r.draw(0), 0x3f77_864b);
        assert_eq!(
            r.fraction(1).to_bits(),
            (2032.0f32 * 0.00001525878).to_bits()
        );
    }

    #[test]
    fn effect_stream_masks_negative_intermediate() {
        let mut seed = 127773;
        let f = khaos(&mut seed);
        assert_eq!(seed, 0x7fff_f4ec);
        assert!(f > 0.99999 && f < 1.0);
    }

    #[test]
    fn sweep_wraps_after_five_initial_draws_and_then_every_78_lists() {
        let mut rng = Random::default();
        let mut draws = 0;
        for tick in 1..=84 {
            rng.weapon_highlights(&mut || {
                draws += 1;
                7
            });
            match tick {
                5 => assert_eq!(rng.weapon_x(), -20),
                6 | 84 => assert_eq!(rng.weapon_x(), 290),
                83 => assert_eq!(rng.weapon_x(), -18),
                _ => (),
            }
        }
        assert_eq!(draws, 336);
    }
}
