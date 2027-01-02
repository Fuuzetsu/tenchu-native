use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn selectCombatMove(&self, actor: i32, move_: i32, duration: i32) {
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!0x200000) as u32));
        };
        let mut choice1 = self.combat_choice(actor, move_);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 20);
                    break 'cases1;
                }
                1 => {
                    if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        50.0f32,
                    ) != 0
                    {
                        self.selectSide(actor, 0);
                        self.put_u16(actor + field::Actor_reactionStep, 30);
                    } else {
                        self.put_u32(actor + field::Actor_reactionInput, 16);
                        self.put_u16(actor + field::Actor_reactionStep, 30);
                    }
                    break 'cases1;
                }
                2 => {
                    if (self.i8(actor + field::Actor_behaviorDelay) as i32) <= 0 {
                        if !(self.unsafeGround(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            -50.0f32,
                        ) != 0)
                        {
                            self.put_u32(actor + field::Actor_reactionInput, 4160);
                            self.put_u16(actor + field::Actor_reactionStep, 30);
                        }
                        break 'cases1;
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.selectSide(actor, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 30);
                    break 'cases1;
                }
                4 => {
                    if self.f32(actor + field::Actor_targetDistance) < 170.0f32 {
                        self.put_u16(actor + field::Actor_reactionStep, 10);
                        break 'cases1;
                    }
                    if !(self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        50.0f32,
                    ) != 0)
                    {
                        self.put_u32(actor + field::Actor_reactionInput, 4114);
                    }
                    self.put_u16(actor + field::Actor_reactionStep, 60);
                    break 'cases1;
                }
                5 => {
                    if (self.i8(actor + field::Actor_behaviorDelay) as i32) <= 0 {
                        if !(self.unsafeGround(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            -50.0f32,
                        ) != 0)
                        {
                            self.put_u32(actor + field::Actor_reactionInput, 4162);
                        }
                        self.put_u16(actor + field::Actor_reactionStep, 60);
                        break 'cases1;
                    }
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.selectSide(actor, 2);
                    self.put_u16(actor + field::Actor_reactionStep, 60);
                    break 'cases1;
                }
                7 => {
                    self.put_i8(actor + field::Actor_retreatStep, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 85);
                    break 'cases1;
                }
                8 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x100002);
                    self.put_u16(actor + field::Actor_reactionStep, 60);
                    break 'cases1;
                }
                9 => {
                    self.put_u32(actor + field::Actor_reactionInput, 66);
                    self.put_u16(actor + field::Actor_reactionStep, 60);
                    break 'cases1;
                }
                10 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0x8000000);
                    self.put_u16(actor + field::Actor_reactionStep, 60);
                    break 'cases1;
                }
                11 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 40);
                    break 'cases1;
                }
                12 => {
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.put_i32(
            actor + field::Actor_reactionTimer,
            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                ((duration / 2) * 50) / 60
            } else {
                duration / 2
            },
        );
    }
    pub(crate) fn actor70SpecialInput(&self, actor: i32) -> u32 {
        if (self.f32(actor + field::Actor_health)
            > (0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth)))
            && (self.f32(actor + field::Actor_health)
                <= (0.699999988079071f32 * self.f32(actor + field::Actor_maxHealth)))
        {
            return 545;
        }
        0
    }
    pub(crate) fn actor71SpecialInput(&self, actor: i32) -> u32 {
        if (self.f32(actor + field::Actor_health)
            > (0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth)))
            && (self.f32(actor + field::Actor_health)
                <= (0.699999988079071f32 * self.f32(actor + field::Actor_maxHealth)))
        {
            return 545;
        }
        0
    }
    pub(crate) fn actor72SpecialInput(&self, actor: i32) -> u32 {
        if (self.f32(actor + field::Actor_health)
            > (0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth)))
            && (self.f32(actor + field::Actor_health)
                <= (0.699999988079071f32 * self.f32(actor + field::Actor_maxHealth)))
        {
            return 0x100001;
        }
        0
    }
    pub(crate) fn rollCombatChoice(&self, choices: i32) -> i32 {
        let roll: i32 = self.randomBelow(100);
        let mut total: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(choices + field::CombatChoices_count) as i32) {
            if self.i8((choices + field::CombatChoices_chance) + i) != 0 {
                total = total + (self.i8((choices + field::CombatChoices_chance) + i) as i32);
                if roll < total {
                    return i;
                }
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn chooseAtDistance(&self, actor: i32, bands: i32) -> i32 {
        if self.f32(actor + field::Actor_targetDistance)
            < self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_contactRange)
        {
            return self.rollCombatChoice(bands + 0);
        }
        if self.f32(actor + field::Actor_targetDistance)
            < self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_closeRange)
        {
            return self.rollCombatChoice(bands + 20);
        }
        if self.f32(actor + field::Actor_targetDistance) < self.approachRange(actor) {
            return self.rollCombatChoice(bands + 40);
        }
        -1
    }
    pub(crate) fn rememberTarget(&self, actor: i32, position: i32) {
        self.storeVector(actor + field::Actor_alertPosition, position);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 256);
        };
    }
    pub(crate) fn guardCombat(&self, actor: i32) -> u32 {
        let locals = self.locals(16);
        let input = locals.at(0);
        let mut weights: i32 = 0;
        let mut move_: i32 = 0;
        let mut attack: i32 = 0;
        let mut roll: i32 = 0;
        let mut i: i32 = 0;
        let mut special: u32 = 0;
        let mut block_id = 259;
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
                    return self.i32(input) as u32;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    self.turnTowardTarget(actor);
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 4;
                    continue 'jump;
                }
                7 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        5
                    } else {
                        6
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
                    self.put_i32(input, self.retreatInput(actor, 1));
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    self.put_u16(actor + field::Actor_reactionStep, 86);
                    self.put_i32(actor + field::Actor_reactionTimer, 10);
                    block_id = 9;
                    continue 'jump;
                }
                12 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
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
                    self.put_i32(input, 0x100011);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 3;
                    continue 'jump;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } <= 0
                    {
                        16
                    } else {
                        15
                    };
                }
                18 => {
                    self.turnTowardTarget(actor);
                    self.put_i32(input, self.u32(actor + field::Actor_reactionInput) as i32);
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    self.put_i32(input, 17);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 3;
                    continue 'jump;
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
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } <= 0
                    {
                        21
                    } else {
                        20
                    };
                }
                23 => {
                    self.turnTowardTarget(actor);
                    self.put_i32(input, self.u32(actor + field::Actor_reactionInput) as i32);
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    self.put_i32(input, 1);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 3;
                    continue 'jump;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } <= 0
                    {
                        26
                    } else {
                        25
                    };
                }
                28 => {
                    self.turnTowardTarget(actor);
                    self.put_i32(input, self.u32(actor + field::Actor_reactionInput) as i32);
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    block_id = if ({
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } <= 0)
                        || ((self.u32(actor + field::Actor_flags) & 0x1000000) != 0)
                    {
                        30
                    } else {
                        29
                    };
                }
                32 => {
                    self.turnTowardTarget(actor);
                    self.put_i32(input, 24);
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    self.put_i32(input, self.u32(actor + field::Actor_reactionInput) as i32);
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 3;
                    continue 'jump;
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    self.turnTowardTarget(actor);
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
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
                    block_id = 3;
                    continue 'jump;
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    self.turnTowardTarget(actor);
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        39
                    } else {
                        38
                    };
                }
                41 => {
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = if ((self.i32(input) & 16) != 0)
                        && (self.f32(actor + field::Actor_targetDistance) < 170.0f32)
                    {
                        42
                    } else {
                        41
                    };
                }
                44 => {
                    self.put_i32(input, self.u32(actor + field::Actor_reactionInput) as i32);
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 37;
                    continue 'jump;
                }
                46 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        44
                    } else {
                        45
                    };
                }
                47 => {
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    self.put_i32(input, 0);
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 49;
                    continue 'jump;
                }
                52 => {
                    block_id = if {
                        let place = actor + field::Actor_reactionTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        50
                    } else {
                        51
                    };
                }
                53 => {
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    self.turnTowardTarget(actor);
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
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
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 3;
                    continue 'jump;
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 3;
                    continue 'jump;
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    self.put_u16(actor + field::Actor_reactionStep, 12);
                    block_id = 3;
                    continue 'jump;
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    self.put_i32(input, 0x8000000);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 3;
                    continue 'jump;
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
                    block_id = 61;
                    continue 'jump;
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    self.put_i32(input, if attack == 31 { 129 } else { 33 });
                    block_id = 62;
                    continue 'jump;
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    block_id = if i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
                        66
                    } else {
                        63
                    };
                }
                65 => {
                    i = i.wrapping_add(1);
                    block_id = 64;
                    continue 'jump;
                }
                66 => {
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    i = 0;
                    block_id = 64;
                    continue 'jump;
                }
                68 => {
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    block_id = 62;
                    continue 'jump;
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    self.put_i32(input, 1);
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    self.put_i32(input, 17);
                    block_id = 71;
                    continue 'jump;
                }
                74 => {
                    self.put_i32(input, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 16);
                    block_id = 71;
                    continue 'jump;
                }
                75 => block_id = if roll < 80 { 73 } else { 74 },
                76 => block_id = if roll < 50 { 72 } else { 75 },
                77 => {
                    roll = self.randomBelow(100);
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    self.put_i32(
                        input,
                        if (self.u16(actor + field::Actor_reactionStep) as i32) == 29 {
                            65
                        } else {
                            129
                        },
                    );
                    block_id = 70;
                    continue 'jump;
                }
                79 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance) < 400.0f32 {
                        77
                    } else {
                        78
                    };
                }
                80 => {
                    block_id = 79;
                    continue 'jump;
                }
                81 => {
                    block_id = 80;
                    continue 'jump;
                }
                82 => {
                    block_id = 62;
                    continue 'jump;
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    block_id = 82;
                    continue 'jump;
                }
                84 => {
                    self.put_i32(input, 129);
                    block_id = 83;
                    continue 'jump;
                }
                85 => {
                    self.put_i32(input, 65);
                    block_id = 83;
                    continue 'jump;
                }
                86 => {
                    self.put_i32(input, 33);
                    block_id = 83;
                    continue 'jump;
                }
                87 => {
                    self.put_i32(input, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 17);
                    block_id = 83;
                    continue 'jump;
                }
                88 => block_id = if roll < 90 { 86 } else { 87 },
                89 => block_id = if roll < 60 { 85 } else { 88 },
                90 => block_id = if roll < 40 { 84 } else { 89 },
                91 => {
                    roll = self.randomBelow(100);
                    block_id = 90;
                    continue 'jump;
                }
                92 => {
                    self.put_i32(
                        input,
                        if (self.u16(actor + field::Actor_reactionStep) as i32) == 27 {
                            1
                        } else {
                            17
                        },
                    );
                    block_id = 82;
                    continue 'jump;
                }
                93 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance) >= 400.0f32 {
                        91
                    } else {
                        92
                    };
                }
                94 => {
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    block_id = 62;
                    continue 'jump;
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    self.put_i32(input, 17);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    self.put_i32(input, 1);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 96;
                    continue 'jump;
                }
                99 => {
                    block_id = if (self.i32(actor + field::Actor_target) != 0)
                        && (((self.f32(
                            (self.i32(actor + field::Actor_target) + field::Actor_position)
                                + field::Vec4_y,
                        ) - self.f32((actor + field::Actor_position) + field::Vec4_y))
                            as f32)
                            .abs()
                            > 200.0f32)
                    {
                        97
                    } else {
                        98
                    };
                }
                100 => {
                    block_id = 99;
                    continue 'jump;
                }
                101 => {
                    block_id = 62;
                    continue 'jump;
                    block_id = 100;
                    continue 'jump;
                }
                102 => {
                    self.put_i32(input, 33);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 101;
                    continue 'jump;
                }
                103 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        },
                    );
                    self.put_u16(actor + field::Actor_reactionStep, 85);
                    self.put_i8(actor + field::Actor_retreatStep, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    block_id = 101;
                    continue 'jump;
                }
                104 => {
                    block_id = if self.f32(actor + field::Actor_targetDistance) < 200.0f32 {
                        102
                    } else {
                        103
                    };
                }
                105 => {
                    block_id = 104;
                    continue 'jump;
                }
                106 => {
                    self.selectSide(actor, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 80);
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            16
                        } else {
                            20
                        },
                    );
                    block_id = 62;
                    continue 'jump;
                    block_id = 105;
                    continue 'jump;
                }
                107 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4160);
                    self.put_u16(actor + field::Actor_reactionStep, 80);
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            16
                        } else {
                            20
                        },
                    );
                    block_id = 62;
                    continue 'jump;
                    block_id = 106;
                    continue 'jump;
                }
                108 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4160);
                    self.put_u16(actor + field::Actor_reactionStep, 75);
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            16
                        } else {
                            20
                        },
                    );
                    block_id = 62;
                    continue 'jump;
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    self.put_u32(actor + field::Actor_reactionInput, 4160);
                    self.put_u16(actor + field::Actor_reactionStep, 70);
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            16
                        } else {
                            20
                        },
                    );
                    block_id = 62;
                    continue 'jump;
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        (100.0f32
                            / self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_runSpeed,
                            )) as i32,
                    );
                    self.put_u16(actor + field::Actor_reactionStep, 65);
                    block_id = 62;
                    continue 'jump;
                    block_id = 109;
                    continue 'jump;
                }
                111 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        (400.0f32
                            / self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_runSpeed,
                            )) as i32,
                    );
                    self.put_u16(actor + field::Actor_reactionStep, 65);
                    block_id = 62;
                    continue 'jump;
                    block_id = 110;
                    continue 'jump;
                }
                112 => {
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        (100.0f32
                            / self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_runSpeed,
                            )) as i32,
                    );
                    self.put_u16(actor + field::Actor_reactionStep, 65);
                    block_id = 62;
                    continue 'jump;
                    block_id = 111;
                    continue 'jump;
                }
                113 => {
                    block_id = 62;
                    continue 'jump;
                    block_id = 112;
                    continue 'jump;
                }
                114 => {
                    self.put_i32(input, 545);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 113;
                    continue 'jump;
                }
                115 => {
                    self.put_i32(input, 577);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 114;
                    continue 'jump;
                }
                116 => {
                    self.put_i32(input, 641);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 115;
                    continue 'jump;
                }
                117 => {
                    self.put_i32(input, 529);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 116;
                    continue 'jump;
                }
                118 => {
                    self.put_i32(input, 513);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    self.put_i32(input, 0x100021);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 118;
                    continue 'jump;
                }
                120 => {
                    self.put_i32(input, 0x100041);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    self.put_i32(input, 0x100081);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 120;
                    continue 'jump;
                }
                122 => {
                    self.put_i32(input, 0x100011);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 121;
                    continue 'jump;
                }
                123 => {
                    self.put_i32(input, 0x100001);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 122;
                    continue 'jump;
                }
                124 => {
                    self.put_i32(input, 33);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 123;
                    continue 'jump;
                }
                125 => {
                    self.put_i32(input, 65);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 124;
                    continue 'jump;
                }
                126 => {
                    self.put_i32(input, 129);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 125;
                    continue 'jump;
                }
                127 => {
                    self.put_i32(input, 17);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 126;
                    continue 'jump;
                }
                128 => {
                    self.put_i32(input, 1);
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 127;
                    continue 'jump;
                }
                129 => {
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    block_id = 62;
                    continue 'jump;
                    block_id = 128;
                    continue 'jump;
                }
                130 => {
                    block_id = 129;
                    continue 'jump;
                }
                131 => {
                    block_id = match attack {
                        32 => 68,
                        31 => 69,
                        30 => 80,
                        29 => 81,
                        28 => 94,
                        27 => 95,
                        22 => 100,
                        21 => 105,
                        26 => 106,
                        25 => 107,
                        24 => 108,
                        23 => 109,
                        18 => 110,
                        19 => 111,
                        17 => 112,
                        16 => 113,
                        15 => 114,
                        14 => 115,
                        13 => 116,
                        12 => 117,
                        11 => 118,
                        10 => 119,
                        9 => 120,
                        8 => 121,
                        7 => 122,
                        6 => 123,
                        5 => 124,
                        4 => 125,
                        3 => 126,
                        2 => 127,
                        1 => 128,
                        0 => 129,
                        _ => 130,
                    };
                }
                132 => {
                    block_id = 131;
                    continue 'jump;
                }
                133 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x200000) as u32));
                    };
                    block_id = 132;
                    continue 'jump;
                }
                134 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    block_id = 61;
                    continue 'jump;
                    block_id = 133;
                    continue 'jump;
                }
                135 => block_id = if ((attack - 17) as u32) < 3 { 134 } else { 133 },
                136 => {
                    block_id = 135;
                    continue 'jump;
                }
                137 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x200000) != 0 {
                        136
                    } else {
                        132
                    };
                }
                138 => {
                    block_id = 137;
                    continue 'jump;
                }
                139 => {
                    block_id = 138;
                    continue 'jump;
                }
                140 => {
                    self.put_u16(actor + field::Actor_reactionStep, 20);
                    self.put_i32(actor + field::Actor_reactionTimer, 10);
                    return 0;
                    block_id = 139;
                    continue 'jump;
                }
                141 => {
                    block_id = 139;
                    continue 'jump;
                    block_id = 140;
                    continue 'jump;
                }
                142 => {
                    block_id = 141;
                    continue 'jump;
                }
                143 => {
                    block_id = 142;
                    continue 'jump;
                }
                144 => {
                    block_id = 143;
                    continue 'jump;
                }
                145 => {
                    block_id = match attack {
                        19 => 141,
                        18 => 142,
                        17 => 143,
                        16 => 144,
                        _ => 140,
                    };
                }
                146 => {
                    block_id = 145;
                    continue 'jump;
                }
                147 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 32) != 0 {
                        146
                    } else {
                        138
                    };
                }
                148 => {
                    attack = self.i8(self.i32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_combatAttacks,
                    ) + move_) as i32;
                    block_id = 147;
                    continue 'jump;
                }
                149 => {
                    block_id = 148;
                    continue 'jump;
                }
                150 => {
                    block_id = 149;
                    continue 'jump;
                }
                151 => {
                    block_id = 150;
                    continue 'jump;
                }
                152 => {
                    block_id = 151;
                    continue 'jump;
                }
                153 => {
                    block_id = 152;
                    continue 'jump;
                }
                154 => {
                    block_id = 153;
                    continue 'jump;
                }
                155 => {
                    block_id = 154;
                    continue 'jump;
                }
                156 => {
                    block_id = 155;
                    continue 'jump;
                }
                157 => {
                    block_id = 156;
                    continue 'jump;
                }
                158 => {
                    block_id = 157;
                    continue 'jump;
                }
                159 => {
                    block_id = 158;
                    continue 'jump;
                }
                160 => {
                    block_id = 159;
                    continue 'jump;
                }
                161 => {
                    block_id = 160;
                    continue 'jump;
                }
                162 => {
                    block_id = 161;
                    continue 'jump;
                }
                163 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 61;
                    continue 'jump;
                    block_id = 162;
                    continue 'jump;
                }
                164 => {
                    block_id = match move_ {
                        14 => 148,
                        13 => 149,
                        12 => 150,
                        11 => 151,
                        10 => 152,
                        9 => 153,
                        8 => 154,
                        7 => 155,
                        6 => 156,
                        5 => 157,
                        4 => 158,
                        3 => 159,
                        2 => 160,
                        1 => 161,
                        0 => 162,
                        -1 => 163,
                        _ => 61,
                    };
                }
                165 => {
                    move_ = self.chooseAtDistance(actor, weights + field::CombatWeights_attack);
                    block_id = 164;
                    continue 'jump;
                }
                166 => {
                    block_id = 165;
                    continue 'jump;
                }
                167 => {
                    self.put_u16(actor + field::Actor_reactionStep, 35);
                    return special;
                    block_id = 166;
                    continue 'jump;
                }
                168 => block_id = if special != 0 { 167 } else { 166 },
                169 => {
                    special = self.dispatch(
                        self.i32(
                            self.i32(actor + field::Actor_profile)
                                + field::ActorProfile_specialAttack,
                        ),
                        &[actor as i32],
                    ) as u32;
                    block_id = 168;
                    continue 'jump;
                }
                170 => {
                    block_id = if self.i8(actor + field::Actor_objectCount) != 0 {
                        169
                    } else {
                        165
                    };
                }
                171 => {
                    block_id = 170;
                    continue 'jump;
                }
                172 => {
                    block_id = 171;
                    continue 'jump;
                }
                173 => {
                    self.put_u16(actor + field::Actor_reactionStep, 10);
                    return 0;
                    block_id = 172;
                    continue 'jump;
                }
                174 => {
                    block_id = 173;
                    continue 'jump;
                }
                175 => {
                    block_id = 174;
                    continue 'jump;
                }
                176 => {
                    block_id = 175;
                    continue 'jump;
                }
                177 => {
                    block_id = match self
                        .i32(self.i32(actor + field::Actor_target) + field::Actor_action)
                    {
                        76 => 173,
                        106 => 174,
                        69 => 175,
                        67 => 176,
                        _ => 172,
                    };
                }
                178 => {
                    block_id = 177;
                    continue 'jump;
                }
                179 => {
                    block_id = if self.i32(actor + field::Actor_target) != 0 {
                        178
                    } else {
                        171
                    };
                }
                180 => {
                    block_id = 179;
                    continue 'jump;
                }
                181 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 180;
                    continue 'jump;
                }
                182 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 181;
                    continue 'jump;
                }
                183 => {
                    self.selectCombatMove(actor, move_, self.randomBelow(60) + 30);
                    block_id = 181;
                    continue 'jump;
                }
                184 => block_id = if move_ == -1 { 182 } else { 183 },
                185 => {
                    move_ = self.chooseAtDistance(actor, weights + field::CombatWeights_movement);
                    block_id = 184;
                    continue 'jump;
                }
                186 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 185;
                    continue 'jump;
                }
                187 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 186;
                    continue 'jump;
                    block_id = 186;
                    continue 'jump;
                }
                188 => {
                    block_id = 186;
                    continue 'jump;
                    block_id = 187;
                    continue 'jump;
                }
                189 => {
                    self.put_u16(actor + field::Actor_reactionStep, 40);
                    block_id = 186;
                    continue 'jump;
                    block_id = 188;
                    continue 'jump;
                }
                190 => {
                    self.put_u16(actor + field::Actor_reactionStep, 12);
                    block_id = 186;
                    continue 'jump;
                    block_id = 189;
                    continue 'jump;
                }
                191 => {
                    block_id = match move_ {
                        -1 => 187,
                        2 => 188,
                        1 => 189,
                        0 => 190,
                        _ => 186,
                    };
                }
                192 => {
                    move_ = self.chooseAtDistance(actor, weights + field::CombatWeights_decision);
                    block_id = 191;
                    continue 'jump;
                }
                193 => {
                    self.put_i32(input, 0x10000000);
                    block_id = 3;
                    continue 'jump;
                    block_id = 192;
                    continue 'jump;
                }
                194 => {
                    block_id = if self.checkCloseTarget(actor) != 0 {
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
                    block_id = 3;
                    continue 'jump;
                    block_id = 195;
                    continue 'jump;
                }
                197 => {
                    self.put_i32(
                        input,
                        self.approachCombatRange(actor, 1, self.retreatRange(actor)) as i32,
                    );
                    block_id = 3;
                    continue 'jump;
                    block_id = 196;
                    continue 'jump;
                }
                198 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    block_id = 197;
                    continue 'jump;
                }
                199 => {
                    block_id = match self.u16(actor + field::Actor_reactionStep) as i32 {
                        86 => 8,
                        85 => 13,
                        81 => 14,
                        80 => 18,
                        76 => 19,
                        75 => 23,
                        71 => 24,
                        70 => 28,
                        65 => 32,
                        60 => 36,
                        31 => 47,
                        30 => 48,
                        20 => 56,
                        35 => 57,
                        17 => 58,
                        16 => 59,
                        15 => 60,
                        40 => 180,
                        12 => 185,
                        10 => 195,
                        5 => 196,
                        1 => 197,
                        0 => 198,
                        _ => 3,
                    };
                }
                200 => {
                    block_id = 199;
                    continue 'jump;
                }
                201 => {
                    return self.i32(input) as u32;
                    block_id = 200;
                    continue 'jump;
                }
                202 => {
                    block_id = if self.put_i32(
                        input,
                        self.checkTargetAim(
                            actor,
                            1500.0f32,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                25
                            } else {
                                30
                            }) as i16,
                            3,
                        ),
                    ) != 0
                    {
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
                    return self.i32(input) as u32;
                    block_id = 203;
                    continue 'jump;
                }
                205 => {
                    block_id = if ((self.u16(actor + field::Actor_reactionStep) as i32) == 10)
                        && (self.checkLowHealthRetreat(actor, input) != 0)
                    {
                        204
                    } else {
                        203
                    };
                }
                206 => {
                    block_id = 205;
                    continue 'jump;
                }
                207 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 206;
                    continue 'jump;
                }
                208 => {
                    block_id = if ((self.u32(actor + field::Actor_flags) & 0x10000) != 0)
                        && ((self.u16(actor + field::Actor_reactionStep) as i32) != 60)
                    {
                        207
                    } else {
                        206
                    };
                }
                209 => {
                    block_id = 208;
                    continue 'jump;
                }
                210 => {
                    block_id = 209;
                    continue 'jump;
                }
                211 => {
                    self.put_u16(actor + field::Actor_reaction, 16);
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    return self.i32(input) as u32;
                    block_id = 210;
                    continue 'jump;
                }
                212 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x80000000) != 0) {
                        211
                    } else {
                        210
                    };
                }
                213 => {
                    self.rememberTarget(
                        actor,
                        (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                    );
                    block_id = 212;
                    continue 'jump;
                }
                214 => {
                    block_id = 209;
                    continue 'jump;
                }
                215 => {
                    block_id = 214;
                    continue 'jump;
                }
                216 => {
                    self.turnTowardTarget(actor);
                    block_id = 215;
                    continue 'jump;
                }
                217 => {
                    block_id = if self.i32(actor + field::Actor_action) == 1 {
                        216
                    } else {
                        215
                    };
                }
                218 => {
                    self.put_u16(actor + field::Actor_reaction, 17);
                    block_id = 217;
                    continue 'jump;
                }
                219 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 218;
                    continue 'jump;
                }
                220 => {
                    block_id = if (self.u16(actor + field::Actor_reactionSubstep) as i32) < 50 {
                        219
                    } else {
                        218
                    };
                }
                221 => {
                    self.signalPlayerAlert(actor, 1);
                    block_id = 220;
                    continue 'jump;
                }
                222 => {
                    block_id = 221;
                    continue 'jump;
                }
                223 => {
                    self.playProfileSound(actor, 10);
                    block_id = 222;
                    continue 'jump;
                }
                224 => {
                    block_id = if (self.i16((data::roster + field::ActorRoster_soundCooldowns) + 18)
                        as i32)
                        <= 0
                    {
                        223
                    } else {
                        222
                    };
                }
                225 => {
                    block_id = 224;
                    continue 'jump;
                }
                226 => {
                    return self.i32(input) as u32;
                    block_id = 221;
                    continue 'jump;
                }
                227 => {
                    block_id = if !(self.checkAttackerTurn(actor) != 0) {
                        226
                    } else {
                        221
                    };
                }
                228 => {
                    block_id = if (self.u16(actor + field::Actor_reaction) as i32) == 14 {
                        225
                    } else {
                        227
                    };
                }
                229 => {
                    self.put_i16(
                        actor + field::Actor_sightMemory,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        }) as i16,
                    );
                    block_id = 228;
                    continue 'jump;
                }
                230 => {
                    self.rememberTarget(
                        actor,
                        self.i32(actor + field::Actor_target) + field::Actor_position,
                    );
                    block_id = 229;
                    continue 'jump;
                }
                231 => {
                    block_id = if !((self.u32(actor + field::Actor_flags) & 0x8000000) != 0) {
                        230
                    } else {
                        229
                    };
                }
                232 => {
                    block_id = 231;
                    continue 'jump;
                }
                233 => {
                    block_id = 214;
                    continue 'jump;
                }
                234 => {
                    block_id = 233;
                    continue 'jump;
                }
                235 => {
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    block_id = 234;
                    continue 'jump;
                }
                236 => {
                    block_id = if (self.u16(actor + field::Actor_reactionStep) as i32) > 1 {
                        235
                    } else {
                        234
                    };
                }
                237 => {
                    block_id = 236;
                    continue 'jump;
                }
                238 => {
                    self.playProfileSound(actor, 9);
                    block_id = 237;
                    continue 'jump;
                }
                239 => {
                    block_id = if (self.i16((data::roster + field::ActorRoster_soundCooldowns) + 20)
                        as i32)
                        <= 0
                    {
                        238
                    } else {
                        237
                    };
                }
                240 => {
                    self.signalTargetAlert(actor, 1);
                    self.put_u16(actor + field::Actor_reaction, 14);
                    block_id = 239;
                    continue 'jump;
                }
                241 => {
                    block_id = if (self.u16(actor + field::Actor_reaction) as i32) == 17 {
                        240
                    } else {
                        233
                    };
                }
                242 => {
                    block_id = 241;
                    continue 'jump;
                }
                243 => {
                    self.put_i32(actor + field::Actor_detectionTimer, 0);
                    block_id = 242;
                    continue 'jump;
                }
                244 => {
                    block_id = if self.actorMovementMode(self.i32(actor + field::Actor_target)) != 0
                    {
                        243
                    } else {
                        242
                    };
                }
                245 => {
                    block_id = 244;
                    continue 'jump;
                }
                246 => {
                    self.put_i16(
                        actor + field::Actor_sightMemory,
                        self.i16(actor + field::Actor_sightMemory).wrapping_sub(1),
                    );
                    self.rememberTarget(
                        actor,
                        self.i32(actor + field::Actor_target) + field::Actor_position,
                    );
                    self.signalTargetAlert(actor, 1);
                    block_id = 245;
                    continue 'jump;
                }
                247 => {
                    block_id = if (self.i16(actor + field::Actor_sightMemory) as i32) > 0 {
                        246
                    } else {
                        245
                    };
                }
                248 => {
                    block_id = 247;
                    continue 'jump;
                }
                249 => {
                    self.put_i16(actor + field::Actor_sightMemory, 0);
                    block_id = 248;
                    continue 'jump;
                }
                250 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x8000000) != 0 {
                        249
                    } else {
                        248
                    };
                }
                251 => {
                    block_id = 250;
                    continue 'jump;
                }
                252 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        232
                    } else {
                        251
                    };
                }
                253 => {
                    block_id = 252;
                    continue 'jump;
                }
                254 => {
                    block_id = if (self.i8(actor + field::Actor_retreatState) as i32) != 1 {
                        253
                    } else {
                        209
                    };
                }
                255 => {
                    block_id = if ((self.u8(actor + field::Actor_faction) as i32) != 1)
                        && ((self.u8(actor + field::Actor_faction) as i32) != 0)
                    {
                        213
                    } else {
                        254
                    };
                }
                256 => {
                    weights = self.i32(
                        data::combatWeights
                            + (self.u16(actor + field::Actor_spawnVariant) as i32) * 4,
                    );
                    block_id = 255;
                    continue 'jump;
                }
                257 => {
                    return self.i32(input) as u32;
                    block_id = 256;
                    continue 'jump;
                }
                258 => {
                    block_id = if self.put_i32(input, self.broadcastPlayerAlert(actor, 1)) != 0 {
                        257
                    } else {
                        256
                    };
                }
                259 => {
                    self.put_i32(input, 0);
                    block_id = 258;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
