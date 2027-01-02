use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn releaseEffect(&self, effect: i32) {
        if (effect != 0) && (self.i32(data::activeEffects) != 0) {
            self.put_u16(effect + field::Effect_id, 0);
            self.put_i32(
                data::effectSlots + (self.i8(effect + field::Effect_slot) as i32) * 4,
                0,
            );
            self.put_i32(
                data::activeEffects,
                self.i32(data::activeEffects).wrapping_sub(1),
            );
        }
    }
    pub(crate) fn effectRandom(&self, low: f32, high: f32) -> f32 {
        let result: f32 = low + self.particle_random() * (high - low);
        result
    }
}
