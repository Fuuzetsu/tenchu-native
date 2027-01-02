use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn civilianCombat(&self, actor: i32) -> u32 {
        let mut position: i32 = 0;
        let mut input: u32 = 0;
        if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
            if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                input = 0x80000;
            }
            return input;
        }
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            self.signalPlayerAlert(actor, 1);
        } else {
            self.signalTargetAlert(actor, 1);
            self.playProfileSound(actor, 9);
            self.put_u16(actor + field::Actor_reaction, 13);
            self.put_u16(actor + field::Actor_reactionStep, 0);
            self.put_u16(actor + field::Actor_reactionSubstep, 50);
            self.put_i32(actor + field::Actor_reactionTimer, 0);
            return input;
        }
        position = (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter;
        self.storeVector(actor + field::Actor_alertPosition, position);
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    input = self.fleeFromThreat(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        input
    }
    pub(crate) fn civilianStandDown(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
            if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                self.playProfileSound(actor, 0);
            }
            input = 0x80000;
            return input;
        }
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 100);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    input = self.fleeFromThreat(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.finishEnemySearch(actor, 11);
        input
    }
    pub(crate) fn civilianAttacked(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
            if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                self.playProfileSound(actor, 0);
                input = 0x80000;
            }
            return input;
        }
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 100);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    input = self.fleeFromThreat(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.finishEnemySearch(actor, 7);
        input
    }
    pub(crate) fn civilianReaction10(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
            if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                self.playProfileSound(actor, 6);
            }
            input = 0x80000;
            return input;
        }
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!256) as u32));
                    };
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 100);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    input = self.fleeFromThreat(actor);
                    self.finishEnemySearch(actor, 7);
                    return input;
                }
                _ => {}
            }
            break;
        }
        input
    }
    pub(crate) fn civilianInvestigateActor(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(actor + field::Actor_investigateDelay, 10);
                    if (self.u32(actor + field::Actor_flags) & 256) != 0 {
                        self.facePosition(
                            actor,
                            actor + field::Actor_alertPosition,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                0.20000000298023224f32 * 1.2000000476837158f32
                            } else {
                                0.20000000298023224f32
                            },
                        );
                    }
                    if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
                        if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                            self.playProfileSound(actor, 6);
                        }
                        input = 0x80000;
                        return input;
                    }
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 100);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.u32(actor + field::Actor_flags) & 256) != 0 {
                        if !(self.facePosition(
                            actor,
                            actor + field::Actor_alertPosition,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                0.20000000298023224f32 * 1.2000000476837158f32
                            } else {
                                0.20000000298023224f32
                            },
                        ) != 0)
                        {
                            break 'cases1;
                        }
                        self.put_u16(actor + field::Actor_reactionSubstep, 1);
                    }
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ((self.u32(actor + field::Actor_flags) & 256) != 0)
                        && (self.distanceSquaredXYZ(
                            actor + field::Actor_alertPosition,
                            actor + field::Actor_position,
                        ) > 800.0f32)
                    {
                        self.put_u16(actor + field::Actor_reactionSubstep, 100);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!256) as u32));
                        };
                    }
                    input = self.fleeFromThreat(actor);
                    self.finishEnemySearch(actor, 7);
                    return input;
                }
                _ => {}
            }
            break;
        }
        input
    }
    pub(crate) fn civilianInvestigatePlayers(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.facePosition(
                        actor,
                        (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            0.20000000298023224f32 * 1.2000000476837158f32
                        } else {
                            0.20000000298023224f32
                        },
                    );
                    if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
                        if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                            self.playProfileSound(actor, 0);
                        }
                        input = 0x80000;
                        return input;
                    }
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!256) as u32));
                    };
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 100);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.facePosition(
                        actor,
                        (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            0.20000000298023224f32 * 1.2000000476837158f32
                        } else {
                            0.20000000298023224f32
                        },
                    ) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    input = self.fleeFromThreat(actor);
                    self.finishEnemySearch(actor, 4);
                    return input;
                }
                _ => {}
            }
            break;
        }
        input
    }
    pub(crate) fn civilianInvestigatePosition(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(actor + field::Actor_investigateDelay, 10);
                    if (self.u32(actor + field::Actor_flags) & 256) != 0 {
                        self.facePosition(
                            actor,
                            actor + field::Actor_alertPosition,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                0.20000000298023224f32 * 1.2000000476837158f32
                            } else {
                                0.20000000298023224f32
                            },
                        );
                    }
                    if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
                        if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                            self.playProfileSound(actor, 3);
                        }
                        input = 0x80000;
                        return input;
                    }
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 100);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ((self.u32(actor + field::Actor_flags) & 256) != 0)
                        && !(self.facePosition(
                            actor,
                            actor + field::Actor_alertPosition,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                0.20000000298023224f32 * 1.2000000476837158f32
                            } else {
                                0.20000000298023224f32
                            },
                        ) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    input = self.fleeFromThreat(actor);
                    if self.finishEnemySearch(actor, 4) != 0 {
                        return input;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_investigateDelay) as i32) > 0 {
            self.put_i16(
                actor + field::Actor_investigateDelay,
                self.i16(actor + field::Actor_investigateDelay)
                    .wrapping_sub(1),
            );
        }
        input
    }
    pub(crate) fn turnWhileWalking(&self, actor: i32, input: u32) {
        self.put_i32(
            actor + field::Actor_reactionTimer,
            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                (((self.randomBelow(23) + 40) / 2) * 50) / 60
            } else {
                (self.randomBelow(23) + 40) / 2
            },
        );
        self.put_u32(
            actor + field::Actor_reactionInput,
            input
                | ((if (self.nextRandom() & 1) != 0 {
                    128
                } else {
                    32
                }) as u32),
        );
        self.put_u16(actor + field::Actor_reactionStep, 10);
    }
    pub(crate) fn civilianIdle(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
            'cases1: {
                match self.u16(actor + field::Actor_reactionStep) as i32 {
                    0 => {
                        if self.randomBelow(100) > 75 {
                            input = 0x80000000;
                            break 'cases1;
                        }
                        if self.randomBelow(100) > 80 {
                            self.put_i32(
                                actor + field::Actor_reactionTimer,
                                self.randomBelow(23) + 45,
                            );
                            self.put_u32(actor + field::Actor_reactionInput, {
                                input = ((if (self.nextRandom() & 1) != 0 {
                                    128
                                } else {
                                    32
                                }) | 16) as u32;
                                input
                            });
                            self.put_u16(actor + field::Actor_reactionStep, 10);
                        } else {
                            self.put_u16(actor + field::Actor_reactionStep, 1);
                            self.put_i32(
                                actor + field::Actor_reactionTimer,
                                self.randomBelow(240) + 60,
                            );
                            self.put_u32(actor + field::Actor_reactionInput, {
                                input = 16;
                                input
                            });
                        }
                    }
                    1 => {
                        self.put_u32(actor + field::Actor_reactionInput, {
                            input = 16;
                            input
                        });
                        if {
                            let place = actor + field::Actor_reactionTimer;
                            let prior_value = self.i32(place);
                            let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                            changed
                        } < 0
                        {
                            self.put_u16(actor + field::Actor_reactionStep, 0);
                            break 'cases1;
                        }
                        if (self.u32(actor + field::Actor_flags) & 0x2000000) != 0 {
                            self.put_i32(
                                actor + field::Actor_reactionTimer,
                                self.randomBelow(45) + 23,
                            );
                            self.put_u32(
                                actor + field::Actor_reactionInput,
                                (if (self.nextRandom() & 1) != 0 {
                                    128
                                } else {
                                    32
                                }) as u32,
                            );
                            self.put_i32(
                                actor + field::Actor_reactionTimer,
                                self.randomBelow(60) + 120,
                            );
                            self.put_u16(actor + field::Actor_reactionStep, 20);
                            break 'cases1;
                        }
                        if self.unsafeGround(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            20.0f32,
                        ) != 0
                        {
                            self.turnWhileWalking(actor, input);
                            break 'cases1;
                        }
                        if ((self.u32(actor + field::Actor_flags) & 16) != 0)
                            || ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        {
                            if !(self.facingClearOfWall(actor) != 0) {
                                if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                                    && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                                    && (self.canAdvance(
                                        actor,
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                    ) != 0)
                                {
                                    input = input | 18;
                                } else {
                                    self.turnWhileWalking(actor, input);
                                }
                            }
                        }
                    }
                    2 => {
                        if {
                            let place = actor + field::Actor_reactionTimer;
                            let prior_value = self.i32(place);
                            self.put_i32(place, prior_value.wrapping_sub(1));
                            prior_value
                        } < 0
                        {
                            self.put_u16(actor + field::Actor_reactionStep, 0);
                        }
                    }
                    10 => {
                        input = self.u32(actor + field::Actor_reactionInput);
                        if {
                            let place = actor + field::Actor_reactionTimer;
                            let prior_value = self.i32(place);
                            let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                            changed
                        } < 0
                        {
                            self.put_u16(actor + field::Actor_reactionStep, 0);
                        }
                    }
                    20 => {
                        if {
                            let place = actor + field::Actor_reactionTimer;
                            let prior_value = self.i32(place);
                            self.put_i32(place, prior_value.wrapping_sub(1));
                            prior_value
                        } > 0
                        {
                            input = 0;
                        } else {
                            self.put_i32(
                                actor + field::Actor_reactionTimer,
                                self.randomBelow(20) + 45,
                            );
                            self.put_u16(actor + field::Actor_reactionStep, 10);
                        }
                    }
                    _ => {}
                }
            }
        }
        if self.checkNewAlert(actor) != 0 {
            return input;
        }
        self.checkItemDistraction(actor);
        input
    }
    pub(crate) fn fleeFromThreat(&self, actor: i32) -> u32 {
        let mut target: i32 = 0;
        let mut input: u32 = 0;
        let mut roll: i32 = 0;
        let mut block_id = 104;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return input;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.put_f32(
                        ((actor + field::Actor_model) + field::ActorModel_color) + field::Vec4_y,
                        0.0f32,
                    );
                    block_id = 3;
                    continue 'jump;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 3;
                    continue 'jump;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(90) + 60,
                    );
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    self.put_u32(actor + field::Actor_reactionInput, 128);
                    block_id = 6;
                    continue 'jump;
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    self.put_u32(actor + field::Actor_reactionInput, 32);
                    block_id = 6;
                    continue 'jump;
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    block_id = 6;
                    continue 'jump;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    block_id = match self.randomBelow(5) {
                        4 => 7,
                        3 => 8,
                        _ => 9,
                    };
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        11
                    } else {
                        5
                    };
                }
                13 => {
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    input = input | self.u32(actor + field::Actor_reactionInput);
                    block_id = 3;
                    continue 'jump;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.i16(actor + field::Actor_resumeSubstep) as u16,
                    );
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_retreatYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 15;
                    continue 'jump;
                }
                18 => {
                    block_id = if ((self.f32(actor + field::Actor_retreatYaw)
                        - self.f32((actor + field::Actor_rotation) + field::Vec4_y))
                        as f32)
                        .abs()
                        <= (2.0f32 * 0.01745329238474369f32)
                    {
                        16
                    } else {
                        17
                    };
                }
                19 => {
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 60);
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    self.chooseTurnDirection(actor, 1.5707963705062866f32);
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    block_id = 21;
                    continue 'jump;
                }
                24 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                - 1.5707963705062866f32,
                        ),
                    );
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            1.5707963705062866f32
                                + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    block_id = 23;
                    continue 'jump;
                }
                26 => {
                    block_id = if self.wrapAngle(
                        self.f32(actor + field::Actor_retreatYaw)
                            - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    ) < 0.0f32
                    {
                        24
                    } else {
                        25
                    };
                }
                27 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.bearing(
                            -self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                            -self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
                        ),
                    );
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x)
                        == 0.0f32)
                        && (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) == 0.0f32)
                    {
                        22
                    } else {
                        27
                    };
                }
                29 => {
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    input = input | 18;
                    block_id = 3;
                    continue 'jump;
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    block_id = if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        30
                    } else {
                        29
                    };
                }
                32 => {
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    block_id = if self.facingClearOfWall(actor) != 0 {
                        33
                    } else {
                        32
                    }
                }
                35 => {
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    block_id = 20;
                    continue 'jump;
                }
                37 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        35
                    } else {
                        36
                    };
                }
                38 => {
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    self.chooseTurnDirection(actor, 3.1415927410125732f32);
                    self.put_u16(actor + field::Actor_reactionSubstep, 60);
                    block_id = 3;
                    continue 'jump;
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        60.0f32,
                    ) != 0
                    {
                        39
                    } else {
                        38
                    };
                }
                41 => {
                    self.turnAwayFromPosition(
                        actor,
                        actor + field::Actor_alertPosition,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    self.put_u32(actor + field::Actor_reactionInput, {
                        input = 0x100010;
                        input
                    });
                    self.put_i16(actor + field::Actor_resumeSubstep, 40);
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    self.put_u32(actor + field::Actor_reactionInput, {
                        input = 16;
                        input
                    });
                    self.put_i16(actor + field::Actor_resumeSubstep, 47);
                    block_id = 41;
                    continue 'jump;
                }
                44 => {
                    self.put_u32(actor + field::Actor_reactionInput, {
                        input = 16;
                        input
                    });
                    self.put_i16(actor + field::Actor_resumeSubstep, 50);
                    block_id = 41;
                    continue 'jump;
                }
                45 => {
                    block_id = if (self.u16(actor + field::Actor_reactionSubstep) as i32) == 50 {
                        44
                    } else {
                        41
                    };
                }
                46 => {
                    block_id = if (self.u16(actor + field::Actor_reactionSubstep) as i32) == 47 {
                        43
                    } else {
                        45
                    };
                }
                47 => {
                    block_id = if (self.u16(actor + field::Actor_reactionSubstep) as i32) == 40 {
                        42
                    } else {
                        46
                    };
                }
                48 => {
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 10);
                    block_id = 3;
                    continue 'jump;
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance) < 300.0f32 {
                        51
                    } else {
                        50
                    };
                }
                53 => {
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    self.setActorYaw(
                        actor,
                        self.yawBetween(
                            (actor + 80) + field::Actor_collisionCenter,
                            actor + field::Actor_alertPosition,
                        ),
                    );
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    self.turnInPositionArc(
                        actor,
                        actor + field::Actor_alertPosition,
                        3.1415927410125732f32,
                        0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                    );
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 10);
                    block_id = 56;
                    continue 'jump;
                }
                59 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        57
                    } else {
                        58
                    };
                }
                60 => {
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    self.turnInPositionArc(
                        actor,
                        actor + field::Actor_alertPosition,
                        60.0f32 * 0.01745329238474369f32,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 10);
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    input = 0;
                    block_id = 62;
                    continue 'jump;
                }
                65 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance) < 200.0f32 {
                        63
                    } else {
                        64
                    };
                }
                66 => {
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 10);
                    block_id = 61;
                    continue 'jump;
                }
                68 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        66
                    } else {
                        67
                    };
                }
                69 => {
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(120) + 60,
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 20);
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(180) + 120,
                    );
                    self.put_u32(actor + field::Actor_reactionInput, 64);
                    self.put_u16(actor + field::Actor_reactionSubstep, 30);
                    block_id = 70;
                    continue 'jump;
                }
                73 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(180) + 180,
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 40);
                    block_id = 70;
                    continue 'jump;
                }
                74 => {
                    block_id = 70;
                    continue 'jump;
                }
                75 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(180) + 600,
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    self.setActorYaw(
                        actor,
                        self.yawBetween(
                            target + field::Actor_position,
                            actor + field::Actor_position,
                        ),
                    );
                    input = 0x400000;
                    self.put_u16(actor + field::Actor_reactionSubstep, 10);
                    block_id = 74;
                    continue 'jump;
                }
                77 => block_id = if roll > 60 { 75 } else { 76 },
                78 => {
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    block_id = 70;
                    continue 'jump;
                }
                80 => {
                    self.setActorYaw(
                        actor,
                        self.yawBetween(
                            target + field::Actor_position,
                            actor + field::Actor_position,
                        ),
                    );
                    input = 0x400000;
                    self.put_u16(actor + field::Actor_reactionSubstep, 10);
                    block_id = 79;
                    continue 'jump;
                }
                81 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(180) + 600,
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 79;
                    continue 'jump;
                }
                82 => block_id = if roll > 60 { 80 } else { 81 },
                83 => {
                    block_id = 82;
                    continue 'jump;
                }
                84 => {
                    block_id = if self.f32(actor + field::Actor_health)
                        < self.f32(actor + field::Actor_maxHealth)
                    {
                        78
                    } else {
                        83
                    };
                }
                85 => block_id = if roll > 70 { 73 } else { 84 },
                86 => block_id = if roll > 80 { 72 } else { 85 },
                87 => block_id = if roll > 90 { 71 } else { 86 },
                88 => {
                    roll = self.randomBelow(100);
                    block_id = 87;
                    continue 'jump;
                }
                89 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(120) + 60,
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 20);
                    block_id = 89;
                    continue 'jump;
                }
                91 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(180) + 120,
                    );
                    self.put_u32(actor + field::Actor_reactionInput, 4160);
                    self.turnTowardTarget(actor);
                    self.put_u16(actor + field::Actor_reactionSubstep, 30);
                    block_id = 89;
                    continue 'jump;
                }
                92 => {
                    self.playProfileSound(actor, 16);
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(180) + 900,
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 45);
                    block_id = 89;
                    continue 'jump;
                }
                93 => block_id = if roll > 60 { 91 } else { 92 },
                94 => block_id = if roll > 80 { 90 } else { 93 },
                95 => {
                    roll = self.randomBelow(100);
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 10);
                    block_id = 3;
                    continue 'jump;
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    block_id = if ((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
                        && (self.f32(actor + field::Actor_targetDistance) < 300.0f32)
                    {
                        96
                    } else {
                        95
                    };
                }
                98 => {
                    block_id = 97;
                    continue 'jump;
                }
                99 => {
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    block_id = match self.u16(actor + field::Actor_reactionSubstep) as i32 {
                        101 => 13,
                        100 => 14,
                        60 => 19,
                        50 => 48,
                        40 => 49,
                        47 => 53,
                        46 => 54,
                        45 => 55,
                        30 => 60,
                        20 => 69,
                        10 => 88,
                        1 => 98,
                        0 => 99,
                        _ => 4,
                    };
                }
                101 => {
                    block_id = 100;
                    continue 'jump;
                }
                102 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 101;
                    continue 'jump;
                }
                103 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x10000) != 0 {
                        102
                    } else {
                        101
                    };
                }
                104 => {
                    target = self.i32(actor + field::Actor_target);
                    input = 0;
                    self.getActorActionFlags(self.i32(actor + field::Actor_target));
                    block_id = 103;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
