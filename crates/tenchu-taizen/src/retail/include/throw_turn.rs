use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn turnForThrow(&self, actor: i32, positive: i32) {
        match self.i16(actor + field::Actor_actionSubstep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_turned;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(actor + field::Actor_turnSpeed),
                    );
                };
                if (if positive != 0 {
                    (self.f32(actor + field::Actor_turned)
                        >= self.f32(actor + field::Actor_followUpYaw)) as i32
                } else {
                    (self.f32(actor + field::Actor_turned)
                        <= self.f32(actor + field::Actor_followUpYaw)) as i32
                }) != 0
                {
                    self.put_i16(actor + field::Actor_actionSubstep, 1);
                    {
                        let place = actor + field::Actor_turnSpeed;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(actor + field::Actor_followUpYaw)
                                    - self.f32(actor + field::Actor_turned)),
                        );
                    };
                }
                self.setActorYaw(
                    actor,
                    self.wrapAngle(
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                            + self.f32(actor + field::Actor_turnSpeed),
                    ),
                );
                {
                    let place = actor + field::Actor_turnSpeed;
                    self.put_f32(place, self.f32(place) * 0.800000011920929f32);
                };
            }
            _ => {}
        }
    }
    pub(crate) fn prepareThrowTurn(&self, actor: i32) {
        let mut direction: i32 = 0;
        self.put_i16(actor + field::Actor_actionSubstep, 0);
        self.put_f32(actor + field::Actor_turned, 0.0f32);
        self.put_f32(
            actor + field::Actor_followUpYaw,
            self.addYaw(
                self.f32(actor + field::Actor_followUpYaw),
                -self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            ),
        );
        if self.f32(actor + field::Actor_followUpYaw) < 0.0f32 {
            self.put_f32(
                actor + field::Actor_turnSpeed,
                -20.0f32 * 0.01745329238474369f32,
            );
            direction = 0;
        } else {
            self.put_f32(
                actor + field::Actor_turnSpeed,
                20.0f32 * 0.01745329238474369f32,
            );
            direction = 1;
        }
        self.put_i16(actor + field::Actor_throwTurn, direction as i16);
    }
}
