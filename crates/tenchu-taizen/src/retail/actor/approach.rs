use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn approachAlertPosition(
        &self,
        actor: i32,
        range: f32,
        search: i32,
        result: i32,
    ) -> u32 {
        let locals = self.locals(48);
        let mut vertical: i32 = 0;
        let mut input: u32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut dy: f32 = 0.0f32;
        let along = locals.at(0);
        let start = locals.at(16);
        let delta = locals.at(32);
        let mut origin: i32 = 0;
        let mut block_id = 123;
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
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    block_id = 3;
                    continue 'jump;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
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
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 70);
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        21
                    } else {
                        20
                    };
                }
                23 => {
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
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
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = 24;
                    continue 'jump;
                }
                27 => {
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
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_wallYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    input = input | 16;
                    self.put_u16(actor + field::Actor_reactionSubstep, 1);
                    block_id = 26;
                    continue 'jump;
                }
                29 => {
                    block_id = if !(self.clearSight(start, delta, 0x840000, 0) != 0) {
                        27
                    } else {
                        28
                    };
                }
                30 => {
                    self.defaultVector(start);
                    self.defaultVector(delta);
                    origin = start;
                    self.storeVector(origin, actor + field::Actor_position);
                    {
                        let place = start + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 80.0f32);
                    };
                    self.put_f32(
                        delta + field::Vec4_x,
                        100.0f32 * self.angleSin(self.f32(actor + field::Actor_wallYaw)),
                    );
                    self.put_f32(
                        delta + field::Vec4_z,
                        100.0f32 * self.angleCos(self.f32(actor + field::Actor_wallYaw)),
                    );
                    self.put_f32(
                        delta + field::Vec4_y,
                        self.put_f32(delta + field::Vec4_w, 0.0f32),
                    );
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        25
                    } else {
                        30
                    };
                }
                32 => {
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 1);
                    block_id = 3;
                    continue 'jump;
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        > 120
                    {
                        34
                    } else {
                        33
                    };
                }
                36 => {
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(actor + field::Actor_retreatYaw),
                        ),
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 72);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 60);
                    block_id = 3;
                    continue 'jump;
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    block_id = if self.dotXYZ(actor + field::Actor_wallNormal, along) < -0.5f32 {
                        38
                    } else {
                        37
                    };
                }
                40 => {
                    self.defaultVector(along);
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
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    block_id = if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x)
                        != 0.0f32)
                        || (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) != 0.0f32)
                    {
                        40
                    } else {
                        36
                    };
                }
                42 => {
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    block_id = 32;
                    continue 'jump;
                }
                44 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        42
                    } else {
                        43
                    };
                }
                45 => {
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    self.put_i32(result, 2);
                    block_id = 3;
                    continue 'jump;
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        30.0f32,
                    ) != 0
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
                    self.put_i32(result, 2);
                    return 0;
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    block_id = if (self.i16(actor + field::Actor_wallAttempts) as i32) > 5 {
                        49
                    } else {
                        48
                    };
                }
                51 => {
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    self.put_i32(result, 1);
                    return 0;
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    block_id = if self.distanceSquaredXZ(
                        (actor + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_alertPosition,
                    ) <= range
                    {
                        52
                    } else {
                        51
                    };
                }
                54 => {
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        },
                    );
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_i16(
                        actor + field::Actor_wallAttempts,
                        self.i16(actor + field::Actor_wallAttempts).wrapping_add(1),
                    );
                    self.put_u16(actor + field::Actor_reactionSubstep, 71);
                    block_id = 3;
                    continue 'jump;
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    input = input | 16;
                    block_id = 3;
                    continue 'jump;
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 70);
                    input = input | 16;
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    block_id = if self.wallHeading(
                        actor,
                        actor + field::Actor_wallYaw,
                        actor + field::Actor_retreatYaw,
                        actor + field::Actor_alertPosition,
                    ) != 0
                    {
                        59
                    } else {
                        58
                    };
                }
                61 => {
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_add(1));
                        changed
                    } > 80
                    {
                        61
                    } else {
                        57
                    };
                }
                63 => {
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 70);
                    input = input | 16;
                    block_id = 64;
                    continue 'jump;
                }
                66 => {
                    block_id = if self.wallHeading(
                        actor,
                        actor + field::Actor_wallYaw,
                        actor + field::Actor_retreatYaw,
                        actor + field::Actor_alertPosition,
                    ) != 0
                    {
                        65
                    } else {
                        64
                    };
                }
                67 => {
                    block_id = 66;
                    continue 'jump;
                }
                68 => {
                    self.put_i32(result, 2);
                    return 0;
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    block_id = if (vertical != 0) && (distance <= 40000.0f32) {
                        68
                    } else {
                        67
                    };
                }
                70 => {
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    input = input | 18;
                    block_id = 3;
                    continue 'jump;
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    block_id = if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        71
                    } else {
                        70
                    };
                }
                73 => {
                    block_id = 72;
                    continue 'jump;
                }
                74 => {
                    block_id = if !(self.facingClearOfWall(actor) != 0) {
                        73
                    } else {
                        63
                    };
                }
                75 => {
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    block_id = 56;
                    continue 'jump;
                }
                77 => {
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    self.put_i32(result, 2);
                    block_id = 3;
                    continue 'jump;
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    block_id = if self.dropAhead(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        20.0f32,
                        100.0f32,
                    ) != 0
                    {
                        78
                    } else {
                        77
                    };
                }
                80 => {
                    block_id = 79;
                    continue 'jump;
                }
                81 => {
                    input = input | 18;
                    block_id = 3;
                    continue 'jump;
                    block_id = 76;
                    continue 'jump;
                }
                82 => {
                    block_id = if (vertical != 2)
                        && (self.dropAhead(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            20.0f32,
                            340.0f32,
                        ) != 0)
                    {
                        81
                    } else {
                        76
                    };
                }
                83 => {
                    block_id = if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1)
                        & 1)
                        != 0)
                    {
                        80
                    } else {
                        82
                    };
                }
                84 => {
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    block_id = 83;
                    continue 'jump;
                }
                85 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        75
                    } else {
                        84
                    };
                }
                86 => {
                    block_id = 85;
                    continue 'jump;
                }
                87 => {
                    vertical = 2;
                    block_id = 86;
                    continue 'jump;
                }
                88 => block_id = if dy > 220.0f32 { 87 } else { 86 },
                89 => {
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    vertical = 1;
                    block_id = 89;
                    continue 'jump;
                }
                91 => block_id = if dy < -220.0f32 { 90 } else { 89 },
                92 => {
                    dy = self.f32((actor + field::Actor_alertPosition) + field::Vec4_y)
                        - self.f32((actor + field::Actor_position) + field::Vec4_y);
                    block_id = 91;
                    continue 'jump;
                }
                93 => {
                    self.put_i32(result, 2);
                    block_id = 3;
                    continue 'jump;
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        30.0f32,
                    ) != 0
                    {
                        93
                    } else {
                        92
                    };
                }
                95 => {
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    self.put_i32(result, 1);
                    return 0;
                    block_id = 95;
                    continue 'jump;
                }
                97 => block_id = if distance <= range { 96 } else { 95 },
                98 => {
                    distance = self.distanceSquaredXZ(
                        (actor + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_alertPosition,
                    );
                    block_id = 97;
                    continue 'jump;
                }
                99 => {
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    self.put_i32(result, 2);
                    return 0;
                    block_id = 99;
                    continue 'jump;
                }
                101 => {
                    block_id = if distance > self.f32(actor + field::Actor_homeRangeSquared) {
                        100
                    } else {
                        99
                    };
                }
                102 => {
                    distance = self.distanceSquaredXZ(
                        actor + field::Actor_homePosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    block_id = 101;
                    continue 'jump;
                }
                103 => {
                    block_id = if (((search & 1) != 0) && (search != 0))
                        && ((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(2) & 3) > 1)
                    {
                        102
                    } else {
                        98
                    };
                }
                104 => {
                    block_id = 103;
                    continue 'jump;
                }
                105 => {
                    block_id = 104;
                    continue 'jump;
                }
                106 => {
                    block_id = 105;
                    continue 'jump;
                    block_id = 105;
                    continue 'jump;
                }
                107 => {
                    block_id = 106;
                    continue 'jump;
                }
                108 => {
                    block_id = 105;
                    continue 'jump;
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    input = 256;
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    block_id = if (self.i16(data::difficulty) as i32) > 1 {
                        109
                    } else {
                        108
                    };
                }
                111 => {
                    block_id = 110;
                    continue 'jump;
                }
                112 => {
                    self.put_i32(result, 2);
                    return 0;
                    block_id = 111;
                    continue 'jump;
                }
                113 => {
                    block_id =
                        match self.u32(actor + field::Actor_reactionFlags).wrapping_shr(4) & 7 {
                            1 => 106,
                            3 => 107,
                            2 => 111,
                            0 => 112,
                            _ => 105,
                        };
                }
                114 => {
                    block_id = 113;
                    continue 'jump;
                }
                115 => block_id = if (search & 1) != 0 { 114 } else { 104 },
                116 => {
                    self.turnTowardYaw(
                        actor,
                        self.yawBetween(
                            actor + field::Actor_alertPosition,
                            (actor + 80) + field::Actor_collisionCenter,
                        ),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 115;
                    continue 'jump;
                }
                117 => {
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 116;
                    continue 'jump;
                }
                118 => {
                    self.put_i16(actor + field::Actor_wallAttempts, 0);
                    self.put_u16(
                        actor + field::Actor_reactionSubstep,
                        self.u16(actor + field::Actor_reactionSubstep)
                            .wrapping_add(1),
                    );
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    block_id = match self.u16(actor + field::Actor_reactionSubstep) as i32 {
                        200 => 4,
                        152 => 8,
                        151 => 13,
                        150 => 18,
                        100 => 19,
                        72 => 23,
                        71 => 54,
                        70 => 55,
                        2 => 116,
                        1 => 117,
                        0 => 118,
                        _ => 3,
                    };
                }
                120 => {
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 120;
                    continue 'jump;
                }
                122 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x10000) != 0 {
                        121
                    } else {
                        120
                    };
                }
                123 => {
                    vertical = 0;
                    input = 0;
                    self.put_i32(result, 0);
                    block_id = 122;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
