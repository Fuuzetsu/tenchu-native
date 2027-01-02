use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn advancePatrol(&self, actor: i32) {
        self.put_u16(
            actor + field::Actor_routeStep,
            self.u16(actor + field::Actor_routeStep).wrapping_add(1),
        );
        {
            let place = actor + field::Actor_routeFlags;
            self.put_u32(place, self.u32(place) & !0x80000000);
        };
    }
    pub(crate) fn branchPatrol(&self, actor: i32, step: i32) {
        self.put_u16(
            actor + field::Actor_routeIndex,
            self.u16(step + field::PatrolStep_argument),
        );
        self.put_u16(
            actor + field::Actor_routeStep,
            self.i16(step + field::PatrolStep_option) as u16,
        );
        self.put_i16(step + field::PatrolStep_counter, 0);
        {
            let place = actor + field::Actor_routeFlags;
            self.put_u32(place, self.u32(place) & !0x80000000);
        };
    }
    pub(crate) fn pauseToLook(&self, actor: i32) -> i32 {
        if matches!(self.orders(actor).patrol, crate::practice::Patrol::Route) {
            return 0;
        }
        let mut steps: i32 = 0;
        match self.i16(data::difficulty) as i32 {
            1 => steps = 20,
            2 => steps = 15,
            _ => {
                return 0;
            }
        }
        if (self.i8(actor + field::Actor_stepCount) as i32) > steps {
            self.put_f32(
                actor + field::Actor_retreatYaw,
                self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
            );
            self.put_i8(actor + field::Actor_stepCount, 0);
            self.put_u16(actor + field::Actor_reactionStep, 80);
            return 1;
        }
        0
    }
    pub(crate) fn haltAtEdge(&self, actor: i32) {
        self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x80000);
        };
        self.put_i16(
            actor + field::Actor_searchTimer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                150
            } else {
                180
            }) as i16,
        );
        self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
    }
    pub(crate) fn rejoinRoute(&self, actor: i32) {
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        self.startPatrolStep(actor);
        self.put_i16(actor + field::Actor_routeObstacle, 0);
    }
    pub(crate) fn runPatrol(&self, actor: i32) -> u32 {
        if let Some(input) = self.patrol_input(actor) {
            return input;
        }
        let locals = self.locals(112);
        let mut step: i32 = 0;
        let mut input: u32 = 0;
        let point = locals.at(0);
        let mut yaw: f32 = 0.0f32;
        let mut turn: i32 = 0;
        let along = locals.at(16);
        let start = locals.at(32);
        let delta = locals.at(48);
        let mut origin: i32 = 0;
        let start2 = locals.at(64);
        let delta2 = locals.at(80);
        let toward = locals.at(96);
        let mut origin2: i32 = 0;
        let mut alignment: f32 = 0.0f32;
        let mut block_id = 348;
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
                    self.investigatePosition(actor, point, 1);
                    return input;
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
                    return input;
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    self.searchPosition(actor, point, 1);
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    block_id = if ((self.u16(actor + field::Actor_reaction) as i32) != 5)
                        || !(self.i16(actor + field::Actor_investigateDelay) != 0)
                    {
                        7
                    } else {
                        6
                    };
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    block_id = if (self.u16(actor + field::Actor_reaction) as i32) < 7 {
                        9
                    } else {
                        5
                    };
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    block_id = match self.hearNoise(actor, point) {
                        2 => 4,
                        1 => 11,
                        _ => 3,
                    };
                }
                13 => {
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    return input;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = if !((self
                        .u32(data::gameFrame)
                        .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
                        & 15)
                        != 0)
                        && (self.investigateActor(actor, 1) != 0)
                    {
                        14
                    } else {
                        13
                    };
                }
                16 => {
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    return input;
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    block_id = if self.checkItemDistraction(actor) != 0 {
                        17
                    } else {
                        16
                    };
                }
                19 => {
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = if ((((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
                        && ((self.u16(actor + field::Actor_behavior) as i32) != 14))
                        && ((self.u16(actor + field::Actor_behavior) as i32) != 7))
                        && (self.beginEnemySearch(actor, 1) != 0)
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
                    self.endInvestigation(actor, 1);
                    block_id = 2;
                    continue 'jump;
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    block_id = if (self.u16(actor + field::Actor_detectionState) as i32) == 17 {
                        23
                    } else {
                        22
                    };
                }
                25 => {
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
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
                        self.randomBelow(45) + 23,
                    );
                    {
                        let place = actor + field::Actor_reactionInput;
                        self.put_u32(place, self.u32(place) | 16);
                    };
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x2000000) != 0 {
                        26
                    } else {
                        25
                    };
                }
                28 => {
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    block_id = 29;
                    continue 'jump;
                }
                32 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.put_u16(actor + field::Actor_reactionSubstep, 200);
                    block_id = 31;
                    continue 'jump;
                }
                34 => {
                    block_id = if (self.u16(actor + field::Actor_behavior) as i32) != 14 {
                        32
                    } else {
                        33
                    };
                }
                35 => {
                    self.put_u16(
                        actor + field::Actor_routeStep,
                        self.u16(actor + field::Actor_routeStep).wrapping_add(1),
                    );
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    block_id = if ((self.u16(actor + field::Actor_behavior) as i32) != 14)
                        && ((self.u16(actor + field::Actor_behavior) as i32) != 7)
                    {
                        30
                    } else {
                        35
                    };
                }
                37 => {
                    self.investigatePlayers(actor, 1);
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = if ((self.u32(actor + field::Actor_flags) & 0x1000000) != 0)
                        || ((self.u16(actor + field::Actor_detectionState) as i32) > 7)
                    {
                        37
                    } else {
                        28
                    };
                }
                39 => {
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    block_id = if ((((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
                        && ((self.u16(actor + field::Actor_behavior) as i32) != 14))
                        && ((self.u16(actor + field::Actor_behavior) as i32) != 7))
                        && (self.beginEnemySearch(actor, 1) != 0)
                    {
                        40
                    } else {
                        39
                    };
                }
                42 => {
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    return input;
                    block_id = 42;
                    continue 'jump;
                }
                44 => {
                    return 0;
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    block_id = if ((self.u16(actor + field::Actor_behavior) as i32) != 29)
                        && (self.checkPatrolAlert(actor) != 0)
                    {
                        44
                    } else {
                        43
                    };
                }
                46 => {
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    block_id = if (self.u16(actor + field::Actor_spawnVariant) as i32) == 84 {
                        46
                    } else {
                        42
                    };
                }
                48 => {
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    return input;
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    block_id = if self.skipEnemyReaction(actor) != 0 {
                        49
                    } else {
                        48
                    }
                }
                51 => {
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    return input;
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    block_id = if (self.u16(actor + field::Actor_behavior) as i32) == 31 {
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
                    return input;
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    block_id = if (self.u16(actor + field::Actor_spawnVariant) as i32) == 82 {
                        55
                    } else {
                        54
                    };
                }
                57 => {
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    self.put_i16(
                        actor + field::Actor_cueState,
                        self.i16(
                            (((data::roster + field::ActorRoster_script)
                                + field::PatrolScript_cues)
                                + (self.i16(actor + field::Actor_cueIndex) as i32) * 16)
                                + field::PatrolCue_state,
                        ),
                    );
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    self.playMotion(actor, 8, 6);
                    self.advancePatrol(actor);
                    self.put_u16(actor + field::Actor_reactionStep, 1);
                    block_id = 59;
                    continue 'jump;
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, 262, 6);
                    block_id = 59;
                    continue 'jump;
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, 144, 6);
                    self.put_i16(
                        (data::roster + field::ActorRoster_script) + field::PatrolScript_sound,
                        self.i16(
                            self.i32(
                                (((data::roster + field::ActorRoster_script)
                                    + field::PatrolScript_cues)
                                    + (self.i16(actor + field::Actor_cueIndex) as i32) * 16)
                                    + field::PatrolCue_command,
                            ) + field::PatrolCue_sound,
                        ),
                    );
                    self.playSoundAtActor(
                        (self.i16(
                            self.i32(
                                (((data::roster + field::ActorRoster_script)
                                    + field::PatrolScript_cues)
                                    + (self.i16(actor + field::Actor_cueIndex) as i32) * 16)
                                    + field::PatrolCue_command,
                            ) + field::PatrolCue_sound,
                        ) as u16) as u32,
                        self.i32(
                            (((data::roster + field::ActorRoster_script)
                                + field::PatrolScript_cues)
                                + (self.i16(actor + field::Actor_cueIndex) as i32) * 16)
                                + field::PatrolCue_actor,
                        ),
                    );
                    block_id = 59;
                    continue 'jump;
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    block_id = 59;
                    continue 'jump;
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    block_id = match self.i16(
                        (((data::roster + field::ActorRoster_script) + field::PatrolScript_cues)
                            + (self.i16(actor + field::Actor_cueIndex) as i32) * 16)
                            + field::PatrolCue_state,
                    ) as i32
                    {
                        3 => 60,
                        2 => 61,
                        1 => 62,
                        0 => 63,
                        _ => 59,
                    };
                }
                65 => {
                    block_id = 64;
                    continue 'jump;
                }
                66 => {
                    block_id = if (self.i16(actor + field::Actor_cueState) as i32)
                        != (self.i16(
                            (((data::roster + field::ActorRoster_script)
                                + field::PatrolScript_cues)
                                + (self.i16(actor + field::Actor_cueIndex) as i32) * 16)
                                + field::PatrolCue_state,
                        ) as i32)
                    {
                        65
                    } else {
                        58
                    };
                }
                67 => {
                    block_id = 66;
                    continue 'jump;
                }
                68 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    self.put_u16(actor + field::Actor_reactionStep, 1);
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    input = input | (turn as u32);
                    self.put_i16(actor + field::Actor_patrolTurn, turn as i16);
                    block_id = 68;
                    continue 'jump;
                }
                71 => {
                    block_id = if ((((turn & 32) != 0)
                        && (((self.i16(actor + field::Actor_patrolTurn) as i32) & 128) != 0))
                        || (((turn & 128) != 0)
                            && (((self.i16(actor + field::Actor_patrolTurn) as i32) & 32) != 0)))
                        || (({
                            let place = actor + field::Actor_lookTimer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_sub(1));
                            prior_value
                        } as i32)
                            < 0)
                    {
                        69
                    } else {
                        70
                    };
                }
                72 => {
                    turn = self.turnInputForYaw(actor, self.f32(actor + field::Actor_retreatYaw));
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 72;
                    continue 'jump;
                }
                74 => {
                    self.put_i16(actor + field::Actor_lookTimer, 90);
                    self.put_i16(actor + field::Actor_patrolTurn, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 73;
                    continue 'jump;
                }
                75 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        74
                    } else {
                        73
                    };
                }
                76 => {
                    block_id = 75;
                    continue 'jump;
                }
                77 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    block_id = if ({
                        let place = actor + field::Actor_lookTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        < 0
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
                    block_id = 57;
                    continue 'jump;
                    block_id = 80;
                    continue 'jump;
                }
                82 => {
                    self.put_i16(actor + field::Actor_lookTimer, 90);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    input = input | 0x80000000;
                    block_id = 82;
                    continue 'jump;
                }
                84 => block_id = if !(self.randomBelow(8) != 0) { 83 } else { 82 },
                85 => {
                    block_id = 84;
                    continue 'jump;
                }
                86 => {
                    input = input | (turn as u32);
                    self.put_i16(actor + field::Actor_patrolTurn, turn as i16);
                    block_id = 81;
                    continue 'jump;
                }
                87 => {
                    block_id = if ((((turn & 32) != 0)
                        && (((self.i16(actor + field::Actor_patrolTurn) as i32) & 128) != 0))
                        || (((turn & 128) != 0)
                            && (((self.i16(actor + field::Actor_patrolTurn) as i32) & 32) != 0)))
                        || (({
                            let place = actor + field::Actor_lookTimer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_sub(1));
                            prior_value
                        } as i32)
                            < 0)
                    {
                        85
                    } else {
                        86
                    };
                }
                88 => {
                    yaw = self.yawBetween(
                        (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    turn = self.turnInputForYaw(actor, yaw);
                    block_id = 87;
                    continue 'jump;
                }
                89 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    self.put_i16(actor + field::Actor_lookTimer, 90);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 89;
                    continue 'jump;
                }
                91 => {
                    block_id = if ({
                        let place = actor + field::Actor_lookTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        < 0
                    {
                        90
                    } else {
                        89
                    };
                }
                92 => {
                    block_id = 91;
                    continue 'jump;
                }
                93 => {
                    self.put_i16(actor + field::Actor_patrolTurn, 0);
                    self.put_i16(
                        actor + field::Actor_lookTimer,
                        (if (self.i16(data::difficulty) as i32) == 2 {
                            10
                        } else {
                            30
                        }) as i16,
                    );
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    input = 0x800000;
                    self.put_u16(actor + field::Actor_reactionStep, 5);
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    block_id = if ({
                        let place = actor + field::Actor_behaviorTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        <= 0
                    {
                        95
                    } else {
                        94
                    };
                }
                97 => {
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 97;
                    continue 'jump;
                }
                99 => {
                    self.put_u16(actor + field::Actor_reactionStep, 5);
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    block_id = if ((self.i32(actor + field::Actor_motion) as u32) < 230)
                        || ((self.i32(actor + field::Actor_motion) as u32) >= 233)
                    {
                        99
                    } else {
                        98
                    };
                }
                101 => {
                    block_id = 100;
                    continue 'jump;
                }
                102 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 101;
                    continue 'jump;
                }
                103 => {
                    self.put_u16(actor + field::Actor_reactionStep, 50);
                    block_id = 102;
                    continue 'jump;
                }
                104 => {
                    block_id = if self.i32(actor + field::Actor_motion) != 151 {
                        103
                    } else {
                        102
                    };
                }
                105 => {
                    block_id = 104;
                    continue 'jump;
                }
                106 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 105;
                    continue 'jump;
                }
                107 => {
                    block_id = 106;
                    continue 'jump;
                }
                108 => {
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.i16(actor + field::Actor_behaviorTimer).wrapping_sub(1),
                    );
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance) <= 300.0f32 {
                        108
                    } else {
                        107
                    };
                }
                110 => {
                    block_id = 109;
                    continue 'jump;
                }
                111 => {
                    input = 0x80000000;
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_behaviorTimer, -1);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 110;
                    continue 'jump;
                }
                112 => {
                    block_id = 110;
                    continue 'jump;
                }
                113 => {
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.randomBelow(120) as i16,
                    );
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    block_id = 112;
                    continue 'jump;
                }
                114 => {
                    block_id = if ({
                        let place = actor + field::Actor_chargeStep;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 1200
                    {
                        113
                    } else {
                        112
                    };
                }
                115 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, -1);
                    block_id = 114;
                    continue 'jump;
                }
                116 => {
                    block_id = if (self.i16(actor + field::Actor_behaviorTimer) as i32) < 0 {
                        115
                    } else {
                        110
                    };
                }
                117 => {
                    block_id = if (self.i16(actor + field::Actor_behaviorTimer) as i32) == 0 {
                        111
                    } else {
                        116
                    };
                }
                118 => {
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    block_id = if self.i32(actor + field::Actor_motion) == 152 {
                        118
                    } else {
                        106
                    };
                }
                120 => {
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 120;
                    continue 'jump;
                }
                122 => {
                    input = 0;
                    block_id = 121;
                    continue 'jump;
                }
                123 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.randomBelow(20) + 45,
                    );
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 121;
                    continue 'jump;
                }
                124 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        122
                    } else {
                        123
                    };
                }
                125 => {
                    block_id = 124;
                    continue 'jump;
                }
                126 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 125;
                    continue 'jump;
                }
                127 => {
                    block_id = 126;
                    continue 'jump;
                }
                128 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        self.i32(actor + field::Actor_reactionTimer).wrapping_add(1),
                    );
                    block_id = 127;
                    continue 'jump;
                }
                129 => {
                    block_id = if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
                        128
                    } else {
                        127
                    };
                }
                130 => {
                    input = self.u32(actor + field::Actor_reactionInput);
                    block_id = 129;
                    continue 'jump;
                }
                131 => {
                    self.put_u16(actor + field::Actor_reactionStep, 1);
                    block_id = 126;
                    continue 'jump;
                }
                132 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        130
                    } else {
                        131
                    };
                }
                133 => {
                    block_id = 132;
                    continue 'jump;
                }
                134 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 133;
                    continue 'jump;
                }
                135 => {
                    self.advancePatrol(actor);
                    self.put_u16(actor + field::Actor_reactionStep, 1);
                    block_id = 134;
                    continue 'jump;
                }
                136 => {
                    block_id = if ({
                        let place = actor + field::Actor_behaviorTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        <= 0
                    {
                        135
                    } else {
                        134
                    };
                }
                137 => {
                    block_id = 136;
                    continue 'jump;
                }
                138 => {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 137;
                    continue 'jump;
                }
                139 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 138;
                    continue 'jump;
                }
                140 => {
                    block_id = if !((self.u64(actor + field::Actor_statusFlags) & 4) != 0) {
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
                    block_id = 57;
                    continue 'jump;
                    block_id = 141;
                    continue 'jump;
                }
                143 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 142;
                    continue 'jump;
                }
                144 => {
                    block_id = 143;
                    continue 'jump;
                }
                145 => {
                    block_id = 144;
                    continue 'jump;
                }
                146 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 145;
                    continue 'jump;
                }
                147 => {
                    block_id = 146;
                    continue 'jump;
                }
                148 => {
                    self.advancePatrol(actor);
                    {
                        let place = data::roster + field::ActorRoster_controlFlags;
                        self.put_u16(place, ((self.u16(place) as i32) & !64) as u16);
                    };
                    block_id = 147;
                    continue 'jump;
                }
                149 => {
                    block_id = if (self.i32(data::primaryPlayer) != 0)
                        && (self.distanceSquaredXYZ(
                            actor + field::Actor_position,
                            self.i32(data::primaryPlayer) + field::Actor_position,
                        ) < 1440000.0f32)
                    {
                        148
                    } else {
                        147
                    };
                }
                150 => {
                    block_id = 149;
                    continue 'jump;
                }
                151 => {
                    self.advancePatrol(actor);
                    block_id = 146;
                    continue 'jump;
                }
                152 => {
                    block_id = if !(((self.u16(data::roster + field::ActorRoster_controlFlags)
                        as i32)
                        & 64)
                        != 0)
                    {
                        151
                    } else {
                        146
                    };
                }
                153 => {
                    block_id = if (self.u16(actor + field::Actor_spawnVariant) as i32) == 84 {
                        150
                    } else {
                        152
                    };
                }
                154 => {
                    block_id = 153;
                    continue 'jump;
                }
                155 => {
                    self.put_f32(actor + field::Actor_health, 0.0f32);
                    self.put_f32(actor + field::Actor_previousHealth, 0.0f32);
                    self.playMotion(actor, if (self.nextRandom() & 1) != 0 { 61 } else { 63 }, 0);
                    self.setActorAction(actor, 33);
                    block_id = 142;
                    continue 'jump;
                    block_id = 154;
                    continue 'jump;
                }
                156 => {
                    self.playMotion(actor, 262, 0);
                    self.enemyScriptCue(
                        data::roster + field::ActorRoster_script,
                        actor,
                        self.u16(step + field::PatrolStep_argument) as i32,
                    );
                    self.put_i16(actor + field::Actor_cueState, 0);
                    self.put_i16(
                        actor + field::Actor_cueIndex,
                        self.u16(step + field::PatrolStep_argument) as i16,
                    );
                    self.put_u16(actor + field::Actor_reactionStep, 90);
                    block_id = 142;
                    continue 'jump;
                    block_id = 155;
                    continue 'jump;
                }
                157 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 156;
                    continue 'jump;
                }
                158 => {
                    input = 0x10000000;
                    self.put_u16(actor + field::Actor_reactionStep, 60);
                    block_id = 157;
                    continue 'jump;
                }
                159 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        158
                    } else {
                        157
                    };
                }
                160 => {
                    block_id = 159;
                    continue 'jump;
                }
                161 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 160;
                    continue 'jump;
                }
                162 => {
                    self.put_u16(
                        actor + field::Actor_routeStep,
                        self.u16(actor + field::Actor_routeStep).wrapping_add(1),
                    );
                    self.put_i16(step + field::PatrolStep_counter, 0);
                    {
                        let place = actor + field::Actor_routeFlags;
                        self.put_u32(place, self.u32(place) & !0x80000000);
                    };
                    block_id = 161;
                    continue 'jump;
                }
                163 => {
                    self.put_u16(
                        actor + field::Actor_routeStep,
                        self.u16(step + field::PatrolStep_argument),
                    );
                    {
                        let place = actor + field::Actor_routeFlags;
                        self.put_u32(place, self.u32(place) & !0x80000000);
                    };
                    block_id = 161;
                    continue 'jump;
                }
                164 => {
                    block_id = if ({
                        let place = step + field::PatrolStep_counter;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        >= (self.i16(step + field::PatrolStep_duration) as i32)
                    {
                        162
                    } else {
                        163
                    };
                }
                165 => {
                    block_id = 164;
                    continue 'jump;
                }
                166 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 165;
                    continue 'jump;
                }
                167 => {
                    input = 18;
                    self.advancePatrol(actor);
                    block_id = 166;
                    continue 'jump;
                }
                168 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        167
                    } else {
                        166
                    };
                }
                169 => {
                    block_id = 168;
                    continue 'jump;
                }
                170 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 169;
                    continue 'jump;
                }
                171 => {
                    self.advancePatrol(actor);
                    block_id = 170;
                    continue 'jump;
                }
                172 => {
                    self.branchPatrol(actor, step);
                    block_id = 170;
                    continue 'jump;
                }
                173 => {
                    block_id = if !((self.u32(data::roster + field::ActorRoster_patrolSignals)
                        & ((1 as i32).wrapping_shl(
                            (self.i16(step + field::PatrolStep_duration) as i32) as u32,
                        ) as u32))
                        != 0)
                    {
                        171
                    } else {
                        172
                    };
                }
                174 => {
                    block_id = 173;
                    continue 'jump;
                }
                175 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 174;
                    continue 'jump;
                }
                176 => {
                    self.advancePatrol(actor);
                    block_id = 175;
                    continue 'jump;
                }
                177 => {
                    self.branchPatrol(actor, step);
                    block_id = 175;
                    continue 'jump;
                }
                178 => {
                    block_id = if ({
                        let place = step + field::PatrolStep_counter;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        < (self.i16(step + field::PatrolStep_duration) as i32)
                    {
                        176
                    } else {
                        177
                    };
                }
                179 => {
                    block_id = 178;
                    continue 'jump;
                }
                180 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 179;
                    continue 'jump;
                }
                181 => {
                    self.advancePatrol(actor);
                    block_id = 180;
                    continue 'jump;
                }
                182 => {
                    block_id = if ({
                        let place = actor + field::Actor_behaviorTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        <= 0
                    {
                        181
                    } else {
                        180
                    };
                }
                183 => {
                    block_id = 182;
                    continue 'jump;
                }
                184 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 183;
                    continue 'jump;
                }
                185 => {
                    input = 0x1000000;
                    self.put_u16(actor + field::Actor_reactionStep, 50);
                    block_id = 184;
                    continue 'jump;
                }
                186 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        185
                    } else {
                        184
                    };
                }
                187 => {
                    block_id = 186;
                    continue 'jump;
                }
                188 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 187;
                    continue 'jump;
                }
                189 => {
                    input = 0x800000;
                    self.put_u16(actor + field::Actor_reactionStep, 70);
                    block_id = 188;
                    continue 'jump;
                }
                190 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        189
                    } else {
                        188
                    };
                }
                191 => {
                    block_id = 190;
                    continue 'jump;
                }
                192 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 191;
                    continue 'jump;
                }
                193 => {
                    input = 66;
                    self.advancePatrol(actor);
                    block_id = 192;
                    continue 'jump;
                }
                194 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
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
                    block_id = 142;
                    continue 'jump;
                    block_id = 195;
                    continue 'jump;
                }
                197 => {
                    input = 0x100002;
                    self.advancePatrol(actor);
                    block_id = 196;
                    continue 'jump;
                }
                198 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        197
                    } else {
                        196
                    };
                }
                199 => {
                    block_id = 198;
                    continue 'jump;
                }
                200 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 199;
                    continue 'jump;
                }
                201 => {
                    input = 0x40000000;
                    self.put_u16(actor + field::Actor_reactionStep, 5);
                    block_id = 200;
                    continue 'jump;
                }
                202 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        201
                    } else {
                        200
                    };
                }
                203 => {
                    block_id = 202;
                    continue 'jump;
                }
                204 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 203;
                    continue 'jump;
                }
                205 => {
                    input = 0x80000000;
                    self.put_u16(actor + field::Actor_reactionStep, 5);
                    block_id = 204;
                    continue 'jump;
                }
                206 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        205
                    } else {
                        204
                    };
                }
                207 => {
                    block_id = 206;
                    continue 'jump;
                }
                208 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 207;
                    continue 'jump;
                }
                209 => {
                    block_id = 208;
                    continue 'jump;
                    block_id = 208;
                    continue 'jump;
                }
                210 => {
                    self.put_i16(actor + field::Actor_routeObstacle, 0);
                    block_id = 208;
                    continue 'jump;
                    block_id = 209;
                    continue 'jump;
                }
                211 => {
                    input = input | 18;
                    block_id = 210;
                    continue 'jump;
                }
                212 => {
                    block_id = if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        211
                    } else {
                        210
                    };
                }
                213 => {
                    block_id = 212;
                    continue 'jump;
                }
                214 => {
                    self.turnTowardYaw(
                        actor,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(actor + field::Actor_routeWallYaw),
                        ),
                        0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                    );
                    block_id = 208;
                    continue 'jump;
                    block_id = 213;
                    continue 'jump;
                }
                215 => {
                    self.put_i16(actor + field::Actor_routeObstacle, 22);
                    block_id = 214;
                    continue 'jump;
                }
                216 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        215
                    } else {
                        214
                    };
                }
                217 => {
                    block_id = 216;
                    continue 'jump;
                }
                218 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 30);
                    self.put_i16(
                        actor + field::Actor_routeObstacle,
                        self.i16(actor + field::Actor_routeObstacle).wrapping_add(1),
                    );
                    block_id = 208;
                    continue 'jump;
                    block_id = 217;
                    continue 'jump;
                }
                219 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_routeTangent),
                        0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                    );
                    block_id = 208;
                    continue 'jump;
                    block_id = 218;
                    continue 'jump;
                }
                220 => {
                    self.put_i16(actor + field::Actor_routeObstacle, 10);
                    block_id = 219;
                    continue 'jump;
                }
                221 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        220
                    } else {
                        219
                    };
                }
                222 => {
                    block_id = 221;
                    continue 'jump;
                }
                223 => {
                    self.put_i16(
                        actor + field::Actor_routeObstacle,
                        self.i16(actor + field::Actor_routeObstacle).wrapping_add(1),
                    );
                    block_id = 222;
                    continue 'jump;
                }
                224 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_routeTangent),
                        0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                    );
                    input = input | 16;
                    return input;
                    block_id = 223;
                    continue 'jump;
                }
                225 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_routeTangent),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    input = 16;
                    block_id = 224;
                    continue 'jump;
                }
                226 => {
                    block_id = 224;
                    continue 'jump;
                }
                227 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            2
                        } else {
                            3
                        },
                    );
                    self.put_i16(actor + field::Actor_routeObstacle, 11);
                    input = input | 16;
                    block_id = 208;
                    continue 'jump;
                    block_id = 226;
                    continue 'jump;
                }
                228 => {
                    self.rejoinRoute(actor);
                    block_id = 208;
                    continue 'jump;
                    block_id = 226;
                    continue 'jump;
                }
                229 => {
                    block_id = if !(self.clearSight(start2, delta2, 0x840000, 0) != 0) {
                        227
                    } else {
                        228
                    };
                }
                230 => {
                    {
                        let place = delta2 + field::Vec4_x;
                        self.put_f32(place, self.f32(place) * 100.0f32);
                    };
                    {
                        let place = delta2 + field::Vec4_z;
                        self.put_f32(place, self.f32(place) * 100.0f32);
                    };
                    block_id = 229;
                    continue 'jump;
                }
                231 => {
                    self.put_i16(actor + field::Actor_routeObstacle, 20);
                    block_id = 208;
                    continue 'jump;
                    block_id = 230;
                    continue 'jump;
                }
                232 => {
                    block_id = if (((alignment < 0.30000001192092896f32)
                        && !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0))
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.wrapAngle(
                                3.1415927410125732f32 + self.f32(actor + field::Actor_routeWallYaw),
                            ),
                        ) != 0)
                    {
                        231
                    } else {
                        230
                    };
                }
                233 => {
                    block_id = 232;
                    continue 'jump;
                }
                234 => {
                    self.rejoinRoute(actor);
                    block_id = 208;
                    continue 'jump;
                    block_id = 233;
                    continue 'jump;
                }
                235 => block_id = if alignment < 0.0f32 { 234 } else { 233 },
                236 => {
                    self.defaultVector(start2);
                    self.defaultVector(delta2);
                    self.defaultVector(toward);
                    origin2 = start2;
                    self.storeVector(origin2, actor + field::Actor_position);
                    {
                        let place = start2 + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 80.0f32);
                    };
                    self.put_f32(
                        delta2 + field::Vec4_x,
                        self.angleSin(self.f32(actor + field::Actor_routeWallYaw)),
                    );
                    self.put_f32(
                        delta2 + field::Vec4_z,
                        self.angleCos(self.f32(actor + field::Actor_routeWallYaw)),
                    );
                    self.put_f32(
                        delta2 + field::Vec4_y,
                        self.put_f32(delta2 + field::Vec4_w, 0.0f32),
                    );
                    self.subtractVector(
                        toward,
                        actor + field::Actor_alertPosition,
                        actor + field::Actor_position,
                    );
                    self.normalizeInPlace(toward);
                    alignment = self.dotXYZ(delta2, toward);
                    block_id = 235;
                    continue 'jump;
                }
                237 => {
                    block_id = if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        225
                    } else {
                        236
                    };
                }
                238 => {
                    block_id = 237;
                    continue 'jump;
                }
                239 => {
                    block_id = 238;
                    continue 'jump;
                }
                240 => {
                    block_id = 239;
                    continue 'jump;
                }
                241 => {
                    self.put_f32(
                        actor + field::Actor_routeTangent,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(actor + field::Actor_routeTangent),
                        ),
                    );
                    self.put_i16(actor + field::Actor_routeObstacle, 12);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 30);
                    self.put_i16(
                        actor + field::Actor_wallAttempts,
                        self.i16(actor + field::Actor_wallAttempts).wrapping_add(1),
                    );
                    block_id = 208;
                    continue 'jump;
                    block_id = 240;
                    continue 'jump;
                }
                242 => {
                    self.put_f32(
                        actor + field::Actor_routeTangent,
                        -self.f32(actor + field::Actor_routeWallYaw),
                    );
                    self.put_f32(
                        actor + field::Actor_routeWallYaw,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_routeObstacle, 12);
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 30);
                    self.put_i16(
                        actor + field::Actor_wallAttempts,
                        self.i16(actor + field::Actor_wallAttempts).wrapping_add(1),
                    );
                    block_id = 208;
                    continue 'jump;
                    block_id = 241;
                    continue 'jump;
                }
                243 => {
                    block_id = if self.clearSight(start, delta, 0x840000, 0) != 0 {
                        242
                    } else {
                        241
                    };
                }
                244 => {
                    block_id = 243;
                    continue 'jump;
                }
                245 => {
                    self.rejoinRoute(actor);
                    block_id = 208;
                    continue 'jump;
                    block_id = 244;
                    continue 'jump;
                }
                246 => {
                    block_id = if (self.i16(actor + field::Actor_wallAttempts) as i32) >= 3 {
                        245
                    } else {
                        244
                    };
                }
                247 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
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
                                    * self.angleSin(self.f32(actor + field::Actor_routeWallYaw))),
                        );
                    };
                    {
                        let place = start + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (150.0f32
                                    * self.angleCos(self.f32(actor + field::Actor_routeWallYaw))),
                        );
                    };
                    self.put_f32(
                        delta + field::Vec4_x,
                        200.0f32 * -self.angleSin(self.f32(actor + field::Actor_routeTangent)),
                    );
                    self.put_f32(
                        delta + field::Vec4_z,
                        200.0f32 * -self.angleCos(self.f32(actor + field::Actor_routeTangent)),
                    );
                    self.put_f32(
                        delta + field::Vec4_y,
                        self.put_f32(delta + field::Vec4_w, 0.0f32),
                    );
                    block_id = 246;
                    continue 'jump;
                }
                248 => {
                    input = input | 2;
                    block_id = 208;
                    continue 'jump;
                    block_id = 247;
                    continue 'jump;
                }
                249 => {
                    block_id = if (((!(self.facingClearOfWall(actor) != 0)
                        && !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0))
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0))
                        && (({
                            let place = actor + field::Actor_retreatTurnTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            < 0)
                    {
                        248
                    } else {
                        247
                    };
                }
                250 => {
                    self.defaultVector(start);
                    self.defaultVector(delta);
                    block_id = 249;
                    continue 'jump;
                }
                251 => {
                    block_id = if self.dotXYZ(actor + field::Actor_wallNormal, along) < -0.5f32 {
                        250
                    } else {
                        240
                    };
                }
                252 => {
                    self.put_f32(
                        along + field::Vec4_x,
                        -self.angleSin(self.f32(actor + field::Actor_routeTangent)),
                    );
                    self.put_f32(
                        along + field::Vec4_z,
                        -self.angleCos(self.f32(actor + field::Actor_routeTangent)),
                    );
                    self.put_f32(
                        along + field::Vec4_y,
                        self.put_f32(along + field::Vec4_w, 0.0f32),
                    );
                    block_id = 251;
                    continue 'jump;
                }
                253 => {
                    self.haltAtEdge(actor);
                    block_id = 208;
                    continue 'jump;
                    block_id = 252;
                    continue 'jump;
                }
                254 => {
                    block_id = if ((self.i16(actor + field::Actor_wallAttempts) as i32) >= 4)
                        && ((self.nextRandom() & 1) != 0)
                    {
                        253
                    } else {
                        252
                    };
                }
                255 => {
                    self.defaultVector(along);
                    block_id = 254;
                    continue 'jump;
                }
                256 => {
                    block_id = if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x)
                        != 0.0f32)
                        || (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) != 0.0f32)
                    {
                        255
                    } else {
                        239
                    };
                }
                257 => {
                    block_id = 256;
                    continue 'jump;
                }
                258 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    block_id = 238;
                    continue 'jump;
                }
                259 => {
                    block_id = if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        257
                    } else {
                        258
                    };
                }
                260 => {
                    block_id = 259;
                    continue 'jump;
                }
                261 => {
                    self.haltAtEdge(actor);
                    block_id = 208;
                    continue 'jump;
                    block_id = 260;
                    continue 'jump;
                }
                262 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        30.0f32,
                    ) != 0
                    {
                        261
                    } else {
                        260
                    };
                }
                263 => {
                    block_id = 262;
                    continue 'jump;
                }
                264 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            7
                        } else {
                            9
                        },
                    );
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_i16(
                        actor + field::Actor_routeObstacle,
                        self.i16(actor + field::Actor_routeObstacle).wrapping_add(1),
                    );
                    block_id = 263;
                    continue 'jump;
                }
                265 => {
                    block_id = 208;
                    continue 'jump;
                    block_id = 264;
                    continue 'jump;
                }
                266 => {
                    block_id = 265;
                    continue 'jump;
                }
                267 => {
                    self.put_i16(actor + field::Actor_routeObstacle, 10);
                    self.put_i16(actor + field::Actor_wallAttempts, 0);
                    block_id = 266;
                    continue 'jump;
                }
                268 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_i16(
                        actor + field::Actor_searchTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            150
                        } else {
                            180
                        }) as i16,
                    );
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x80000);
                    };
                    block_id = 266;
                    continue 'jump;
                }
                269 => {
                    block_id = if self.wallTurnAngles(
                        actor,
                        actor + field::Actor_routeWallYaw,
                        actor + field::Actor_routeTangent,
                        actor + field::Actor_alertPosition,
                    ) != 0
                    {
                        267
                    } else {
                        268
                    };
                }
                270 => {
                    block_id = 269;
                    continue 'jump;
                }
                271 => {
                    input = input | 2;
                    block_id = 208;
                    continue 'jump;
                    block_id = 270;
                    continue 'jump;
                }
                272 => {
                    block_id = if ((!(self.facingClearOfWall(actor) != 0)
                        && !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0))
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        271
                    } else {
                        270
                    };
                }
                273 => {
                    block_id = 272;
                    continue 'jump;
                }
                274 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    block_id = 265;
                    continue 'jump;
                }
                275 => {
                    block_id = if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
                        273
                    } else {
                        274
                    };
                }
                276 => {
                    block_id = 275;
                    continue 'jump;
                }
                277 => {
                    self.turnTowardYaw(
                        actor,
                        yaw,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 276;
                    continue 'jump;
                }
                278 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x10000) != 0) {
                        277
                    } else {
                        276
                    };
                }
                279 => {
                    input = (if (self.u16(actor + field::Actor_behavior) as i32) != 11 {
                        0
                    } else {
                        4096
                    }) | 16;
                    yaw = self.yawBetween(
                        actor + field::Actor_alertPosition,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    block_id = 278;
                    continue 'jump;
                }
                280 => {
                    self.haltAtEdge(actor);
                    block_id = 208;
                    continue 'jump;
                    block_id = 279;
                    continue 'jump;
                }
                281 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        30.0f32,
                    ) != 0
                    {
                        280
                    } else {
                        279
                    };
                }
                282 => {
                    block_id = 281;
                    continue 'jump;
                }
                283 => {
                    block_id = match self.i16(actor + field::Actor_routeObstacle) as i32 {
                        50 => 209,
                        22 => 213,
                        21 => 217,
                        20 => 218,
                        13 => 222,
                        12 => 223,
                        11 => 263,
                        10 => 264,
                        0 => 282,
                        _ => 208,
                    };
                }
                284 => {
                    block_id = 283;
                    continue 'jump;
                }
                285 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 284;
                    continue 'jump;
                }
                286 => {
                    self.advancePatrol(actor);
                    block_id = 285;
                    continue 'jump;
                }
                287 => {
                    block_id = if ({
                        let place = actor + field::Actor_behaviorTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        <= 0
                    {
                        286
                    } else {
                        285
                    };
                }
                288 => {
                    block_id = 287;
                    continue 'jump;
                }
                289 => {
                    block_id = if self.distanceSquaredXZ(
                        (actor + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_alertPosition,
                    ) < 1600.0f32
                    {
                        288
                    } else {
                        284
                    };
                }
                290 => {
                    block_id = 289;
                    continue 'jump;
                }
                291 => {
                    block_id = 290;
                    continue 'jump;
                }
                292 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 291;
                    continue 'jump;
                }
                293 => {
                    block_id = if self.pauseToLook(actor) != 0 {
                        292
                    } else {
                        291
                    }
                }
                294 => {
                    block_id = 293;
                    continue 'jump;
                }
                295 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 294;
                    continue 'jump;
                }
                296 => {
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(self.f32(actor + field::Actor_routeYaw)),
                    );
                    self.advancePatrol(actor);
                    block_id = 295;
                    continue 'jump;
                }
                297 => {
                    block_id = if ({
                        let place = actor + field::Actor_behaviorTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        <= 0
                    {
                        296
                    } else {
                        295
                    };
                }
                298 => {
                    block_id = 297;
                    continue 'jump;
                }
                299 => {
                    block_id = 298;
                    continue 'jump;
                }
                300 => {
                    block_id = 299;
                    continue 'jump;
                }
                301 => {
                    input = 32;
                    block_id = 142;
                    continue 'jump;
                    block_id = 300;
                    continue 'jump;
                }
                302 => {
                    block_id = if !(self.wrapAngle(self.f32(actor + field::Actor_routeYaw) - yaw)
                        < 0.0f32)
                    {
                        301
                    } else {
                        300
                    };
                }
                303 => {
                    yaw = self.wrapAngle(
                        self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y)
                            + (0.6600000262260437f32
                                * self.f32(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_turnLimit,
                                )),
                    );
                    block_id = 302;
                    continue 'jump;
                }
                304 => {
                    input = 32;
                    block_id = 142;
                    continue 'jump;
                    block_id = 299;
                    continue 'jump;
                }
                305 => {
                    block_id = if self.wrapAngle(
                        self.f32(actor + field::Actor_routeYaw)
                            - self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                    ) >= 0.0f32
                    {
                        303
                    } else {
                        304
                    };
                }
                306 => {
                    block_id = 305;
                    continue 'jump;
                }
                307 => {
                    block_id = 298;
                    continue 'jump;
                }
                308 => {
                    block_id = 307;
                    continue 'jump;
                }
                309 => {
                    input = 128;
                    block_id = 142;
                    continue 'jump;
                    block_id = 308;
                    continue 'jump;
                }
                310 => {
                    block_id = if !(self.wrapAngle(self.f32(actor + field::Actor_routeYaw) - yaw)
                        > 0.0f32)
                    {
                        309
                    } else {
                        308
                    };
                }
                311 => {
                    yaw = self.wrapAngle(
                        self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y)
                            - (0.6600000262260437f32
                                * self.f32(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_turnLimit,
                                )),
                    );
                    block_id = 310;
                    continue 'jump;
                }
                312 => {
                    input = 128;
                    block_id = 142;
                    continue 'jump;
                    block_id = 307;
                    continue 'jump;
                }
                313 => {
                    block_id = if self.wrapAngle(
                        self.f32(actor + field::Actor_routeYaw)
                            - self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                    ) <= 0.0f32
                    {
                        311
                    } else {
                        312
                    };
                }
                314 => {
                    block_id = 313;
                    continue 'jump;
                }
                315 => {
                    block_id = if (self.u32(actor + field::Actor_routeFlags) & 1) != 0 {
                        306
                    } else {
                        314
                    };
                }
                316 => {
                    block_id = 315;
                    continue 'jump;
                }
                317 => {
                    block_id = 316;
                    continue 'jump;
                }
                318 => {
                    block_id = 317;
                    continue 'jump;
                }
                319 => {
                    block_id = 142;
                    continue 'jump;
                    block_id = 318;
                    continue 'jump;
                }
                320 => {
                    self.advancePatrol(actor);
                    block_id = 319;
                    continue 'jump;
                }
                321 => {
                    block_id = if ({
                        let place = actor + field::Actor_behaviorTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        <= 0
                    {
                        320
                    } else {
                        319
                    };
                }
                322 => {
                    block_id = 321;
                    continue 'jump;
                }
                323 => {
                    block_id = match self.u16(actor + field::Actor_behavior) as i32 {
                        38 => 143,
                        16 => 144,
                        31 => 145,
                        29 => 154,
                        28 => 155,
                        25 => 156,
                        23 => 160,
                        22 => 165,
                        21 => 169,
                        20 => 174,
                        19 => 179,
                        17 => 183,
                        14 => 187,
                        7 => 191,
                        13 => 195,
                        12 => 199,
                        6 => 203,
                        2 => 207,
                        11 => 290,
                        5 => 294,
                        4 => 316,
                        3 => 317,
                        8 => 318,
                        1 => 322,
                        _ => 142,
                    };
                }
                324 => {
                    step = self.i32(
                        (self.i32(actor + field::Actor_route) + field::PatrolRoute_steps)
                            + (self.u16(actor + field::Actor_routeIndex) as i32) * 4,
                    ) + (self.u16(actor + field::Actor_routeStep) as i32) * 20;
                    block_id = 323;
                    continue 'jump;
                }
                325 => {
                    self.startPatrolStep(actor);
                    block_id = 324;
                    continue 'jump;
                }
                326 => {
                    block_id = if !((self.u32(actor + field::Actor_routeFlags) & 0x80000000) != 0) {
                        325
                    } else {
                        324
                    };
                }
                327 => {
                    block_id = 326;
                    continue 'jump;
                }
                328 => {
                    {
                        let place = actor + field::Actor_routeFlags;
                        self.put_u32(place, self.u32(place) & !0x80000000);
                    };
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 327;
                    continue 'jump;
                }
                329 => {
                    block_id = match self.u16(actor + field::Actor_reactionStep) as i32 {
                        90 => 67,
                        85 => 72,
                        84 => 76,
                        83 => 80,
                        82 => 88,
                        81 => 92,
                        80 => 93,
                        70 => 97,
                        60 => 101,
                        51 => 105,
                        50 => 120,
                        20 => 125,
                        10 => 133,
                        6 => 137,
                        5 => 141,
                        1 => 327,
                        0 => 328,
                        _ => 57,
                    };
                }
                330 => {
                    block_id = 329;
                    continue 'jump;
                }
                331 => {
                    block_id = 330;
                    continue 'jump;
                }
                332 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x80000000000);
                    };
                    block_id = 331;
                    continue 'jump;
                }
                333 => {
                    return 4;
                    block_id = 332;
                    continue 'jump;
                }
                334 => {
                    block_id =
                        if self.selectEnemyItem(actor, 1, actor + field::Actor_enemyItem) != 0 {
                            333
                        } else {
                            332
                        };
                }
                335 => {
                    block_id = 334;
                    continue 'jump;
                }
                336 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x30000) != 0 {
                        335
                    } else {
                        331
                    };
                }
                337 => {
                    block_id = 336;
                    continue 'jump;
                }
                338 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x80000000000);
                    };
                    block_id = 337;
                    continue 'jump;
                }
                339 => {
                    block_id = if ((self.i16(actor + field::Actor_id) as i32) < 1000)
                        || ((self.i16(actor + field::Actor_id) as i32) >= 5100)
                    {
                        338
                    } else {
                        337
                    };
                }
                340 => {
                    block_id = 339;
                    continue 'jump;
                }
                341 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x80000000000);
                    };
                    block_id = 340;
                    continue 'jump;
                }
                342 => {
                    block_id = if self.f32(actor + field::Actor_health)
                        > (0.8999999761581421f32 * self.f32(actor + field::Actor_maxHealth))
                    {
                        341
                    } else {
                        340
                    };
                }
                343 => {
                    block_id = 342;
                    continue 'jump;
                }
                344 => {
                    block_id =
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x80000000000) != 0) {
                            343
                        } else {
                            330
                        };
                }
                345 => {
                    block_id = 344;
                    continue 'jump;
                }
                346 => {
                    input = 0x80000;
                    return input;
                    block_id = 345;
                    continue 'jump;
                }
                347 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                        346
                    } else {
                        345
                    };
                }
                348 => {
                    input = 0;
                    self.defaultVector(point);
                    block_id = 347;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
