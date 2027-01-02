use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn turnForMovement(&self, actor: i32, limit: f32, starting: i32) {
        let mut turn: f32 = 0.0f32;
        let angle: f32 = self.wrapAngle(
            self.f32(actor + field::Actor_travelYaw)
                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
        );
        if angle <= -limit {
            turn = -limit;
        } else if angle >= limit {
            turn = limit;
        } else {
            turn = angle;
            self.put_i16(actor + field::Actor_actionStep, 3);
            if starting != 0 {
                self.put_i16(actor + field::Actor_facingTravel, 1);
            }
        }
        self.turnActor(actor, turn);
    }
}
