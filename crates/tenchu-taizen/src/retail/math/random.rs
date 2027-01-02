use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn seedRandom(&self, seed: u32) {
        self.put_u32(data::randomState, seed);
        self.put_u32(data::randomCalls, 0);
    }
    pub(crate) fn randomFraction(&self) -> f32 {
        1.5258779967552982e-05f32 * ((self.nextRandom() & 0xffff) as f32)
    }
    pub(crate) fn randomBelow(&self, limit: i32) -> i32 {
        ((limit as i32).wrapping_mul(self.nextRandom() & 0xffff) as i32).wrapping_shr(16)
    }
    pub(crate) fn nextRandom(&self) -> i32 {
        let mut mask: u32 = 0;
        let mut result: i32 = 0;
        let multiplier: u32 = 0x41c64e6d;
        let mut state: u32 = self.u32(data::randomState);
        state = (state as u32).wrapping_mul(multiplier);
        mask = 0x7fffffff;
        state = (state as u32).wrapping_add(0x3039);
        result = (mask & state) as i32;
        self.put_u32(data::randomState, state);
        self.put_u32(
            data::randomCalls,
            self.u32(data::randomCalls).wrapping_add(1),
        );
        result
    }
}
