use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor105EvadeForward(&self, actor: i32) {
        self.evade(actor, 101);
    }
    pub(crate) fn actor102EvadeBack(&self, actor: i32) {
        self.evade(actor, 102);
    }
    pub(crate) fn actor102EvadeLeft(&self, actor: i32) {
        self.evade(actor, 103);
    }
    pub(crate) fn actor102EvadeRight(&self, actor: i32) {
        self.evade(actor, 104);
    }
    pub(crate) fn actor48Attack54(&self, actor: i32) {
        self.evadeAndAttack(actor, 102, 52, -1, 0);
    }
    pub(crate) fn actor106Attack56(&self, actor: i32) {
        self.evadeAndAttack(actor, 102, 53, -1, 0);
    }
    pub(crate) fn actor97Attack54(&self, actor: i32) {
        self.evadeAndAttack(actor, 102, 64, -1, 0);
    }
    pub(crate) fn actor97Attack55(&self, actor: i32) {
        self.evadeAndAttack(actor, 102, 65, -1, 0);
    }
    pub(crate) fn actor102Attack57(&self, actor: i32) {
        self.evadeAndAttack(actor, 102, 52, 55, 1);
    }
    pub(crate) fn actor105Attack55(&self, actor: i32) {
        self.evadeAndAttack(actor, 102, 52, 53, 1);
    }
    pub(crate) fn actor102Attack58(&self, actor: i32) {
        self.evadeAndAttack(
            actor,
            if (self.nextRandom() & 1) != 0 {
                103
            } else {
                104
            },
            51,
            -1,
            1,
        );
    }
    pub(crate) fn actor49Attack55(&self, actor: i32) {
        self.evadeAndAttack(
            actor,
            if (self.nextRandom() & 1) != 0 {
                103
            } else {
                104
            },
            64,
            65,
            0,
        );
    }
    pub(crate) fn actor50Attack55(&self, actor: i32) {
        self.evadeAndAttack(actor, 101, 51, 66, 0);
    }
    pub(crate) fn actor51Attack55(&self, actor: i32) {
        self.evadeAndAttack(actor, 101, 53, 66, 0);
    }
    pub(crate) fn evade(&self, actor: i32, motion: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, motion, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 10 {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!8) as u64));
                    };
                }
                if self.motionEnded(actor) != 0 {
                    self.returnToIdle(actor, 1);
                }
            }
            _ => {}
        }
        if !(self.isPlayer(actor) != 0)
            && ((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
        {
            self.turnTowardTarget(actor);
        }
    }
    pub(crate) fn evadeAndAttack(
        &self,
        actor: i32,
        motion: i32,
        mut action: i32,
        alternate: i32,
        fixed: i32,
    ) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, motion, 0);
                match motion {
                    101 => {
                        self.put_f32(actor + field::Actor_evadeAngle, 0.0f32);
                    }
                    102 => {
                        self.put_f32(actor + field::Actor_evadeAngle, 3.1415927410125732f32);
                    }
                    103 => {
                        self.put_f32(actor + field::Actor_evadeAngle, -1.5707963705062866f32);
                    }
                    104 => {
                        self.put_f32(actor + field::Actor_evadeAngle, 1.5707963705062866f32);
                    }
                    _ => {}
                }
                self.put_f32(actor + field::Actor_evadeSpeed, 12.0f32);
                self.put_i16(actor + field::Actor_fixedEvade, fixed as i16);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if !(self.i16(actor + field::Actor_fixedEvade) != 0)
                    && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 11)
                {
                    self.moveActorForward(
                        actor,
                        self.addYaw(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            self.f32(actor + field::Actor_evadeAngle),
                        ),
                        self.f32(actor + field::Actor_evadeSpeed),
                    );
                    {
                        let place = actor + field::Actor_evadeSpeed;
                        self.put_f32(place, self.f32(place) * 0.9599999785423279f32);
                    };
                }
                if self.motionEnded(actor) != 0 {
                    if self.i32(actor + field::Actor_target) != 0 {
                        self.setActorYaw(
                            actor,
                            self.yawBetween(
                                (self.i32(actor + field::Actor_target) + 80)
                                    + field::Actor_collisionCenter,
                                (actor + 80) + field::Actor_collisionCenter,
                            ),
                        );
                    }
                    action = if alternate == -1 {
                        action
                    } else if (self.nextRandom() & 1) != 0 {
                        action
                    } else {
                        alternate
                    };
                    if action == 66 {
                        if !(self.tryPlayerGrab(actor) != 0) {
                            self.returnToIdle(actor, 1);
                        }
                    } else {
                        self.setActorAction(actor, action);
                    }
                    return;
                }
            }
            _ => {}
        }
        if !(self.isPlayer(actor) != 0)
            && ((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
        {
            self.turnTowardTarget(actor);
        }
    }
    pub(crate) fn moveEvade(&self, actor: i32) {
        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 11 {
            self.moveActorForward(
                actor,
                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                self.f32(actor + field::Actor_evadeSpeed),
            );
            {
                let place = actor + field::Actor_evadeSpeed;
                self.put_f32(place, self.f32(place) * 0.9599999785423279f32);
            };
        }
    }
    pub(crate) fn enemyEvadeForward(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_f32(actor + field::Actor_evadeSpeed, 12.0f32);
            }
            1 => {
                self.moveEvade(actor);
            }
            _ => {}
        }
        self.evade(actor, 101);
        if (self.u32(actor + field::Actor_commands) & 256) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                self.setActorAction(actor, 22);
            }
        } else if ((self.u32(actor + field::Actor_commands) & 2) != 0)
            && ((self.u32(actor + field::Actor_inputFlags) & 16) != 0)
        {
            self.setActorAction(actor, 52);
        }
    }
    pub(crate) fn enemyEvadeBack(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_f32(actor + field::Actor_evadeSpeed, -12.0f32);
            }
            1 => {
                self.moveEvade(actor);
            }
            _ => {}
        }
        self.evade(actor, 102);
        if (((self.u32(actor + field::Actor_commands) & 1) != 0)
            && ((self.u32(actor + field::Actor_inputFlags) & 64) != 0))
            && (self.hasActorAction(actor, 53) != 0)
        {
            self.setActorAction(actor, 53);
        }
    }
    pub(crate) fn sidestepEnemy(&self, actor: i32, motion: i32, offset: f32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_f32(actor + field::Actor_evadeSpeed, 12.0f32);
            }
            1 => {
                self.turnToLock(actor, 12.0f32 * 0.01745329238474369f32);
                if self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 11 {
                    self.moveActorForward(
                        actor,
                        self.addYaw(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            offset,
                        ),
                        self.f32(actor + field::Actor_evadeSpeed),
                    );
                    {
                        let place = actor + field::Actor_evadeSpeed;
                        self.put_f32(place, self.f32(place) * 0.9599999785423279f32);
                    };
                }
            }
            _ => {}
        }
        self.evade(actor, motion);
    }
    pub(crate) fn enemyEvadeLeft(&self, actor: i32) {
        self.sidestepEnemy(actor, 103, -1.5707963705062866f32);
    }
    pub(crate) fn enemyEvadeRight(&self, actor: i32) {
        self.sidestepEnemy(actor, 104, 1.5707963705062866f32);
    }
    pub(crate) fn playerEvade(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.put_f32(
                        actor + field::Actor_travelYaw,
                        self.f32(actor + field::Actor_moveYaw),
                    );
                    if self.i32(actor + field::Actor_lockedTarget) != 0 {
                        self.playMotion(actor, 4, 4);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.resetAttackTimer(
                        actor,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            8
                        } else {
                            10
                        }) as i16,
                    );
                    if self.tryJumpSpecial(actor) != 0 {
                        return;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_f32(
                        actor + field::Actor_aimYaw,
                        self.wrapAngle(
                            self.f32(actor + field::Actor_travelYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    if ((-3.1415927410125732f32 / 4.0f32) < self.f32(actor + field::Actor_aimYaw))
                        && (self.f32(actor + field::Actor_aimYaw)
                            < (3.1415927410125732f32 / 4.0f32))
                    {
                        motion = 101;
                        self.put_f32(actor + field::Actor_evadeSpeed, 12.0f32);
                        self.put_i16(actor + field::Actor_evadeRecovery, 1);
                    } else if ((3.1415927410125732f32 / 4.0f32)
                        <= self.f32(actor + field::Actor_aimYaw))
                        && (self.f32(actor + field::Actor_aimYaw)
                            < ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
                    {
                        motion = 104;
                        self.put_f32(actor + field::Actor_evadeSpeed, 12.0f32);
                        self.put_i16(actor + field::Actor_evadeRecovery, 1);
                    } else if (((-3.0f32 * 3.1415927410125732f32) / 4.0f32)
                        < self.f32(actor + field::Actor_aimYaw))
                        && (self.f32(actor + field::Actor_aimYaw)
                            <= (-3.1415927410125732f32 / 4.0f32))
                    {
                        motion = 103;
                        self.put_f32(actor + field::Actor_evadeSpeed, 12.0f32);
                        self.put_i16(actor + field::Actor_evadeRecovery, 1);
                    } else {
                        motion = 102;
                        self.put_f32(actor + field::Actor_evadeSpeed, 12.0f32);
                        self.put_i16(actor + field::Actor_evadeRecovery, 1);
                    }
                    self.playMotion(actor, motion, 4);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnToLock(actor, 6.0f32 * 0.01745329238474369f32);
                    if (((((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0)
                        && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0))
                        && (self.isPlayer(actor) != 0))
                        && (self.tryStealthKill(actor) != 0)
                    {
                        return;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 10 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & ((!8) as u64));
                        };
                        if self.checkGrabInput(actor) != 0 {
                            return;
                        }
                        if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                            self.playMotion(actor, 106, 4);
                            self.setActorAction(actor, 8);
                            return;
                        }
                        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                            if !(self.tryStealthOrAction55(actor) != 0) {
                                self.setActorAction(actor, 51);
                            }
                            return;
                        }
                        if self.tryJumpSpecial(actor) != 0 {
                            return;
                        }
                        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                            if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                    self.setActorAction(actor, 11);
                                    return;
                                }
                                self.setActorAction(actor, 21);
                                return;
                            }
                            if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                                self.setActorAction(actor, 20);
                                return;
                            }
                            self.setActorAction(actor, 19);
                            return;
                        }
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 12 {
                        self.moveActorForward(
                            actor,
                            self.wrapAngle(
                                self.f32(actor + field::Actor_aimYaw)
                                    + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            ),
                            self.f32(actor + field::Actor_evadeSpeed),
                        );
                        {
                            let place = actor + field::Actor_evadeSpeed;
                            self.put_f32(place, self.f32(place) * 0.9599999785423279f32);
                        };
                    }
                    if self.i32(actor + field::Actor_motion) == 101 {
                        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                            if self.hasActorAction(actor, 52) != 0 {
                                self.setActorAction(actor, 52);
                                return;
                            }
                        } else if ((self.u32(actor + field::Actor_recentPresses) & 1024) != 0)
                            && (self.hasActorAction(actor, 111) != 0)
                        {
                            self.setActorAction(actor, 111);
                            return;
                        }
                    }
                    if self.motionEnded(actor) != 0 {
                        self.returnToIdle(
                            actor,
                            self.i16(actor + field::Actor_evadeRecovery) as i32,
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.turnToLock(actor, 24.0f32 * 0.01745329238474369f32) != 1 {
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
