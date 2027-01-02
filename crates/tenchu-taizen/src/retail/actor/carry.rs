use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn limitCarryTurn(&self, turn: f32) -> f32 {
        if turn <= -(5.0f32 * 0.01745329238474369f32) {
            return -(5.0f32 * 0.01745329238474369f32);
        }
        if turn >= (5.0f32 * 0.01745329238474369f32) {
            return 5.0f32 * 0.01745329238474369f32;
        }
        turn
    }
    pub(crate) fn separateFromCarrier(&self, actor: i32, attacker: i32) {
        let position: i32 = actor + field::Actor_position;
        self.storeVector(position, attacker + field::Actor_position);
        self.moveActorForward(
            actor,
            self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
            1.0f32,
        );
        self.put_i16(actor + field::Actor_actionStep, 12);
    }
}
