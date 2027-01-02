use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn sidestepFor(&self, actor: i32, input: u32, frames: i32) {
        self.put_u32(actor + field::Actor_reactionInput, input);
        self.put_i32(
            actor + field::Actor_maneuverTime,
            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                (frames * 50) / 60
            } else {
                frames
            },
        );
        self.put_u16(actor + field::Actor_reactionSubstep, 151);
        self.put_i16(actor + field::Actor_resumeSubstep, 1);
    }
    pub(crate) fn pausePursuit(&self, actor: i32) {
        self.put_i32(
            actor + field::Actor_maneuverTime,
            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                25
            } else {
                30
            },
        );
        self.put_u16(actor + field::Actor_reactionSubstep, 150);
        self.put_i16(actor + field::Actor_resumeSubstep, 51);
    }
    pub(crate) fn goAroundWall(&self, actor: i32, reset: i32) {
        if self.wallTurnAngles(
            actor,
            actor + field::Actor_wallYaw,
            actor + field::Actor_retreatYaw,
            actor + field::Actor_alertPosition,
        ) != 0
        {
            self.put_u16(actor + field::Actor_reactionSubstep, 70);
            if reset != 0 {
                self.put_i16(actor + field::Actor_wallAttempts, 0);
            }
        } else {
            self.put_u16(actor + field::Actor_reactionSubstep, 90);
        }
    }
    pub(crate) fn pursueEnemyTarget(&self, actor: i32, range: f32, search: i32) -> u32 {
        let locals = self.locals(96);
        let mut input: u32 = 0;
        let mut vertical: i32 = 0;
        let point = locals.at(0);
        let mut height: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let along = locals.at(16);
        let start = locals.at(32);
        let delta = locals.at(48);
        let mut origin: i32 = 0;
        let mut roll: i32 = 0;
        let start2 = locals.at(64);
        let delta2 = locals.at(80);
        let mut origin2: i32 = 0;
        let mut alignment: f32 = 0.0f32;
        let mut block_id = 497;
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
                    self.put_u16(actor + field::Actor_reactionSubstep, 1);
                    block_id = 3;
                    continue 'jump;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 1);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = if (self.u64(actor + field::Actor_statusFlags) & 4) != 0 {
                        6
                    } else {
                        5
                    };
                }
                8 => {
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    self.put_i32(
                        actor + field::Actor_maneuverTime,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        },
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 150);
                    block_id = 9;
                    continue 'jump;
                }
                12 => {
                    block_id = if {
                        let place = actor + field::Actor_maneuverTime;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } >= 0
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
                    block_id = 3;
                    continue 'jump;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    input = 0;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.i16(actor + field::Actor_resumeSubstep) as u16,
                    );
                    block_id = 14;
                    continue 'jump;
                }
                17 => {
                    block_id = if {
                        let place = actor + field::Actor_maneuverTime;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } >= 0
                    {
                        15
                    } else {
                        16
                    };
                }
                18 => {
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = 20;
                    continue 'jump;
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    block_id = if (((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
                        && (self.targetInPitchRange(actor, 60.0f32 * 0.01745329238474369f32) != 0))
                        && (self.selectEnemyItem(actor, 0, actor + field::Actor_enemyItem) != 0)
                    {
                        22
                    } else {
                        21
                    };
                }
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 20;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x100000);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x8000000);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 26;
                    continue 'jump;
                }
                29 => {
                    block_id = if self.hasActorMotion(actor, 2) != 0 {
                        28
                    } else {
                        26
                    }
                }
                30 => {
                    block_id =
                        if (self.hasActorMotion(actor, 263) != 0) && (self.randomBelow(100) < 80) {
                            27
                        } else {
                            29
                        };
                }
                31 => {
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        31
                    } else {
                        25
                    };
                }
                33 => {
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.randomBelow(60) + 120,
                    );
                    block_id = 20;
                    continue 'jump;
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    block_id = match self.randomBelow(3) {
                        2 => 24,
                        1 => 33,
                        _ => 34,
                    };
                }
                36 => {
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = if (self.f32(actor + field::Actor_health)
                        < (0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth)))
                        && (self.selectEnemyItem(actor, 1, actor + field::Actor_enemyItem) != 0)
                    {
                        37
                    } else {
                        36
                    };
                }
                39 => {
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.i32(actor + field::Actor_obstacleTimer).wrapping_sub(1),
                    );
                    block_id = 19;
                    continue 'jump;
                }
                41 => {
                    block_id = if self.i32(actor + field::Actor_obstacleTimer) <= 0 {
                        39
                    } else {
                        40
                    };
                }
                42 => {
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    yaw = self.yawBetween(
                        actor + field::Actor_alertPosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    self.turnTowardYaw(
                        actor,
                        yaw,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 42;
                    continue 'jump;
                }
                44 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x80000000) != 0) {
                        43
                    } else {
                        42
                    };
                }
                45 => {
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 110);
                    return 0;
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    block_id = if (((search & 1) != 0)
                        && ((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(2) & 3) > 1))
                        && (self.distanceSquaredXZ(
                            actor + field::Actor_homePosition,
                            (actor + 80) + field::Actor_collisionCenter,
                        ) > self.f32(actor + field::Actor_homeRangeSquared))
                    {
                        46
                    } else {
                        45
                    };
                }
                48 => {
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 3;
                    continue 'jump;
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    self.put_i8(
                        actor + field::Actor_retreatOnHit,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            50
                        } else {
                            60
                        }) as i8,
                    );
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        },
                    );
                    block_id = 51;
                    continue 'jump;
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4160);
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4224);
                    block_id = 52;
                    continue 'jump;
                }
                55 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4128);
                    block_id = 52;
                    continue 'jump;
                }
                56 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4112);
                    block_id = 52;
                    continue 'jump;
                }
                57 => {
                    block_id = if (((-3.0f32 * 3.1415927410125732f32) / 4.0f32) < yaw)
                        && (yaw <= (-3.1415927410125732f32 / 4.0f32))
                    {
                        55
                    } else {
                        56
                    };
                }
                58 => {
                    block_id = if ((3.1415927410125732f32 / 4.0f32) <= yaw)
                        && (yaw < ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
                    {
                        54
                    } else {
                        57
                    };
                }
                59 => {
                    block_id = if ((-3.1415927410125732f32 / 4.0f32) < yaw)
                        && (yaw < (3.1415927410125732f32 / 4.0f32))
                    {
                        53
                    } else {
                        58
                    };
                }
                60 => {
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.randomBelow(60) + 60,
                    );
                    block_id = 51;
                    continue 'jump;
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = match self.randomBelow(10) {
                        0 => 61,
                        _ => 60,
                    };
                }
                63 => {
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    return 0;
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    block_id = if angle < (60.0f32 * 0.01745329238474369f32) {
                        64
                    } else {
                        63
                    };
                }
                66 => {
                    yaw = self.relativeBearing(
                        self.f32((actor + field::Actor_homePosition) + field::Vec4_x)
                            - self.f32((actor + field::Actor_position) + field::Vec4_x),
                        self.f32((actor + field::Actor_homePosition) + field::Vec4_z)
                            - self.f32((actor + field::Actor_position) + field::Vec4_z),
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    angle = self.relativeBearing(
                        self.f32((actor + field::Actor_alertPosition) + field::Vec4_x)
                            - self.f32((actor + field::Actor_position) + field::Vec4_x),
                        self.f32((actor + field::Actor_alertPosition) + field::Vec4_z)
                            - self.f32((actor + field::Actor_position) + field::Vec4_z),
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    angle = (self.wrapAngle(yaw - angle) as f32).abs();
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        66
                    } else {
                        50
                    };
                }
                68 => {
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 120);
                    return 0;
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    block_id = if self.distanceSquaredXZ(
                        actor + field::Actor_homePosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    ) < 40000.0f32
                    {
                        69
                    } else {
                        68
                    };
                }
                71 => {
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    return 0;
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = if self.distanceSquaredXZ(
                        actor + field::Actor_homePosition,
                        actor + field::Actor_alertPosition,
                    ) <= self.f32(actor + field::Actor_homeRangeSquared)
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
                75 => {
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 3;
                    continue 'jump;
                    block_id = 75;
                    continue 'jump;
                }
                77 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        && (({
                            let place = actor + field::Actor_retreatTurnTimer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_add(1));
                            prior_value
                        } as i32)
                            > 60)
                    {
                        79
                    } else {
                        78
                    };
                }
                81 => {
                    block_id = 80;
                    continue 'jump;
                }
                82 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 3;
                    continue 'jump;
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.wrapAngle(
                            1.5707963705062866f32
                                + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ),
                        self.f32(actor + field::Actor_strafeDistance),
                    ) != 0
                    {
                        82
                    } else {
                        81
                    };
                }
                84 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 83;
                    continue 'jump;
                }
                85 => {
                    input = 32;
                    block_id = 84;
                    continue 'jump;
                }
                86 => {
                    input = 128;
                    block_id = 84;
                    continue 'jump;
                }
                87 => {
                    block_id = if (self.turnInputForYaw(actor, yaw) & 32) != 0 {
                        85
                    } else {
                        86
                    };
                }
                88 => {
                    yaw = self.yawBetween(
                        actor + field::Actor_alertPosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    block_id = 87;
                    continue 'jump;
                }
                89 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 77;
                    continue 'jump;
                }
                90 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        88
                    } else {
                        89
                    };
                }
                91 => {
                    block_id = 90;
                    continue 'jump;
                }
                92 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 91;
                    continue 'jump;
                }
                93 => {
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    self.put_u32(
                        actor + field::Actor_reactionInput,
                        (if self.u32(actor + field::Actor_reactionInput) == 4224 {
                            4128
                        } else {
                            4224
                        }) as u32,
                    );
                    {
                        let place = actor + field::Actor_strafeDistance;
                        self.put_f32(place, self.f32(place) * -1.0f32);
                    };
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        && (({
                            let place = actor + field::Actor_retreatTurnTimer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_add(1));
                            prior_value
                        } as i32)
                            > 20)
                    {
                        94
                    } else {
                        93
                    };
                }
                96 => {
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    self.put_u32(
                        actor + field::Actor_reactionInput,
                        (if self.u32(actor + field::Actor_reactionInput) == 4224 {
                            4128
                        } else {
                            4224
                        }) as u32,
                    );
                    {
                        let place = actor + field::Actor_strafeDistance;
                        self.put_f32(place, self.f32(place) * -1.0f32);
                    };
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 3;
                    continue 'jump;
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.wrapAngle(
                            1.5707963705062866f32
                                + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ),
                        self.f32(actor + field::Actor_strafeDistance),
                    ) != 0
                    {
                        97
                    } else {
                        96
                    };
                }
                99 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    input = 32;
                    block_id = 99;
                    continue 'jump;
                }
                101 => {
                    input = 128;
                    block_id = 99;
                    continue 'jump;
                }
                102 => {
                    block_id = if (self.turnInputForYaw(actor, yaw) & 32) != 0 {
                        100
                    } else {
                        101
                    };
                }
                103 => {
                    yaw = self.yawBetween(
                        actor + field::Actor_alertPosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    block_id = 102;
                    continue 'jump;
                }
                104 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 92;
                    continue 'jump;
                }
                105 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        103
                    } else {
                        104
                    };
                }
                106 => {
                    block_id = 105;
                    continue 'jump;
                }
                107 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        },
                    );
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_i16(actor + field::Actor_wallAttempts, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 106;
                    continue 'jump;
                }
                108 => {
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4224);
                    self.put_f32(actor + field::Actor_strafeDistance, -120.0f32);
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4128);
                    self.put_f32(actor + field::Actor_strafeDistance, 120.0f32);
                    block_id = 108;
                    continue 'jump;
                }
                111 => {
                    block_id = if (self.nextRandom() & 1) != 0 {
                        109
                    } else {
                        110
                    }
                }
                112 => {
                    block_id = 111;
                    continue 'jump;
                }
                113 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 112;
                    continue 'jump;
                }
                114 => {
                    block_id = 113;
                    continue 'jump;
                }
                115 => {
                    block_id = 114;
                    continue 'jump;
                }
                116 => {
                    block_id = 115;
                    continue 'jump;
                }
                117 => {
                    block_id = 116;
                    continue 'jump;
                    block_id = 116;
                    continue 'jump;
                }
                118 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    block_id = if (self.f32(actor + field::Actor_health)
                        < (0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth)))
                        && (self.selectEnemyItem(actor, 1, actor + field::Actor_enemyItem) != 0)
                    {
                        118
                    } else {
                        117
                    };
                }
                120 => {
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    block_id = 116;
                    continue 'jump;
                    block_id = 120;
                    continue 'jump;
                }
                122 => {
                    block_id = 121;
                    continue 'jump;
                }
                123 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 122;
                    continue 'jump;
                }
                124 => {
                    block_id =
                        if self.selectEnemyItem(actor, 0, actor + field::Actor_enemyItem) != 0 {
                            123
                        } else {
                            122
                        };
                }
                125 => {
                    block_id = 124;
                    continue 'jump;
                }
                126 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.randomBelow(60) + 120,
                    );
                    block_id = 121;
                    continue 'jump;
                }
                127 => {
                    block_id = 126;
                    continue 'jump;
                }
                128 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4224);
                    block_id = 127;
                    continue 'jump;
                }
                129 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4128);
                    block_id = 127;
                    continue 'jump;
                }
                130 => {
                    block_id = if (self.nextRandom() & 1) != 0 {
                        128
                    } else {
                        129
                    }
                }
                131 => {
                    block_id = 130;
                    continue 'jump;
                }
                132 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4160);
                    block_id = 126;
                    continue 'jump;
                }
                133 => {
                    block_id = if (self.i8(actor + field::Actor_behaviorDelay) as i32) > 0 {
                        131
                    } else {
                        132
                    };
                }
                134 => {
                    block_id = 133;
                    continue 'jump;
                }
                135 => {
                    block_id =
                        if self.targetInPitchRange(actor, 60.0f32 * 0.01745329238474369f32) != 0 {
                            125
                        } else {
                            134
                        };
                }
                136 => {
                    block_id = 135;
                    continue 'jump;
                }
                137 => {
                    self.selectSide(actor, 0);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.randomBelow(60) + 120,
                    );
                    block_id = 116;
                    continue 'jump;
                    block_id = 136;
                    continue 'jump;
                }
                138 => {
                    block_id = 137;
                    continue 'jump;
                }
                139 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x8000000);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 116;
                    continue 'jump;
                    block_id = 138;
                    continue 'jump;
                }
                140 => {
                    block_id = if self.hasActorMotion(actor, 2) != 0 {
                        139
                    } else {
                        138
                    };
                }
                141 => {
                    block_id = 140;
                    continue 'jump;
                }
                142 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x100000);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 116;
                    continue 'jump;
                    block_id = 141;
                    continue 'jump;
                }
                143 => {
                    block_id =
                        if (self.hasActorMotion(actor, 263) != 0) && (self.randomBelow(100) < 80) {
                            142
                        } else {
                            141
                        };
                }
                144 => {
                    block_id = 143;
                    continue 'jump;
                }
                145 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.randomBelow(60) + 120,
                    );
                    block_id = 116;
                    continue 'jump;
                    block_id = 144;
                    continue 'jump;
                }
                146 => {
                    block_id = match self.randomBelow(5) {
                        4 => 120,
                        3 => 136,
                        2 => 137,
                        1 => 144,
                        _ => 145,
                    };
                }
                147 => {
                    block_id = 146;
                    continue 'jump;
                }
                148 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.i32(actor + field::Actor_obstacleTimer).wrapping_sub(1),
                    );
                    block_id = 115;
                    continue 'jump;
                }
                149 => {
                    block_id = if self.i32(actor + field::Actor_obstacleTimer) <= 0 {
                        147
                    } else {
                        148
                    };
                }
                150 => {
                    block_id = 149;
                    continue 'jump;
                }
                151 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 114;
                    continue 'jump;
                }
                152 => block_id = if vertical == 1 { 150 } else { 151 },
                153 => {
                    block_id = 152;
                    continue 'jump;
                }
                154 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 113;
                    continue 'jump;
                }
                155 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        153
                    } else {
                        154
                    };
                }
                156 => {
                    block_id = 155;
                    continue 'jump;
                }
                157 => {
                    vertical = 2;
                    block_id = 156;
                    continue 'jump;
                }
                158 => block_id = if height > 220.0f32 { 157 } else { 156 },
                159 => {
                    block_id = 158;
                    continue 'jump;
                }
                160 => {
                    vertical = 1;
                    block_id = 159;
                    continue 'jump;
                }
                161 => block_id = if height < -220.0f32 { 160 } else { 159 },
                162 => {
                    height = self.f32((actor + field::Actor_alertPosition) + field::Vec4_y)
                        - self.f32((actor + field::Actor_position) + field::Vec4_y);
                    block_id = 161;
                    continue 'jump;
                }
                163 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 162;
                    continue 'jump;
                }
                164 => {
                    block_id = 163;
                    continue 'jump;
                }
                165 => {
                    block_id = 164;
                    continue 'jump;
                }
                166 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 82);
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    block_id = 165;
                    continue 'jump;
                }
                167 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 165;
                    continue 'jump;
                }
                168 => block_id = if vertical == 1 { 166 } else { 167 },
                169 => {
                    block_id = 168;
                    continue 'jump;
                }
                170 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        169
                    } else {
                        164
                    };
                }
                171 => {
                    block_id = 170;
                    continue 'jump;
                }
                172 => {
                    vertical = 2;
                    block_id = 171;
                    continue 'jump;
                }
                173 => block_id = if height > 220.0f32 { 172 } else { 171 },
                174 => {
                    block_id = 173;
                    continue 'jump;
                }
                175 => {
                    vertical = 1;
                    block_id = 174;
                    continue 'jump;
                }
                176 => block_id = if height < -220.0f32 { 175 } else { 174 },
                177 => {
                    height = self.f32((actor + field::Actor_alertPosition) + field::Vec4_y)
                        - self.f32((actor + field::Actor_position) + field::Vec4_y);
                    block_id = 176;
                    continue 'jump;
                }
                178 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 177;
                    continue 'jump;
                }
                179 => {
                    block_id = if ((self.u32(actor + field::Actor_flags) & 16) != 0)
                        && (({
                            let place = actor + field::Actor_retreatTurnTimer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_add(1));
                            prior_value
                        } as i32)
                            > 30)
                    {
                        178
                    } else {
                        177
                    };
                }
                180 => {
                    block_id = 179;
                    continue 'jump;
                }
                181 => {
                    input = 4160;
                    block_id = 180;
                    continue 'jump;
                }
                182 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 3;
                    continue 'jump;
                    block_id = 180;
                    continue 'jump;
                }
                183 => {
                    block_id = if !(self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        -60.0f32,
                    ) != 0)
                    {
                        181
                    } else {
                        182
                    };
                }
                184 => {
                    block_id = 183;
                    continue 'jump;
                }
                185 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 163;
                    continue 'jump;
                }
                186 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        184
                    } else {
                        185
                    };
                }
                187 => {
                    block_id = 186;
                    continue 'jump;
                }
                188 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 82);
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    block_id = 3;
                    continue 'jump;
                    block_id = 187;
                    continue 'jump;
                }
                189 => {
                    block_id = if (self.i8(actor + field::Actor_behaviorDelay) as i32) > 0 {
                        188
                    } else {
                        187
                    };
                }
                190 => {
                    block_id = 189;
                    continue 'jump;
                }
                191 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            125
                        } else {
                            150
                        },
                    );
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_i16(actor + field::Actor_wallAttempts, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 190;
                    continue 'jump;
                }
                192 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 191;
                    continue 'jump;
                }
                193 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 192;
                    continue 'jump;
                }
                194 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        193
                    } else {
                        192
                    };
                }
                195 => {
                    block_id = 194;
                    continue 'jump;
                }
                196 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_wallYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 195;
                    continue 'jump;
                }
                197 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x80000000) != 0) {
                        196
                    } else {
                        195
                    };
                }
                198 => {
                    block_id = 197;
                    continue 'jump;
                }
                199 => {
                    input = input | 16;
                    block_id = 3;
                    continue 'jump;
                    block_id = 198;
                    continue 'jump;
                }
                200 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 199;
                    continue 'jump;
                }
                201 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_retreatYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 199;
                    continue 'jump;
                }
                202 => {
                    block_id = if (((yaw as f32).abs() <= (2.0f32 * 0.01745329238474369f32))
                        || (({
                            let place = actor + field::Actor_retreatTurnTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                            changed
                        } as i32)
                            < 0))
                        || ((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
                    {
                        200
                    } else {
                        201
                    };
                }
                203 => {
                    yaw = self.f32(actor + field::Actor_retreatYaw)
                        - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
                    block_id = 202;
                    continue 'jump;
                }
                204 => {
                    self.put_i16(
                        actor + field::Actor_retreatTurnTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            16
                        } else {
                            20
                        }) as i16,
                    );
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 203;
                    continue 'jump;
                }
                205 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_retreatYaw),
                        0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                    );
                    block_id = 3;
                    continue 'jump;
                    block_id = 204;
                    continue 'jump;
                }
                206 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 70);
                    block_id = 205;
                    continue 'jump;
                }
                207 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        206
                    } else {
                        205
                    };
                }
                208 => {
                    block_id = 207;
                    continue 'jump;
                }
                209 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 208;
                    continue 'jump;
                }
                210 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_retreatYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    input = input | 16;
                    block_id = 3;
                    continue 'jump;
                    block_id = 209;
                    continue 'jump;
                }
                211 => {
                    block_id = 209;
                    continue 'jump;
                }
                212 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            2
                        } else {
                            3
                        },
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 71);
                    input = input | 16;
                    block_id = 211;
                    continue 'jump;
                }
                213 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_wallYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    input = input | 16;
                    self.put_u16(actor + field::Actor_reactionSubstep, 75);
                    block_id = 211;
                    continue 'jump;
                }
                214 => {
                    block_id = if !(self.clearSight(start2, delta2, 0x840000, 0) != 0) {
                        212
                    } else {
                        213
                    };
                }
                215 => {
                    {
                        let place = delta2 + field::Vec4_x;
                        self.put_f32(place, self.f32(place) * 100.0f32);
                    };
                    {
                        let place = delta2 + field::Vec4_z;
                        self.put_f32(place, self.f32(place) * 100.0f32);
                    };
                    block_id = 214;
                    continue 'jump;
                }
                216 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            8
                        } else {
                            10
                        },
                    );
                    self.put_f32(
                        actor + field::Actor_wallYaw,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(actor + field::Actor_wallYaw),
                        ),
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 77);
                    block_id = 3;
                    continue 'jump;
                    block_id = 215;
                    continue 'jump;
                }
                217 => {
                    block_id = if ((self.i16(actor + field::Actor_wallAttempts) as i32) > 2)
                        && (alignment > 0.9399999976158142f32)
                    {
                        216
                    } else {
                        215
                    };
                }
                218 => {
                    block_id = 217;
                    continue 'jump;
                }
                219 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 75);
                    input = input | 16;
                    block_id = 3;
                    continue 'jump;
                    block_id = 218;
                    continue 'jump;
                }
                220 => block_id = if alignment <= 0.0f32 { 219 } else { 218 },
                221 => {
                    self.defaultVector(start2);
                    self.defaultVector(delta2);
                    origin2 = start2;
                    self.storeVector(origin2, actor + field::Actor_position);
                    {
                        let place = start2 + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 80.0f32);
                    };
                    self.put_f32(
                        delta2 + field::Vec4_x,
                        self.angleSin(self.f32(actor + field::Actor_wallYaw)),
                    );
                    self.put_f32(
                        delta2 + field::Vec4_z,
                        self.angleCos(self.f32(actor + field::Actor_wallYaw)),
                    );
                    self.put_f32(
                        delta2 + field::Vec4_y,
                        self.put_f32(delta2 + field::Vec4_w, 0.0f32),
                    );
                    self.subtractVector(
                        point,
                        actor + field::Actor_alertPosition,
                        actor + field::Actor_position,
                    );
                    self.put_f32(point + field::Vec4_w, 0.0f32);
                    self.normalizeInPlace(point);
                    alignment = self.dotXYZ(delta2, point);
                    block_id = 220;
                    continue 'jump;
                }
                222 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        210
                    } else {
                        221
                    };
                }
                223 => {
                    block_id = 222;
                    continue 'jump;
                }
                224 => {
                    block_id = 223;
                    continue 'jump;
                }
                225 => {
                    self.chooseTurnDirection(actor, 3.1415927410125732f32);
                    self.put_u16(actor + field::Actor_reactionSubstep, 75);
                    block_id = 3;
                    continue 'jump;
                    block_id = 224;
                    continue 'jump;
                }
                226 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        > 120
                    {
                        225
                    } else {
                        224
                    };
                }
                227 => {
                    block_id = 226;
                    continue 'jump;
                }
                228 => {
                    block_id = 227;
                    continue 'jump;
                }
                229 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(actor + field::Actor_retreatYaw),
                        ),
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 72);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 30);
                    self.put_i16(
                        actor + field::Actor_wallAttempts,
                        self.i16(actor + field::Actor_wallAttempts).wrapping_add(1),
                    );
                    block_id = 3;
                    continue 'jump;
                    block_id = 228;
                    continue 'jump;
                }
                230 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        -self.f32(actor + field::Actor_wallYaw),
                    );
                    self.put_f32(
                        actor + field::Actor_wallYaw,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 72);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 30);
                    self.put_i16(
                        actor + field::Actor_wallAttempts,
                        self.i16(actor + field::Actor_wallAttempts).wrapping_add(1),
                    );
                    block_id = 3;
                    continue 'jump;
                    block_id = 229;
                    continue 'jump;
                }
                231 => {
                    block_id = if ((self.i16(actor + field::Actor_wallAttempts) as i32) > 2)
                        || (self.clearSight(start, delta, 0x840000, 0) != 0)
                    {
                        230
                    } else {
                        229
                    };
                }
                232 => {
                    origin = start;
                    self.storeVector(origin, actor + field::Actor_position);
                    {
                        let place = start + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 60.0f32);
                    };
                    {
                        let place = start + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (150.0f32
                                    * self.angleSin(self.f32(actor + field::Actor_wallYaw))),
                        );
                    };
                    {
                        let place = start + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (150.0f32
                                    * self.angleCos(self.f32(actor + field::Actor_wallYaw))),
                        );
                    };
                    self.put_f32(
                        delta + field::Vec4_x,
                        200.0f32 * -self.angleSin(self.f32(actor + field::Actor_retreatYaw)),
                    );
                    self.put_f32(
                        delta + field::Vec4_z,
                        200.0f32 * -self.angleCos(self.f32(actor + field::Actor_retreatYaw)),
                    );
                    self.put_f32(
                        delta + field::Vec4_y,
                        self.put_f32(delta + field::Vec4_w, 0.0f32),
                    );
                    block_id = 231;
                    continue 'jump;
                }
                233 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 232;
                    continue 'jump;
                }
                234 => {
                    input = input | 18;
                    block_id = 233;
                    continue 'jump;
                }
                235 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 90);
                    block_id = 233;
                    continue 'jump;
                }
                236 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 233;
                    continue 'jump;
                }
                237 => block_id = if roll < 80 { 235 } else { 236 },
                238 => block_id = if roll < 50 { 234 } else { 237 },
                239 => {
                    roll = self.randomBelow(100);
                    block_id = 238;
                    continue 'jump;
                }
                240 => {
                    block_id = if ((!(self.facingClearOfWall(actor) != 0)
                        && !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0))
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        239
                    } else {
                        232
                    };
                }
                241 => {
                    self.defaultVector(start);
                    self.defaultVector(delta);
                    block_id = 240;
                    continue 'jump;
                }
                242 => {
                    block_id = if self.dotXYZ(actor + field::Actor_wallNormal, along) < -0.5f32 {
                        241
                    } else {
                        228
                    };
                }
                243 => {
                    self.put_f32(
                        along + field::Vec4_x,
                        -self.angleSin(self.f32(actor + field::Actor_retreatYaw)),
                    );
                    self.put_f32(
                        along + field::Vec4_z,
                        -self.angleCos(self.f32(actor + field::Actor_retreatYaw)),
                    );
                    self.put_f32(
                        along + field::Vec4_y,
                        self.put_f32(along + field::Vec4_w, 0.0f32),
                    );
                    block_id = 242;
                    continue 'jump;
                }
                244 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 75);
                    block_id = 3;
                    continue 'jump;
                    block_id = 243;
                    continue 'jump;
                }
                245 => {
                    self.chooseTurnDirection(actor, 1.5707963705062866f32);
                    block_id = 244;
                    continue 'jump;
                }
                246 => {
                    block_id = 244;
                    continue 'jump;
                }
                247 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                - 1.5707963705062866f32,
                        ),
                    );
                    block_id = 246;
                    continue 'jump;
                }
                248 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            1.5707963705062866f32
                                + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    block_id = 246;
                    continue 'jump;
                }
                249 => {
                    block_id = if self.wrapAngle(
                        self.f32(actor + field::Actor_retreatYaw)
                            - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    ) < 0.0f32
                    {
                        247
                    } else {
                        248
                    };
                }
                250 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.bearing(
                            -self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                            -self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
                        ),
                    );
                    block_id = 249;
                    continue 'jump;
                }
                251 => {
                    block_id = if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x)
                        == 0.0f32)
                        && (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) == 0.0f32)
                    {
                        245
                    } else {
                        250
                    };
                }
                252 => {
                    block_id = 251;
                    continue 'jump;
                }
                253 => {
                    block_id = if ((self.i16(actor + field::Actor_wallAttempts) as i32) >= 4)
                        && ((self.nextRandom() & 1) != 0)
                    {
                        252
                    } else {
                        243
                    };
                }
                254 => {
                    self.defaultVector(along);
                    block_id = 253;
                    continue 'jump;
                }
                255 => {
                    block_id = if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x)
                        != 0.0f32)
                        || (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) != 0.0f32)
                    {
                        254
                    } else {
                        227
                    };
                }
                256 => {
                    block_id = 255;
                    continue 'jump;
                }
                257 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    block_id = 223;
                    continue 'jump;
                }
                258 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        256
                    } else {
                        257
                    };
                }
                259 => {
                    block_id = 258;
                    continue 'jump;
                }
                260 => {
                    self.chooseTurnDirection(actor, 1.5707963705062866f32);
                    self.put_u16(actor + field::Actor_reactionSubstep, 75);
                    block_id = 3;
                    continue 'jump;
                    block_id = 259;
                    continue 'jump;
                }
                261 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x2000000) != 0 {
                        260
                    } else {
                        259
                    };
                }
                262 => {
                    block_id = 261;
                    continue 'jump;
                }
                263 => {
                    self.chooseTurnDirection(actor, 3.1415927410125732f32);
                    self.put_u16(actor + field::Actor_reactionSubstep, 75);
                    block_id = 3;
                    continue 'jump;
                    block_id = 262;
                    continue 'jump;
                }
                264 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        60.0f32,
                    ) != 0
                    {
                        263
                    } else {
                        262
                    };
                }
                265 => {
                    block_id = 264;
                    continue 'jump;
                }
                266 => {
                    block_id = 265;
                    continue 'jump;
                }
                267 => {
                    block_id = 266;
                    continue 'jump;
                }
                268 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 110);
                    return 0;
                    block_id = 267;
                    continue 'jump;
                }
                269 => {
                    block_id = if (self.distanceSquaredXZ(
                        actor + field::Actor_homePosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    ) > self.f32(actor + field::Actor_homeRangeSquared))
                        && (self.distanceSquaredXZ(
                            actor + field::Actor_homePosition,
                            actor + field::Actor_alertPosition,
                        ) > self.f32(actor + field::Actor_homeRangeSquared))
                    {
                        268
                    } else {
                        267
                    };
                }
                270 => {
                    block_id = 269;
                    continue 'jump;
                }
                271 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 120);
                    return 0;
                    block_id = 266;
                    continue 'jump;
                }
                272 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(2)
                        & 3)
                        != 0)
                    {
                        271
                    } else {
                        266
                    };
                }
                273 => {
                    block_id =
                        if (self.u32(actor + field::Actor_reactionFlags).wrapping_shr(2) & 3) > 1 {
                            270
                        } else {
                            272
                        };
                }
                274 => {
                    block_id = 273;
                    continue 'jump;
                }
                275 => block_id = if (search & 1) != 0 { 274 } else { 265 },
                276 => {
                    block_id = 275;
                    continue 'jump;
                }
                277 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            2
                        } else {
                            3
                        },
                    );
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 71);
                    block_id = 3;
                    continue 'jump;
                    block_id = 276;
                    continue 'jump;
                }
                278 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 277;
                    continue 'jump;
                }
                279 => {
                    input = input | 16;
                    block_id = 278;
                    continue 'jump;
                }
                280 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 80);
                    block_id = 278;
                    continue 'jump;
                }
                281 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 278;
                    continue 'jump;
                }
                282 => block_id = if vertical == 1 { 280 } else { 281 },
                283 => {
                    block_id = if self.distanceSquaredXZ(
                        (actor + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_alertPosition,
                    ) > range
                    {
                        279
                    } else {
                        282
                    };
                }
                284 => {
                    block_id = 283;
                    continue 'jump;
                }
                285 => {
                    block_id = 284;
                    continue 'jump;
                }
                286 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 285;
                    continue 'jump;
                }
                287 => {
                    self.pausePursuit(actor);
                    block_id = 286;
                    continue 'jump;
                }
                288 => {
                    self.goAroundWall(actor, 0);
                    block_id = 286;
                    continue 'jump;
                }
                289 => {
                    block_id = if (self.nextRandom() & 3) != 0 {
                        287
                    } else {
                        288
                    }
                }
                290 => {
                    block_id = 289;
                    continue 'jump;
                }
                291 => {
                    block_id = if self.dropAhead(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        20.0f32,
                        100.0f32,
                    ) != 0
                    {
                        290
                    } else {
                        285
                    };
                }
                292 => {
                    block_id = 291;
                    continue 'jump;
                }
                293 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 284;
                    continue 'jump;
                }
                294 => {
                    self.pausePursuit(actor);
                    block_id = 293;
                    continue 'jump;
                }
                295 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 90);
                    block_id = 293;
                    continue 'jump;
                }
                296 => {
                    block_id = if (self.nextRandom() & 3) != 0 {
                        294
                    } else {
                        295
                    }
                }
                297 => {
                    block_id = 296;
                    continue 'jump;
                }
                298 => {
                    block_id = if (vertical != 2)
                        && (self.dropAhead(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            20.0f32,
                            340.0f32,
                        ) != 0)
                    {
                        297
                    } else {
                        284
                    };
                }
                299 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1)
                        & 1)
                        != 0)
                    {
                        292
                    } else {
                        298
                    };
                }
                300 => {
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    block_id = 299;
                    continue 'jump;
                }
                301 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 300;
                    continue 'jump;
                }
                302 => {
                    block_id = 301;
                    continue 'jump;
                }
                303 => {
                    block_id = 302;
                    continue 'jump;
                }
                304 => {
                    block_id = 303;
                    continue 'jump;
                    block_id = 303;
                    continue 'jump;
                }
                305 => {
                    self.goAroundWall(actor, 1);
                    block_id = 304;
                    continue 'jump;
                }
                306 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 90);
                    block_id = 303;
                    continue 'jump;
                    block_id = 305;
                    continue 'jump;
                }
                307 => block_id = if self.randomBelow(100) < 30 { 306 } else { 305 },
                308 => {
                    block_id = 307;
                    continue 'jump;
                }
                309 => {
                    input = 18;
                    block_id = 304;
                    continue 'jump;
                }
                310 => block_id = if self.randomBelow(100) < 10 { 308 } else { 309 },
                311 => {
                    block_id = 310;
                    continue 'jump;
                }
                312 => {
                    input = 18;
                    block_id = 303;
                    continue 'jump;
                    block_id = 311;
                    continue 'jump;
                }
                313 => {
                    block_id = 312;
                    continue 'jump;
                }
                314 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 80);
                    block_id = 303;
                    continue 'jump;
                    block_id = 313;
                    continue 'jump;
                }
                315 => block_id = if self.randomBelow(100) < 30 { 314 } else { 313 },
                316 => {
                    block_id = 315;
                    continue 'jump;
                }
                317 => {
                    block_id = match vertical {
                        0 => 311,
                        2 => 312,
                        1 => 316,
                        _ => 303,
                    };
                }
                318 => {
                    block_id = 317;
                    continue 'jump;
                }
                319 => {
                    block_id = 302;
                    continue 'jump;
                }
                320 => {
                    block_id = 319;
                    continue 'jump;
                    block_id = 319;
                    continue 'jump;
                }
                321 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 90);
                    block_id = 320;
                    continue 'jump;
                }
                322 => {
                    self.goAroundWall(actor, 1);
                    block_id = 320;
                    continue 'jump;
                }
                323 => block_id = if self.randomBelow(100) < 20 { 321 } else { 322 },
                324 => {
                    block_id = 323;
                    continue 'jump;
                }
                325 => {
                    block_id = 324;
                    continue 'jump;
                }
                326 => {
                    block_id = 319;
                    continue 'jump;
                    block_id = 325;
                    continue 'jump;
                }
                327 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 90);
                    block_id = 326;
                    continue 'jump;
                }
                328 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 80);
                    block_id = 326;
                    continue 'jump;
                }
                329 => block_id = if self.randomBelow(100) < 30 { 327 } else { 328 },
                330 => {
                    block_id = 329;
                    continue 'jump;
                }
                331 => {
                    block_id = match vertical {
                        2 => 324,
                        0 => 325,
                        1 => 330,
                        _ => 319,
                    };
                }
                332 => {
                    block_id = 331;
                    continue 'jump;
                }
                333 => {
                    block_id = if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        318
                    } else {
                        332
                    };
                }
                334 => {
                    block_id = 333;
                    continue 'jump;
                }
                335 => {
                    block_id = 301;
                    continue 'jump;
                }
                336 => {
                    self.goAroundWall(actor, 0);
                    block_id = 335;
                    continue 'jump;
                    block_id = 335;
                    continue 'jump;
                }
                337 => {
                    block_id = 336;
                    continue 'jump;
                }
                338 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 80);
                    block_id = 335;
                    continue 'jump;
                    block_id = 337;
                    continue 'jump;
                }
                339 => {
                    block_id = match vertical {
                        2 => 336,
                        0 => 337,
                        1 => 338,
                        _ => 335,
                    };
                }
                340 => {
                    block_id = 339;
                    continue 'jump;
                }
                341 => {
                    block_id = if !(self.facingClearOfWall(actor) != 0) {
                        334
                    } else {
                        340
                    };
                }
                342 => {
                    block_id = 341;
                    continue 'jump;
                }
                343 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        342
                    } else {
                        300
                    };
                }
                344 => {
                    block_id = 343;
                    continue 'jump;
                }
                345 => {
                    vertical = 2;
                    block_id = 344;
                    continue 'jump;
                }
                346 => block_id = if height > 220.0f32 { 345 } else { 344 },
                347 => {
                    block_id = 346;
                    continue 'jump;
                }
                348 => {
                    vertical = 1;
                    block_id = 347;
                    continue 'jump;
                }
                349 => block_id = if height < -220.0f32 { 348 } else { 347 },
                350 => {
                    height = self.f32((actor + field::Actor_alertPosition) + field::Vec4_y)
                        - self.f32((actor + field::Actor_position) + field::Vec4_y);
                    block_id = 349;
                    continue 'jump;
                }
                351 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 350;
                    continue 'jump;
                }
                352 => {
                    block_id = 351;
                    continue 'jump;
                }
                353 => {
                    block_id = 352;
                    continue 'jump;
                    block_id = 352;
                    continue 'jump;
                }
                354 => {
                    input = 0x8000000;
                    return input;
                    block_id = 353;
                    continue 'jump;
                }
                355 => {
                    block_id = if self.hasActorMotion(actor, 2) != 0 {
                        354
                    } else {
                        353
                    };
                }
                356 => {
                    block_id = 355;
                    continue 'jump;
                }
                357 => {
                    input = 0x100000;
                    return input;
                    block_id = 356;
                    continue 'jump;
                }
                358 => {
                    block_id =
                        if (self.hasActorMotion(actor, 263) != 0) && (self.randomBelow(100) < 80) {
                            357
                        } else {
                            356
                        };
                }
                359 => {
                    block_id = 358;
                    continue 'jump;
                }
                360 => {
                    block_id = 352;
                    continue 'jump;
                    block_id = 359;
                    continue 'jump;
                }
                361 => {
                    input = 4;
                    return input;
                    block_id = 360;
                    continue 'jump;
                }
                362 => {
                    block_id = if ((self.f32(actor + field::Actor_targetDistance) > 300.0f32)
                        && (self.f32(actor + field::Actor_health)
                            < (0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth))))
                        && (self.selectEnemyItem(actor, 1, actor + field::Actor_enemyItem) != 0)
                    {
                        361
                    } else {
                        360
                    };
                }
                363 => {
                    block_id = 362;
                    continue 'jump;
                }
                364 => {
                    block_id = 363;
                    continue 'jump;
                }
                365 => {
                    block_id = 352;
                    continue 'jump;
                    block_id = 364;
                    continue 'jump;
                }
                366 => {
                    input = 4;
                    return input;
                    block_id = 365;
                    continue 'jump;
                }
                367 => {
                    block_id = if (self.targetInPitchRange(actor, 60.0f32 * 0.01745329238474369f32)
                        != 0)
                        && (self.selectEnemyItem(actor, 0, actor + field::Actor_enemyItem) != 0)
                    {
                        366
                    } else {
                        365
                    };
                }
                368 => {
                    block_id = 367;
                    continue 'jump;
                }
                369 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 90);
                    block_id = 352;
                    continue 'jump;
                    block_id = 368;
                    continue 'jump;
                }
                370 => {
                    block_id = match self.randomBelow(10) {
                        3 => 359,
                        4 => 363,
                        2 => 364,
                        1 => 368,
                        _ => 369,
                    };
                }
                371 => {
                    block_id = 370;
                    continue 'jump;
                }
                372 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 90);
                    block_id = 351;
                    continue 'jump;
                }
                373 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        371
                    } else {
                        372
                    };
                }
                374 => {
                    block_id = 373;
                    continue 'jump;
                }
                375 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        120.0f32,
                    ) != 0
                    {
                        374
                    } else {
                        350
                    };
                }
                376 => {
                    block_id = 375;
                    continue 'jump;
                }
                377 => {
                    block_id = 376;
                    continue 'jump;
                }
                378 => {
                    block_id = 377;
                    continue 'jump;
                }
                379 => {
                    block_id = 378;
                    continue 'jump;
                }
                380 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 110);
                    return 0;
                    block_id = 379;
                    continue 'jump;
                }
                381 => {
                    block_id = if angle >= (60.0f32 * 0.01745329238474369f32) {
                        380
                    } else {
                        379
                    };
                }
                382 => {
                    angle = self.relativeBearing(
                        self.f32((actor + field::Actor_homePosition) + field::Vec4_x)
                            - self.f32((actor + field::Actor_position) + field::Vec4_x),
                        self.f32((actor + field::Actor_homePosition) + field::Vec4_z)
                            - self.f32((actor + field::Actor_position) + field::Vec4_z),
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    angle = (self.wrapAngle(
                        angle
                            - self.relativeBearing(
                                self.f32((actor + field::Actor_alertPosition) + field::Vec4_x)
                                    - self.f32((actor + field::Actor_position) + field::Vec4_x),
                                self.f32((actor + field::Actor_alertPosition) + field::Vec4_z)
                                    - self.f32((actor + field::Actor_position) + field::Vec4_z),
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            ),
                    ) as f32)
                        .abs();
                    block_id = 381;
                    continue 'jump;
                }
                383 => {
                    block_id = if (self.distanceSquaredXZ(
                        actor + field::Actor_homePosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    ) > self.f32(actor + field::Actor_homeRangeSquared))
                        && (self.distanceSquaredXZ(
                            actor + field::Actor_homePosition,
                            actor + field::Actor_alertPosition,
                        ) > self.f32(actor + field::Actor_homeRangeSquared))
                    {
                        382
                    } else {
                        378
                    };
                }
                384 => {
                    block_id = 383;
                    continue 'jump;
                }
                385 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 120);
                    return input;
                    block_id = 377;
                    continue 'jump;
                }
                386 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(2)
                        & 3)
                        != 0)
                    {
                        385
                    } else {
                        377
                    };
                }
                387 => {
                    block_id =
                        if (self.u32(actor + field::Actor_reactionFlags).wrapping_shr(2) & 3) > 1 {
                            384
                        } else {
                            386
                        };
                }
                388 => {
                    block_id = 387;
                    continue 'jump;
                }
                389 => block_id = if (search & 1) != 0 { 388 } else { 376 },
                390 => {
                    yaw = self.yawBetween(
                        actor + field::Actor_alertPosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    self.turnTowardYaw(
                        actor,
                        yaw,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 389;
                    continue 'jump;
                }
                391 => {
                    self.put_i16(actor + field::Actor_wallAttempts, 0);
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 390;
                    continue 'jump;
                }
                392 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 391;
                    continue 'jump;
                }
                393 => {
                    block_id = 392;
                    continue 'jump;
                }
                394 => {
                    self.selectSide(actor, 0);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.randomBelow(60) + 120,
                    );
                    block_id = 393;
                    continue 'jump;
                    block_id = 393;
                    continue 'jump;
                }
                395 => {
                    block_id = 394;
                    continue 'jump;
                }
                396 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x8000000);
                    self.put_i32(actor + field::Actor_obstacleTimer, 1);
                    block_id = 393;
                    continue 'jump;
                    block_id = 395;
                    continue 'jump;
                }
                397 => {
                    block_id = if self.hasActorMotion(actor, 2) != 0 {
                        396
                    } else {
                        395
                    };
                }
                398 => {
                    block_id = 397;
                    continue 'jump;
                }
                399 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.randomBelow(60) + 120,
                    );
                    block_id = 393;
                    continue 'jump;
                    block_id = 398;
                    continue 'jump;
                }
                400 => {
                    block_id = match self.randomBelow(3) {
                        2 => 394,
                        1 => 398,
                        _ => 399,
                    };
                }
                401 => {
                    block_id = 400;
                    continue 'jump;
                }
                402 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        self.i32(actor + field::Actor_obstacleTimer).wrapping_sub(1),
                    );
                    block_id = 392;
                    continue 'jump;
                }
                403 => {
                    block_id = if self.i32(actor + field::Actor_obstacleTimer) <= 0 {
                        401
                    } else {
                        402
                    };
                }
                404 => {
                    block_id = 403;
                    continue 'jump;
                }
                405 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 3;
                    continue 'jump;
                    block_id = 404;
                    continue 'jump;
                }
                406 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance)
                        > (100.0f32 + self.approachRange(actor))
                    {
                        405
                    } else {
                        404
                    };
                }
                407 => {
                    block_id = 406;
                    continue 'jump;
                }
                408 => {
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 407;
                    continue 'jump;
                }
                409 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 1);
                    block_id = 3;
                    continue 'jump;
                    block_id = 408;
                    continue 'jump;
                }
                410 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 409;
                    continue 'jump;
                }
                411 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 410;
                    continue 'jump;
                }
                412 => {
                    block_id = 411;
                    continue 'jump;
                }
                413 => {
                    self.sidestepFor(actor, 32, 30);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    block_id = 3;
                    continue 'jump;
                    block_id = 412;
                    continue 'jump;
                }
                414 => {
                    input = input | 2;
                    block_id = 3;
                    continue 'jump;
                    block_id = 413;
                    continue 'jump;
                }
                415 => {
                    block_id = if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        414
                    } else {
                        413
                    };
                }
                416 => {
                    block_id = 415;
                    continue 'jump;
                }
                417 => {
                    block_id = if !(self.facingClearOfWall(actor) != 0)
                        && (({
                            let place = actor + field::Actor_retreatTurnTimer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_add(1));
                            prior_value
                        } as i32)
                            > 60)
                    {
                        416
                    } else {
                        412
                    };
                }
                418 => {
                    block_id = 417;
                    continue 'jump;
                }
                419 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    block_id = 411;
                    continue 'jump;
                }
                420 => {
                    block_id = if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
                        418
                    } else {
                        419
                    };
                }
                421 => {
                    block_id = 420;
                    continue 'jump;
                }
                422 => {
                    block_id = if self.u32(actor + field::Actor_reactionInput) != 0 {
                        421
                    } else {
                        410
                    };
                }
                423 => {
                    block_id = 422;
                    continue 'jump;
                }
                424 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (((self.randomBelow(90) + 60) / 2) * 50) / 60
                        } else {
                            (self.randomBelow(90) + 60) / 2
                        },
                    );
                    block_id = 423;
                    continue 'jump;
                }
                425 => {
                    block_id = 424;
                    continue 'jump;
                }
                426 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x80000000);
                    self.put_u16(actor + field::Actor_reactionSubstep, 152);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 425;
                    continue 'jump;
                }
                427 => {
                    block_id = 425;
                    continue 'jump;
                    block_id = 426;
                    continue 'jump;
                }
                428 => {
                    block_id = 427;
                    continue 'jump;
                }
                429 => {
                    block_id = 428;
                    continue 'jump;
                }
                430 => {
                    self.sidestepFor(actor, 32, 15);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 429;
                    continue 'jump;
                }
                431 => {
                    block_id = if (self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - height)
                        < -100.0f32
                    {
                        430
                    } else {
                        429
                    };
                }
                432 => {
                    height = self.heightAhead(actor, angle, -120.0f32);
                    block_id = 431;
                    continue 'jump;
                }
                433 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1)
                        & 1)
                        != 0)
                    {
                        432
                    } else {
                        428
                    };
                }
                434 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4240);
                    block_id = 433;
                    continue 'jump;
                }
                435 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    block_id = 427;
                    continue 'jump;
                }
                436 => {
                    block_id = if !(self.unsafeGround(actor, angle, -120.0f32) != 0) {
                        434
                    } else {
                        435
                    };
                }
                437 => {
                    angle = self.wrapAngle(
                        1.5707963705062866f32
                            + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    block_id = 436;
                    continue 'jump;
                }
                438 => {
                    block_id = 425;
                    continue 'jump;
                    block_id = 437;
                    continue 'jump;
                }
                439 => {
                    block_id = 438;
                    continue 'jump;
                }
                440 => {
                    block_id = 439;
                    continue 'jump;
                }
                441 => {
                    self.sidestepFor(actor, 32, 15);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 440;
                    continue 'jump;
                }
                442 => {
                    block_id = if (self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - height)
                        < -100.0f32
                    {
                        441
                    } else {
                        440
                    };
                }
                443 => {
                    height = self.heightAhead(actor, angle, 120.0f32);
                    block_id = 442;
                    continue 'jump;
                }
                444 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1)
                        & 1)
                        != 0)
                    {
                        443
                    } else {
                        439
                    };
                }
                445 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4144);
                    block_id = 444;
                    continue 'jump;
                }
                446 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    block_id = 438;
                    continue 'jump;
                }
                447 => {
                    block_id = if !(self.unsafeGround(actor, angle, 120.0f32) != 0) {
                        445
                    } else {
                        446
                    };
                }
                448 => {
                    angle = self.wrapAngle(
                        1.5707963705062866f32
                            + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    block_id = 447;
                    continue 'jump;
                }
                449 => {
                    block_id = 425;
                    continue 'jump;
                    block_id = 448;
                    continue 'jump;
                }
                450 => {
                    block_id = 449;
                    continue 'jump;
                }
                451 => {
                    block_id = 450;
                    continue 'jump;
                }
                452 => {
                    self.sidestepFor(actor, 32, 15);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 451;
                    continue 'jump;
                }
                453 => {
                    block_id = if (self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - height)
                        < -100.0f32
                    {
                        452
                    } else {
                        451
                    };
                }
                454 => {
                    height = self.heightAhead(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        -120.0f32,
                    );
                    block_id = 453;
                    continue 'jump;
                }
                455 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1)
                        & 1)
                        != 0)
                    {
                        454
                    } else {
                        450
                    };
                }
                456 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4160);
                    block_id = 455;
                    continue 'jump;
                }
                457 => {
                    block_id = 425;
                    continue 'jump;
                    block_id = 456;
                    continue 'jump;
                }
                458 => {
                    block_id = if (self.i8(actor + field::Actor_behaviorDelay) as i32) > 0 {
                        457
                    } else {
                        456
                    };
                }
                459 => {
                    block_id = 458;
                    continue 'jump;
                }
                460 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    block_id = 449;
                    continue 'jump;
                }
                461 => {
                    block_id = if !(self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        -120.0f32,
                    ) != 0)
                    {
                        459
                    } else {
                        460
                    };
                }
                462 => {
                    block_id = 461;
                    continue 'jump;
                }
                463 => {
                    block_id = 425;
                    continue 'jump;
                    block_id = 462;
                    continue 'jump;
                }
                464 => {
                    block_id = 463;
                    continue 'jump;
                }
                465 => {
                    block_id = 464;
                    continue 'jump;
                }
                466 => {
                    self.sidestepFor(actor, 32, 15);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 465;
                    continue 'jump;
                }
                467 => {
                    block_id = if (self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - height)
                        < -100.0f32
                    {
                        466
                    } else {
                        465
                    };
                }
                468 => {
                    height = self.heightAhead(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        120.0f32,
                    );
                    block_id = 467;
                    continue 'jump;
                }
                469 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1)
                        & 1)
                        != 0)
                    {
                        468
                    } else {
                        464
                    };
                }
                470 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4112);
                    block_id = 469;
                    continue 'jump;
                }
                471 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    block_id = 463;
                    continue 'jump;
                }
                472 => {
                    block_id = if !(self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        120.0f32,
                    ) != 0)
                    {
                        470
                    } else {
                        471
                    };
                }
                473 => {
                    block_id = 472;
                    continue 'jump;
                }
                474 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    block_id = 425;
                    continue 'jump;
                    block_id = 473;
                    continue 'jump;
                }
                475 => {
                    block_id = 474;
                    continue 'jump;
                }
                476 => {
                    block_id = match self.randomBelow(6) {
                        5 => 426,
                        4 => 437,
                        3 => 448,
                        2 => 462,
                        1 => 473,
                        0 => 474,
                        _ => 475,
                    };
                }
                477 => {
                    block_id = 476;
                    continue 'jump;
                }
                478 => {
                    block_id = 424;
                    continue 'jump;
                }
                479 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x80000000);
                    self.put_u16(actor + field::Actor_reactionSubstep, 152);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 478;
                    continue 'jump;
                }
                480 => {
                    self.sidestepFor(actor, 128, 30);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 479;
                    continue 'jump;
                }
                481 => {
                    self.sidestepFor(actor, 32, 30);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    return self.u32(actor + field::Actor_reactionInput);
                    block_id = 480;
                    continue 'jump;
                }
                482 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    block_id = 478;
                    continue 'jump;
                    block_id = 481;
                    continue 'jump;
                }
                483 => {
                    block_id = match self.randomBelow(4) {
                        3 => 479,
                        2 => 480,
                        1 => 481,
                        _ => 482,
                    };
                }
                484 => {
                    block_id = 483;
                    continue 'jump;
                }
                485 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance) < 1500.0f32 {
                        477
                    } else {
                        484
                    };
                }
                486 => {
                    block_id = 485;
                    continue 'jump;
                }
                487 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } <= 0
                    {
                        486
                    } else {
                        423
                    };
                }
                488 => {
                    block_id = 487;
                    continue 'jump;
                }
                489 => {
                    self.put_i32(
                        actor + field::Actor_maneuverTime,
                        self.put_i32(
                            actor + field::Actor_obstacleTimer,
                            self.put_i16(actor + field::Actor_retreatTurnTimer, 0) as i32,
                        ),
                    );
                    self.put_i16(actor + field::Actor_wallAttempts, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 3;
                    continue 'jump;
                    block_id = 488;
                    continue 'jump;
                }
                490 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (((self.randomBelow(120) + 480) / 2) * 50) / 60
                        } else {
                            (self.randomBelow(120) + 480) / 2
                        },
                    );
                    block_id = 489;
                    continue 'jump;
                }
                491 => {
                    block_id = if self.i32(actor + field::Actor_reactionTimer) <= 0 {
                        490
                    } else {
                        489
                    };
                }
                492 => {
                    block_id = 491;
                    continue 'jump;
                }
                493 => {
                    block_id = match self.u16(actor + field::Actor_reactionSubstep) as i32 {
                        200 => 4,
                        152 => 8,
                        151 => 13,
                        150 => 18,
                        121 => 48,
                        120 => 49,
                        111 => 74,
                        110 => 75,
                        100 => 76,
                        93 => 91,
                        92 => 106,
                        91 => 107,
                        90 => 112,
                        82 => 162,
                        81 => 190,
                        80 => 191,
                        77 => 198,
                        76 => 203,
                        75 => 204,
                        72 => 208,
                        71 => 276,
                        70 => 277,
                        51 => 390,
                        50 => 391,
                        41 => 407,
                        40 => 408,
                        2 => 409,
                        1 => 488,
                        0 => 492,
                        _ => 3,
                    };
                }
                494 => {
                    block_id = 493;
                    continue 'jump;
                }
                495 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 494;
                    continue 'jump;
                }
                496 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x10000) != 0 {
                        495
                    } else {
                        494
                    };
                }
                497 => {
                    input = 0;
                    vertical = 0;
                    self.defaultVector(point);
                    block_id = 496;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
