use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn guardStandDown(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if {
            input = self.broadcastPlayerAlert(actor, 1) as u32;
            input
        } != 0
        {
            return input;
        }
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
                    input = self.pursueEnemyTarget(actor, 2500.0f32, 1);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.finishEnemySearch(actor, 11);
        input
    }
    pub(crate) fn guardAttacked(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if {
            input = self.broadcastPlayerAlert(actor, 1) as u32;
            input
        } != 0
        {
            if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                self.playProfileSound(actor, 0);
            }
            return input;
        }
        if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
            if self.facingCurrentTarget(actor, 1.5707963705062866f32) != 0 {
                self.turnTowardTarget(actor);
            }
            let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
            'cases1: loop {
                match choice1 {
                    0 => {
                        self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                        self.put_u16(
                            actor + field::Actor_reactionStep,
                            self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                        );
                        choice1 = 1;
                        continue 'cases1;
                    }
                    1 => {
                        self.signalAttack(actor, 0, 0, 1);
                        self.put_u16(actor + field::Actor_reactionSubstep, 0);
                        self.put_u16(
                            actor + field::Actor_reactionStep,
                            self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                        );
                        choice1 = 2;
                        continue 'cases1;
                    }
                    2 => {
                        input = self.pursueEnemyTarget(actor, 2500.0f32, 1);
                        break 'cases1;
                    }
                    _ => {}
                }
                break;
            }
        }
        self.finishEnemySearch(actor, 7);
        input
    }
    pub(crate) fn guardReaction10(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if {
            input = self.broadcastPlayerAlert(actor, 1) as u32;
            input
        } != 0
        {
            if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                self.playProfileSound(actor, 6);
            }
            return input;
        }
        if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
            let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
            'cases1: loop {
                match choice1 {
                    0 => {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!256) as u32));
                        };
                        self.put_i16(actor + field::Actor_chargeStep, 0);
                        self.put_u16(actor + field::Actor_reactionSubstep, 0);
                        self.put_u16(
                            actor + field::Actor_reactionStep,
                            self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                        );
                        choice1 = 1;
                        continue 'cases1;
                    }
                    1 => {
                        input = self.pursueEnemyTarget(actor, 2500.0f32, 1);
                        self.finishEnemySearch(actor, 7);
                        return input;
                    }
                    _ => {}
                }
                break;
            }
        }
        input
    }
    pub(crate) fn guardInvestigatePlayers(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.choosePlayerTarget(actor, 1);
                    if {
                        input = self.broadcastPlayerAlert(actor, 1) as u32;
                        input
                    } != 0
                    {
                        if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                            self.playProfileSound(actor, 0);
                        }
                        return input;
                    }
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!256) as u32));
                    };
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i16(actor + field::Actor_chargeWindow, 0);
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
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    input = self.pursueEnemyTarget(actor, 2500.0f32, 1);
                    self.finishEnemySearch(actor, 4);
                    return input;
                }
                _ => {}
            }
            break;
        }
        input
    }
    pub(crate) fn guardInvestigateActor(&self, actor: i32) -> u32 {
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
                    if {
                        input = self.broadcastPlayerAlert(actor, 1) as u32;
                        input
                    } != 0
                    {
                        if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                            self.playProfileSound(actor, 6);
                        }
                        return input;
                    }
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i16(actor + field::Actor_chargeWindow, 0);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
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
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    input = self.pursueEnemyTarget(actor, 20000.0f32, 1);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.finishEnemySearch(actor, 7);
        input
    }
    pub(crate) fn guardInvestigatePosition(&self, actor: i32) -> u32 {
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
                    if {
                        input = self.broadcastPlayerAlert(actor, 1) as u32;
                        input
                    } != 0
                    {
                        if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                            self.playProfileSound(actor, 3);
                        }
                        return input;
                    }
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i16(actor + field::Actor_chargeWindow, 0);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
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
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    input = self.pursueEnemyTarget(actor, 20000.0f32, 1);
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
    pub(crate) fn approachCombatRange(&self, actor: i32, search: i32, range: f32) -> u32 {
        let mut input: u32 = 0;
        if (((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
            && (self.f32(actor + field::Actor_targetDistance) < range))
            && (((self.f32(
                ((self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter)
                    + field::Vec4_y,
            ) - self.f32((actor + field::Actor_position) + field::Vec4_y)) as f32)
                .abs()
                < 220.0f32)
        {
            self.put_u16(actor + field::Actor_reactionStep, 10);
            return 0;
        }
        if (self.u16(actor + field::Actor_reaction) as i32) == 14 {
            input = self.pursueEnemyTarget(actor, 2500.0f32, 1);
            self.finishEnemySearch(actor, 11);
            return input;
        }
        self.pursueEnemyTarget(actor, 2500.0f32, 1)
    }
    pub(crate) fn idleDuration(&self, actor: i32) -> i32 {
        (if (self.u16(actor + field::Actor_reactionStep) as i32) < 2 {
            self.randomBelow(120) + 300
        } else {
            self.randomBelow(120) + 120
        }) / 2
    }
    pub(crate) fn guardIdle(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        let mut roll: i32 = 0;
        let mut choice: i32 = 0;
        let mut block_id = 74;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    self.checkItemDistraction(actor);
                    return input;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return input;
                    block_id = 1;
                    continue 'jump;
                }
                3 => block_id = if self.checkNewAlert(actor) != 0 { 2 } else { 1 },
                4 => {
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    return input;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    block_id = if (self.u16(actor + field::Actor_spawnVariant) as i32) == 82 {
                        5
                    } else {
                        4
                    };
                }
                7 => {
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_retreatYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 9;
                    continue 'jump;
                }
                12 => {
                    block_id = if ((self.f32(actor + field::Actor_retreatYaw)
                        - self.f32((actor + field::Actor_rotation) + field::Vec4_y))
                        as f32)
                        .abs()
                        <= (2.0f32 * 0.01745329238474369f32)
                    {
                        10
                    } else {
                        11
                    };
                }
                13 => {
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                - ((10.0f32 * 0.01745329238474369f32) * (roll as f32)),
                        ),
                    );
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                + ((10.0f32 * 0.01745329238474369f32) * (roll as f32)),
                        ),
                    );
                    block_id = 14;
                    continue 'jump;
                }
                17 => block_id = if (self.nextRandom() & 1) != 0 { 15 } else { 16 },
                18 => {
                    roll = self.randomBelow(9) + 9;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } < 0
                    {
                        20
                    } else {
                        19
                    };
                }
                22 => {
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    input = input | 16;
                    block_id = 8;
                    continue 'jump;
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    input = input | 18;
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 26;
                    continue 'jump;
                }
                29 => block_id = if self.randomBelow(100) < 90 { 27 } else { 28 },
                30 => {
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    block_id = if self.canAdvance(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    ) != 0
                    {
                        30
                    } else {
                        25
                    };
                }
                32 => {
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 8;
                    continue 'jump;
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 4096) != 0 {
                        33
                    } else {
                        32
                    };
                }
                35 => {
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    block_id = if !(self.facingClearOfWall(actor) != 0)
                        && !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                    {
                        35
                    } else {
                        24
                    };
                }
                37 => {
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 8;
                    continue 'jump;
                    block_id = 23;
                    continue 'jump;
                }
                39 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1)
                        & 1)
                        != 0)
                        && (self.dropAhead(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            20.0f32,
                            100.0f32,
                        ) != 0)
                    {
                        38
                    } else {
                        23
                    };
                }
                40 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        37
                    } else {
                        39
                    };
                }
                41 => {
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 8;
                    continue 'jump;
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        30.0f32,
                    ) != 0
                    {
                        42
                    } else {
                        41
                    };
                }
                44 => {
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 8;
                    continue 'jump;
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } <= 0
                    {
                        45
                    } else {
                        44
                    };
                }
                47 => {
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        (if (self.nextRandom() & 1) != 0 { 1 } else { 2 }) as u16,
                    );
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (self.idleDuration(actor) * 50) / 60
                        } else {
                            self.idleDuration(actor)
                        },
                    );
                    block_id = 8;
                    continue 'jump;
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
                    block_id = 50;
                    continue 'jump;
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    block_id = 50;
                    continue 'jump;
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    input = 0x80000000;
                    block_id = 6;
                    continue 'jump;
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    block_id = if self.hasActorMotion(actor, 14) != 0 {
                        54
                    } else {
                        53
                    };
                }
                56 => {
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    input = 0x40000000;
                    block_id = 6;
                    continue 'jump;
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    block_id = if self.hasActorMotion(actor, 143) != 0 {
                        58
                    } else {
                        57
                    };
                }
                60 => {
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = match choice & 7 {
                        3 => 51,
                        0 => 52,
                        2 => 56,
                        1 => 61,
                        _ => 60,
                    };
                }
                63 => {
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    block_id = if {
                        choice = self.randomBelow(100);
                        choice
                    } > 75
                    {
                        63
                    } else {
                        49
                    };
                }
                65 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 64;
                    continue 'jump;
                }
                66 => {
                    block_id = if !(self.probeHighGround(actor, 200.0f32, 0) != 0) {
                        65
                    } else {
                        48
                    };
                }
                67 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x20000000) as u32));
                    };
                    block_id = 66;
                    continue 'jump;
                }
                68 => {
                    block_id = match self.u16(actor + field::Actor_reactionStep) as i32 {
                        11 => 13,
                        10 => 18,
                        2 => 22,
                        1 => 47,
                        0 => 67,
                        _ => 8,
                    };
                }
                69 => {
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        69
                    } else {
                        7
                    };
                }
                71 => {
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    return input;
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = if {
                        input = self.suppressedAlertMask(actor) as u32;
                        input
                    } != 0
                    {
                        72
                    } else {
                        71
                    };
                }
                74 => {
                    block_id = 73;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
