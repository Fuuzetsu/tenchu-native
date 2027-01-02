use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn wallJump30(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!320) as u64));
                    };
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    self.put_f32(
                        actor + field::Actor_aimYaw,
                        self.addYaw(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            3.1415927410125732f32,
                        ),
                    );
                    self.put_i16(actor + field::Actor_jumpType, 9);
                    self.put_i32(actor + field::Actor_jump, data::wallJumpSpec30);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_f32(actor + field::Actor_velocityY, 0.0f32);
                    self.put_f32(actor + field::Actor_slideSpeed, -9.0f32);
                    self.playMotion(actor, 99, 8);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_slideAngle,
                        self.f32(actor + field::Actor_aimYaw),
                    );
                    self.put_i16(actor + field::Actor_moveTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if ({
                        let place = actor + field::Actor_moveTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 5
                    {
                        self.put_i16(actor + field::Actor_actionStep, 5);
                        break 'cases1;
                    }
                    if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                        self.put_f32(
                            actor + field::Actor_velocityY,
                            self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_lift),
                        );
                        self.put_f32(actor + field::Actor_slideSpeed, -1.0f32);
                        self.playMotion(actor, 80, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 81, 0);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.motionEnded(actor) != 0 {
                        if (((self.u64(actor + field::Actor_statusFlags) & 0x20000) != 0)
                            || !((self.u64(actor + field::Actor_statusFlags) & 1024) != 0))
                            || ((self.u64(actor + field::Actor_statusFlags) & 0x10000) != 0)
                        {
                            self.put_i16(actor + field::Actor_actionStep, 5);
                        } else {
                            self.put_i16(actor + field::Actor_actionStep, 1);
                        }
                    }
                    break 'cases1;
                }
                5 => {
                    if self.landed(actor) != 0 {
                        self.put_i16(actor + field::Actor_stance, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.playMotion(actor, 73, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        return;
                    }
                    self.tryFallingAttack(actor);
                    break 'cases1;
                }
                6 => {
                    if self.tryPlayerLandingAction(actor) != 0 {
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.returnToIdle(actor, 2);
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        self.moveJump30(actor);
    }
}
