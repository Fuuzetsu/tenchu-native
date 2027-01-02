use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkPatrolInput(&self, actor: i32) -> i32 {
        if self.tryEnemyJump(actor) != 0 {
            return 1;
        }
        (self.tryPatrolMove(actor) != 0) as i32
    }
    pub(crate) fn checkCombatInput(&self, actor: i32) -> i32 {
        if self.tryEnemyAttack(actor) != 0 {
            return 1;
        }
        if self.tryEnemyJump(actor) != 0 {
            return 1;
        }
        (self.tryCombatMove(actor) != 0) as i32
    }
    pub(crate) fn patrolMotion(&self, actor: i32) -> i16 {
        let mut motion: i32 = 10;
        if (self.u32(actor + field::Actor_inputFlags) & 256) != 0 {
            motion = 9;
        }
        motion as i16
    }
    pub(crate) fn startPatrolMotion(&self, actor: i32) {
        self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
        match self.i16(actor + field::Actor_moveMotion) as i32 {
            9 => {
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_runSpeed),
                );
                self.put_f32(
                    actor + field::Actor_moveTurn,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                    ),
                );
            }
            _ => {
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_walkSpeed,
                    ),
                );
                self.put_f32(
                    actor + field::Actor_moveTurn,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                    ),
                );
            }
        }
    }
    pub(crate) fn walkPatrol(&self, actor: i32) {
        let mut motion: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_moveMotion, self.patrolMotion(actor));
                self.startPatrolMotion(actor);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                motion = self.patrolMotion(actor) as i32;
                if motion != (self.i16(actor + field::Actor_moveMotion) as i32) {
                    self.put_i16(actor + field::Actor_moveMotion, motion as i16);
                    self.startPatrolMotion(actor);
                }
            }
            _ => {}
        }
        if (self.u16(actor + field::Actor_spawnVariant) as i32) == 83 {
            if self.checkVariant83Order(actor) != 0 {
                return;
            }
        } else if self.checkPatrolOrder(actor) != 0 {
            return;
        }
        if self.tryEnemyJump(actor) != 0 {
            return;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
            self.turnActor(actor, -self.f32(actor + field::Actor_moveTurn));
        } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
            self.turnActor(actor, self.f32(actor + field::Actor_moveTurn));
        }
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_moveSpeed),
        );
        if !((self.u32(actor + field::Actor_inputFlags) & 16) != 0) {
            self.returnToIdle(actor, 5);
        }
    }
    pub(crate) fn patrolTurn(&self, actor: i32) -> i16 {
        let mut motion: i32 = 12;
        if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
            motion = 13;
        }
        motion as i16
    }
    pub(crate) fn turnPatrol(&self, actor: i32) {
        let mut motion: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_moveMotion, self.patrolTurn(actor));
                self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                motion = self.patrolTurn(actor) as i32;
                if motion != (self.i16(actor + field::Actor_moveMotion) as i32) {
                    self.put_i16(actor + field::Actor_moveMotion, motion as i16);
                    self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
                }
            }
            _ => {}
        }
        if (self.u16(actor + field::Actor_spawnVariant) as i32) == 83 {
            if self.checkVariant83Order(actor) != 0 {
                return;
            }
        } else if self.checkPatrolOrder(actor) != 0 {
            return;
        }
        if (self.u32(actor + field::Actor_inputFlags) & ((128 | 32) as u32)) != 0 {
            match self.i32(actor + field::Actor_motion) {
                13 => {
                    self.put_f32(
                        actor + field::Actor_moveTurn,
                        0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                    );
                }
                _ => {
                    self.put_f32(
                        actor + field::Actor_moveTurn,
                        -(0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            )),
                    );
                }
            }
            self.turnActor(actor, self.f32(actor + field::Actor_moveTurn));
            return;
        } else {
            self.returnToIdle(actor, 0);
            return;
        }
    }
    pub(crate) fn checkCombatOrder(&self, actor: i32) -> i32 {
        let mut changed: i32 = 0;
        if (self.u32(actor + field::Actor_recentPresses) & 0x80000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x30000);
            };
            changed = 1;
        } else if (self.u32(actor + field::Actor_recentPresses) & 0x8000000) != 0 {
            if self.hasActorMotion(actor, 2) != 0 {
                self.setActorAction(actor, 1);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 2, 10);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.playProfileSound(actor, 18);
                self.put_i16(actor + field::Actor_actionStep, 5);
                changed = 1;
            }
        } else if (self.u32(actor + field::Actor_inputFlags) & 0x100000) != 0 {
            if self.hasActorMotion(actor, 263) != 0 {
                self.emitNoise(
                    if self.i32(actor + field::Actor_target) != 0 {
                        self.i32(actor + field::Actor_target) + field::Actor_position
                    } else {
                        actor + field::Actor_position
                    },
                    6250000.0f32,
                    2,
                    7,
                );
                self.setActorAction(actor, 1);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 263, 10);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.playProfileSound(actor, 15);
                self.put_i16(actor + field::Actor_actionStep, 5);
                return 1;
            }
        } else if (self.u32(actor + field::Actor_recentPresses) & 0x10000000) != 0 {
            if self.hasActorMotion(actor, 261) != 0 {
                self.setActorAction(actor, 1);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 261, 4);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.put_i16(actor + field::Actor_actionStep, 12);
                changed = 1;
            }
        } else if (self.u32(actor + field::Actor_recentPresses) & 0x400000) != 0 {
            if self.hasActorMotion(actor, 145) != 0 {
                self.setActorAction(actor, 1);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 145, 4);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.put_i16(actor + field::Actor_actionStep, 15);
                changed = 1;
            }
        }
        changed
    }
    pub(crate) fn chooseCombatGrab(&self, actor: i32) {
        if (((self.u32(actor + field::Actor_inputFlags) & 0x100000) != 0)
            || ((self.u16(actor + field::Actor_spawnVariant) as i32) == 40))
            && (self.hasActorAction(actor, 70) != 0)
        {
            self.put_i32(
                actor + field::Actor_updateAction,
                self.i32(
                    self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_actions)
                        + 280,
                ),
            );
            self.put_i32(
                self.i32(actor + field::Actor_victim) + field::Actor_updateAction,
                self.i32(
                    self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_actions)
                        + 284,
                ),
            );
        }
    }
    pub(crate) fn strafeMotion(&self, actor: i32) -> i16 {
        let mut motion: i16 = 0;
        if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
            motion = 4;
        } else if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
            motion = 6;
        } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
            motion = 5;
        } else {
            motion = 3
        }
        motion
    }
    pub(crate) fn startStrafe(&self, actor: i32) {
        self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
        match self.i16(actor + field::Actor_moveMotion) as i32 {
            4 => {
                self.put_f32(
                    actor + field::Actor_travelYaw,
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    -self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_backSpeed,
                    ),
                );
            }
            6 => {
                self.put_f32(
                    actor + field::Actor_travelYaw,
                    self.wrapAngle(
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                            - 1.5707963705062866f32,
                    ),
                );
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_strafeSpeed,
                    ),
                );
            }
            5 => {
                self.put_f32(
                    actor + field::Actor_travelYaw,
                    self.wrapAngle(
                        1.5707963705062866f32
                            + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    ),
                );
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_strafeSpeed,
                    ),
                );
            }
            _ => {
                self.put_f32(
                    actor + field::Actor_travelYaw,
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_advanceSpeed,
                    ),
                );
            }
        }
    }
    pub(crate) fn strafeEnemy(&self, actor: i32) {
        let mut motion: i16 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_moveMotion, self.strafeMotion(actor));
                self.startStrafe(actor);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                    self.turnTowardTarget(actor);
                }
                motion = self.strafeMotion(actor);
                if (motion as i32) != (self.i16(actor + field::Actor_moveMotion) as i32) {
                    self.put_i16(actor + field::Actor_moveMotion, motion);
                    self.startStrafe(actor);
                }
            }
            _ => {}
        }
        self.moveActorForward(
            actor,
            self.f32(actor + field::Actor_travelYaw),
            self.f32(actor + field::Actor_moveSpeed),
        );
        if ((self.u32(actor + field::Actor_recentPresses) & 8) != 0)
            && (self.tryPlayerGrab(actor) != 0)
        {
            self.chooseCombatGrab(actor);
            return;
        }
        if self.tryEnemyAttack(actor) != 0 {
            return;
        }
        if self.tryEnemyJump(actor) != 0 {
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 240) != 0) {
            self.returnToIdle(actor, 0);
            return;
        } else if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
            self.setActorAction(actor, 3);
            return;
        }
    }
    pub(crate) fn advanceMotion(&self, actor: i32) -> i16 {
        let mut motion: i32 = 1;
        self.put_f32(
            actor + field::Actor_moveSpeed,
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_runSpeed),
        );
        if (self.u32(actor + field::Actor_inputFlags) & 0x100000) != 0 {
            motion = 3;
            self.put_f32(
                actor + field::Actor_moveSpeed,
                self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_walkSpeed),
            );
        }
        if (self.i8(actor + field::Actor_retreatState) as i32) == 1 {
            motion = 11;
        }
        motion as i16
    }
    pub(crate) fn advanceEnemy(&self, actor: i32) {
        let mut motion: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_moveMotion, self.advanceMotion(actor));
                self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                motion = self.advanceMotion(actor) as i32;
                if motion != (self.i16(actor + field::Actor_moveMotion) as i32) {
                    self.put_i16(actor + field::Actor_moveMotion, motion as i16);
                    self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
                }
            }
            _ => {}
        }
        if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
            self.turnActor(
                actor,
                -self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit),
            );
        }
        if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
            self.turnActor(
                actor,
                self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit),
            );
        }
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_moveSpeed),
        );
        if ((self.u32(actor + field::Actor_recentPresses) & 8) != 0)
            && (self.tryPlayerGrab(actor) != 0)
        {
            self.chooseCombatGrab(actor);
            return;
        }
        if self.tryEnemyAttack(actor) != 0 {
            return;
        }
        if self.tryEnemyJump(actor) != 0 {
            return;
        }
        if ((self.u32(actor + field::Actor_inputFlags) & 4096) != 0)
            && ((self.u32(actor + field::Actor_inputFlags) & 240) != 0)
        {
            self.setActorAction(actor, 2);
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 16) != 0) {
            self.returnToIdle(actor, 0);
        }
    }
    pub(crate) fn combatTurn(&self, actor: i32) -> i16 {
        let mut motion: i32 = 6;
        if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
            motion = 5;
        }
        motion as i16
    }
    pub(crate) fn turnEnemy(&self, actor: i32) {
        let mut motion: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_moveMotion, self.combatTurn(actor));
                self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
                match self.i16(actor + field::Actor_moveMotion) as i32 {
                    5 => {
                        self.put_f32(
                            actor + field::Actor_moveTurn,
                            0.6600000262260437f32
                                * self.f32(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_turnLimit,
                                ),
                        );
                    }
                    _ => {
                        self.put_f32(
                            actor + field::Actor_moveTurn,
                            -(0.6600000262260437f32
                                * self.f32(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_turnLimit,
                                )),
                        );
                    }
                }
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                motion = self.combatTurn(actor) as i32;
                if motion != (self.i16(actor + field::Actor_moveMotion) as i32) {
                    self.put_i16(actor + field::Actor_moveMotion, motion as i16);
                    self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 4);
                    if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
                        motion = 5;
                    }
                }
            }
            _ => {}
        }
        if self.tryEnemyAttack(actor) != 0 {
            return;
        }
        if self.tryEnemyJump(actor) != 0 {
            return;
        }
        if ((self.u32(actor + field::Actor_inputFlags) & 240) != 0)
            && ((self.u32(actor + field::Actor_inputFlags) & 4096) != 0)
        {
            self.setActorAction(actor, 2);
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & ((128 | 32) as u32)) != 0) {
            self.returnToIdle(actor, 0);
            return;
        }
        self.turnActor(actor, self.f32(actor + field::Actor_moveTurn));
    }
}
