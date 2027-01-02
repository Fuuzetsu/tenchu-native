use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor01Slide(&self, actor: i32) {
        let mut turn: f32 = 0.0f32;
        let mut steerAngle: f32 = 0.0f32;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.put_i16(actor + field::Actor_stance, 3);
                    self.playMotion(actor, 9, 4);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 24.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.9800000190734863f32);
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        }) as i16,
                    );
                    self.createEffect(53, 0, 0, actor, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                1 => {
                    if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                        if !(self.tryStealthOrAction55(actor) != 0) {
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & ((!2) as u64));
                            };
                            self.setActorAction(actor, 52);
                        }
                        return;
                    }
                    if (({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0)
                        || ((self.u32(actor + field::Actor_recentPresses) & 0) != 0)
                    {
                        self.playMotion(actor, 10, 2);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_f32(actor + field::Actor_slideSpeed, 20.0f32);
                        self.put_f32(actor + field::Actor_slideDecay, 0.9300000071525574f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        turn = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        if (turn as f32).abs() > (135.0f32 * 0.01745329238474369f32) {
                            break 'cases1;
                        }
                        if turn <= (-2.0f32 * 0.01745329238474369f32) {
                            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                                self.setActorAction(actor, 17);
                                break 'cases1;
                            }
                            steerAngle = -2.0f32 * 0.01745329238474369f32;
                        } else if turn >= (2.0f32 * 0.01745329238474369f32) {
                            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                                self.setActorAction(actor, 18);
                                break 'cases1;
                            }
                            steerAngle = 2.0f32 * 0.01745329238474369f32;
                        } else {
                            steerAngle = turn
                        }
                        self.setActorYaw(
                            actor,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    + steerAngle,
                            ),
                        );
                    }
                }
                2 => {
                    if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                        turn = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        if turn <= (-2.0f32 * 0.01745329238474369f32) {
                            self.setActorAction(actor, 17);
                        } else if turn >= (2.0f32 * 0.01745329238474369f32) {
                            self.setActorAction(actor, 18);
                        }
                        break 'cases1;
                    }
                    if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                        if !(self.tryStealthOrAction55(actor) != 0) {
                            self.setActorAction(actor, 51);
                        }
                        return;
                    }
                    if (self.motionEnded(actor) != 0)
                        || ((self.u32(actor + field::Actor_recentPresses) & 512) != 0)
                    {
                        self.playMotion(actor, 106, 4);
                        self.setActorAction(actor, 8);
                        return;
                    }
                }
                _ => {}
            }
        }
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_slideSpeed),
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(
                place,
                self.f32(place) * self.f32(actor + field::Actor_slideDecay),
            );
        };
    }
    pub(crate) fn actor05Slide(&self, actor: i32) {
        let mut turn: f32 = 0.0f32;
        let mut steerAngle: f32 = 0.0f32;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.put_i16(actor + field::Actor_stance, 3);
                    self.playMotion(actor, 9, 4);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 18.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.9800000190734863f32);
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        }) as i16,
                    );
                    self.createEffect(53, 0, 0, actor, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                1 => {
                    if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                        if !(self.tryStealthOrAction55(actor) != 0) {
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & ((!2) as u64));
                            };
                            self.setActorAction(actor, 52);
                        }
                        return;
                    }
                    if (({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0)
                        || ((self.u32(actor + field::Actor_recentPresses) & 1024) != 0)
                    {
                        self.playMotion(actor, 10, 2);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_f32(actor + field::Actor_slideSpeed, 13.0f32);
                        self.put_f32(actor + field::Actor_slideDecay, 0.9300000071525574f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        turn = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        if (turn as f32).abs() > (135.0f32 * 0.01745329238474369f32) {
                            break 'cases1;
                        }
                        if turn <= (-2.0f32 * 0.01745329238474369f32) {
                            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                                self.setActorAction(actor, 17);
                                break 'cases1;
                            }
                            steerAngle = -2.0f32 * 0.01745329238474369f32;
                        } else if turn >= (2.0f32 * 0.01745329238474369f32) {
                            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                                self.setActorAction(actor, 18);
                                break 'cases1;
                            }
                            steerAngle = 2.0f32 * 0.01745329238474369f32;
                        } else {
                            steerAngle = turn
                        }
                        self.setActorYaw(
                            actor,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    + steerAngle,
                            ),
                        );
                    }
                }
                2 => {
                    if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                        turn = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        if turn <= (-2.0f32 * 0.01745329238474369f32) {
                            self.setActorAction(actor, 17);
                        } else if turn >= (2.0f32 * 0.01745329238474369f32) {
                            self.setActorAction(actor, 18);
                        }
                        break 'cases1;
                    }
                    if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                        if !(self.tryStealthOrAction55(actor) != 0) {
                            self.setActorAction(actor, 51);
                        }
                        return;
                    }
                    if (self.motionEnded(actor) != 0)
                        || ((self.u32(actor + field::Actor_recentPresses) & 512) != 0)
                    {
                        self.playMotion(actor, 106, 4);
                        self.setActorAction(actor, 8);
                        return;
                    }
                }
                _ => {}
            }
        }
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_slideSpeed),
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(
                place,
                self.f32(place) * self.f32(actor + field::Actor_slideDecay),
            );
        };
    }
}
