use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn endStruggle(&self, actor: i32) {
        self.setActorYaw(
            actor,
            self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
        );
        self.playMotion(actor, 190, 0);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!64) as u32));
        };
        self.put_i16(actor + field::Actor_actionStep, 5);
    }
    pub(crate) fn actor84Grab66(&self, actor: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        if ((((self.i16(actor + field::Actor_actionStep) as i32) != 0)
            && ((self.i16(actor + field::Actor_actionStep) as i32) != 5))
            && ((self.i16(victim + field::Actor_actionStep) as i32) > 1))
            && (((self.i16(victim + field::Actor_actionStep) as i32) == 4)
                || (self.i32(victim + field::Actor_action) != 67))
        {
            self.endStruggle(actor);
            return;
        }
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    if self.i32(victim + field::Actor_action) != 67 {
                        self.endStruggle(actor);
                        return;
                    }
                    if (self.i16(victim + field::Actor_actionStep) as i32) == 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.wrapAngle(
                            self.f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.linkActors(actor, victim);
                    self.playMotion(actor, 186, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 | 3 | 4 => {
                    if self.motionEnded(actor) != 0 {
                        self.setActorYaw(
                            actor,
                            self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        self.playMotion(actor, 188, 0);
                    }
                    break 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor84Grabbed67(&self, actor: i32) {
        let mut round: i32 = 0;
        let mut presses: i16 = 0;
        let mut roll: i16 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        if (((self.i16(actor + field::Actor_actionStep) as i32) > 1)
            && ((self.i16(actor + field::Actor_actionStep) as i32) <= 3))
            && (self.i32(attacker + field::Actor_action) != 66)
        {
            self.playPartnerMotion(actor, 191, 0);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!64) as u32));
            };
            self.put_i16(actor + field::Actor_actionStep, 4);
            return;
        }
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.faceGrabAttacker(actor, attacker, 187, 0);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(actor + field::Actor_strugglePresses, 0);
                    self.linkActors(attacker, actor);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.startKillCamera(attacker, actor, 70);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playPartnerMotion(actor, 189, 0);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if (self.u32(actor + field::Actor_pressed) & 0xf000) != 0 {
                        self.put_i16(
                            actor + field::Actor_strugglePresses,
                            self.i16(actor + field::Actor_strugglePresses)
                                .wrapping_add(1),
                        );
                    }
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        self.setActorAction(actor, 32);
                        break 'cases1;
                    }
                    if (self.motionEnded(actor) != 0)
                        && ((({
                            let place = actor + field::Actor_actionTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            % 2)
                            == 0)
                    {
                        round = (self.i16(actor + field::Actor_actionTimer) as i32) / 2;
                        if (self.i16(actor + field::Actor_strugglePresses) as i32) <= 4 {
                            presses = 0;
                        } else if (self.i16(actor + field::Actor_strugglePresses) as i32) <= 9 {
                            presses = 1;
                        } else if (self.i16(actor + field::Actor_strugglePresses) as i32) < 20 {
                            presses = 2;
                        } else {
                            presses = 3
                        }
                        roll = self.randomBelow(100) as i16;
                        if (roll as i32)
                            < (self.i16((data::struggleChance + round * 8) + (presses as i32) * 2)
                                as i32)
                        {
                            self.playPartnerMotion(actor, 191, 0);
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        } else {
                            self.playPartnerMotion(actor, 189, 0);
                        }
                    }
                    break 'cases1;
                }
                4 => {
                    self.unlinkActors(actor);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor84Leap(&self, actor: i32) {
        let mut time: f32 = 0.0f32;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 4 | 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 16);
                    };
                    self.setActorMode(actor, 9);
                    self.playMotion(actor, 84, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        self.setActorYaw(
                            actor,
                            self.yawBetween(
                                (self.i32(actor + field::Actor_target) + 80)
                                    + field::Actor_collisionCenter,
                                (actor + 80) + field::Actor_collisionCenter,
                            ),
                        );
                    }
                    self.put_f32(actor + field::Actor_slideSpeed, 6.0f32);
                    self.put_f32(actor + field::Actor_velocityY, 7.0f32);
                    self.put_f32(actor + field::Actor_gravity, 0.019999999552965164f32);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_f32(
                        actor + field::Actor_slideAngle,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    self.moveActorForward(
                        actor,
                        self.f32(actor + field::Actor_slideAngle),
                        self.f32(actor + field::Actor_slideSpeed),
                    );
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 85, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 64);
                        };
                        self.put_f32(actor + field::Actor_slideSpeed, 12.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                2 => {
                    if self.landed(actor) != 0 {
                        self.playMotion(actor, 86, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.put_f32(actor + field::Actor_velocityY, 0.0f32);
                        self.put_f32(actor + field::Actor_gravity, 0.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        break 'cases1;
                    }
                    time = self.i16(actor + field::Actor_actionTimer) as f32;
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        time = time * 1.2000000476837158f32;
                    }
                    self.put_f32(
                        (actor + field::Actor_displacement) + field::Vec4_y,
                        -(self.f32(actor + field::Actor_velocityY)
                            - (time * (self.f32(actor + field::Actor_gravity) * time))),
                    );
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        self.i16(actor + field::Actor_actionTimer).wrapping_add(1),
                    );
                    self.moveActorForward(
                        actor,
                        self.f32(actor + field::Actor_slideAngle),
                        self.f32(actor + field::Actor_slideSpeed),
                    );
                    match self.i16(actor + field::Actor_actionSubstep) as i32 {
                        0 => {
                            if self.f32((actor + field::Actor_displacement) + field::Vec4_y)
                                > 0.0f32
                            {
                                {
                                    let place = actor + field::Actor_statusFlags;
                                    self.put_u64(place, self.u64(place) | 64);
                                };
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                            }
                        }
                        _ => {}
                    }
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
                            self.setActorAction(actor, 5);
                            self.playMotion(actor, 8, 4);
                        } else {
                            self.playMotion(actor, 0, 4);
                            self.put_i16(
                                actor + field::Actor_actionTimer,
                                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    25
                                } else {
                                    30
                                }) as i16,
                            );
                            self.put_i16(actor + field::Actor_actionStep, 4);
                        }
                    }
                }
                4 => {
                    self.turnTowardTarget(actor);
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.blendToIdle(actor, 2, 2);
                    }
                }
                _ => {}
            }
        }
    }
}
