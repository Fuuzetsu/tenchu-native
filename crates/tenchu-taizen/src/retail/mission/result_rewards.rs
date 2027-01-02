use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn grantMissionRewards(&self, result: i32) {
        let locals = self.locals(256);
        let mut j: i32 = 0;
        let mut character: i32 = 0;
        let rankCounts = locals.at(0);
        let quantities = locals.at(16);
        let common = locals.at(64);
        let personal = locals.at(96);
        let special = locals.at(144);
        let picks = locals.at(176);
        let reordered = locals.at(208);
        let pair = locals.at(240);
        let mut i: i32 = 0;
        let mut panel: i32 = 0;
        let mut locked: i32 = 0;
        let mut stage: i32 = 0;
        let mut counts: i32 = 0;
        let mut amounts: i32 = 0;
        let mut block_id = 173;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 92;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    block_id = 100;
                    continue 'jump;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = if (self.i8(locked + (stage % 8) * 1) as i32) == 0 {
                        2
                    } else {
                        1
                    };
                }
                4 => {
                    self.memcpy(picks, reordered, 32);
                    block_id = 111;
                    continue 'jump;
                    block_id = 3;
                    continue 'jump;
                }
                5 => block_id = if j < (i + 1) { 7 } else { 4 },
                6 => {
                    j = j.wrapping_add(1);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    self.put_i32(reordered + j * 4, self.i32(picks + (j - 1) * 4));
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    j = 1;
                    block_id = 5;
                    continue 'jump;
                }
                9 => {
                    self.put_i32(reordered + j * 4, self.i32(picks + i * 4));
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    j = 0;
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    self.memcpy(picks, reordered, 32);
                    block_id = 143;
                    continue 'jump;
                    block_id = 10;
                    continue 'jump;
                }
                12 => block_id = if j < (i + 1) { 14 } else { 11 },
                13 => {
                    j = j.wrapping_add(1);
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.put_i32(reordered + j * 4, self.i32(picks + (j - 1) * 4));
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    j = 1;
                    block_id = 12;
                    continue 'jump;
                }
                16 => {
                    self.put_i32(reordered + j * 4, self.i32(picks + i * 4));
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    j = 0;
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    self.memcpy(picks, reordered, 32);
                    block_id = 52;
                    continue 'jump;
                    block_id = 17;
                    continue 'jump;
                }
                19 => block_id = if j < (i + 1) { 21 } else { 18 },
                20 => {
                    j = j.wrapping_add(1);
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    self.put_i32(reordered + j * 4, self.i32(picks + (j - 1) * 4));
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    j = 1;
                    block_id = 19;
                    continue 'jump;
                }
                23 => {
                    self.put_i32(reordered + j * 4, self.i32(picks + i * 4));
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    j = 0;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 89;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = if i < (self.i8(counts + 2) as i32) {
                        30
                    } else {
                        27
                    }
                }
                29 => {
                    i = i.wrapping_add(1);
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_item,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_item) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_icon,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_icon) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_count,
                        self.i8(amounts + (8 + i) * 1) as i32,
                    );
                    self.put_i32(
                        panel + field::RewardPanel_count,
                        self.i32(panel + field::RewardPanel_count).wrapping_add(1),
                    );
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    i = 0;
                    block_id = 28;
                    continue 'jump;
                }
                32 => {
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = if (self.i8(counts + 2) as i32) > 0 {
                        32
                    } else {
                        26
                    }
                }
                34 => {
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    block_id = 25;
                    continue 'jump;
                }
                36 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_item,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_item) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_icon,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_icon) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_count,
                        self.i8(amounts + 8) as i32,
                    );
                    self.put_i32(
                        panel + field::RewardPanel_count,
                        self.i32(panel + field::RewardPanel_count).wrapping_add(1),
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_item,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_item) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_icon,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_icon) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_count,
                        self.i8(amounts + 8) as i32,
                    );
                    self.put_i32(panel + field::RewardPanel_showSpecial, 1);
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    block_id = if self.i32(panel + field::RewardPanel_rank) == 0 {
                        36
                    } else {
                        35
                    };
                }
                38 => {
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    block_id = if (self.i8(locked + (stage % 8) * 1) as i32) == 0 {
                        34
                    } else {
                        38
                    };
                }
                40 => {
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    block_id = 89;
                    continue 'jump;
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    block_id = if (self.i16((special + (stage % 8) * 4) + field::RewardType_item)
                        as i32)
                        != 0x2734
                    {
                        41
                    } else {
                        40
                    };
                }
                43 => {
                    block_id = 42;
                    continue 'jump;
                }
                44 => block_id = if i < 2 { 46 } else { 43 },
                45 => {
                    i = i.wrapping_add(1);
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_item,
                        self.i16(
                            ((personal + self.i32(panel + field::RewardPanel_variant) * 12)
                                + self.i32(picks + i * 4) * 4)
                                + field::RewardType_item,
                        ) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_icon,
                        self.i16(
                            ((personal + self.i32(panel + field::RewardPanel_variant) * 12)
                                + self.i32(picks + i * 4) * 4)
                                + field::RewardType_icon,
                        ) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_count,
                        self.i32(pair + i * 4),
                    );
                    self.put_i32(
                        panel + field::RewardPanel_count,
                        self.i32(panel + field::RewardPanel_count).wrapping_add(1),
                    );
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    i = 0;
                    block_id = 44;
                    continue 'jump;
                }
                48 => {
                    block_id = 47;
                    continue 'jump;
                }
                49 => block_id = if i < 2 { 66 } else { 48 },
                50 => {
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    i = i.wrapping_add(1);
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    block_id = 24;
                    continue 'jump;
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    block_id = if self.i32(picks + 0) > self.i32(picks + i * 4) {
                        54
                    } else {
                        53
                    };
                }
                56 => {
                    block_id = 55;
                    continue 'jump;
                }
                57 => block_id = if j == i { 56 } else { 50 },
                58 => {
                    block_id = 57;
                    continue 'jump;
                }
                59 => block_id = if j < i { 64 } else { 58 },
                60 => {
                    j = j.wrapping_add(1);
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = 58;
                    continue 'jump;
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    block_id = if self.i32(picks + j * 4) == self.i32(picks + i * 4) {
                        62
                    } else {
                        61
                    };
                }
                64 => {
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    j = 0;
                    block_id = 59;
                    continue 'jump;
                }
                66 => {
                    self.put_i32(picks + i * 4, self.nextRandom() % 2);
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    self.put_i32(picks + 0, self.nextRandom() % 2);
                    i = 1;
                    block_id = 49;
                    continue 'jump;
                }
                68 => block_id = if i < 2 { 70 } else { 67 },
                69 => {
                    i = i.wrapping_add(1);
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    self.put_i32(picks + i * 4, -1);
                    self.put_i32(reordered + i * 4, -1);
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    i = 0;
                    block_id = 68;
                    continue 'jump;
                }
                72 => {
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    {
                        let place = pair + 0;
                        self.put_i32(place, self.i32(place) + 2);
                    };
                    {
                        let place = pair + 4;
                        self.put_i32(place, self.i32(place) + 3);
                    };
                    block_id = 72;
                    continue 'jump;
                }
                74 => {
                    block_id = if (self.i8(counts + 2) as i32) > 0 {
                        73
                    } else {
                        72
                    }
                }
                75 => {
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    {
                        let place = pair + 0;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                    {
                        let place = pair + 4;
                        self.put_i32(place, self.i32(place) + 2);
                    };
                    block_id = 75;
                    continue 'jump;
                }
                77 => {
                    block_id = if (self.i8(counts + 1) as i32) > 0 {
                        76
                    } else {
                        75
                    }
                }
                78 => {
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    {
                        let place = pair + 0;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                    {
                        let place = pair + 4;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    block_id = if (self.i8(counts + 0) as i32) > 0 {
                        79
                    } else {
                        78
                    }
                }
                81 => {
                    block_id = 80;
                    continue 'jump;
                }
                82 => {
                    self.clearBytes(pair, 8);
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    return;
                    block_id = 82;
                    continue 'jump;
                }
                84 => {
                    block_id = if i < self.i32(panel + field::RewardPanel_count) {
                        86
                    } else {
                        83
                    };
                }
                85 => {
                    i = i.wrapping_add(1);
                    block_id = 84;
                    continue 'jump;
                }
                86 => {
                    self.addProfileStock(
                        character,
                        self.i32(
                            ((panel + field::RewardPanel_rewards) + i * 12)
                                + field::ResultReward_icon,
                        ),
                        self.i32(
                            ((panel + field::RewardPanel_rewards) + i * 12)
                                + field::ResultReward_count,
                        ),
                    );
                    block_id = 85;
                    continue 'jump;
                }
                87 => {
                    i = 0;
                    block_id = 84;
                    continue 'jump;
                }
                88 => {
                    block_id = 87;
                    continue 'jump;
                }
                89 => {
                    character = self.getPlayerCharacter(self.i32(data::localPlayerSlot));
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    block_id = 89;
                    continue 'jump;
                }
                91 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_item,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_item) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_icon,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_icon) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_count,
                        self.i8(amounts + 8) as i32,
                    );
                    self.put_i32(
                        panel + field::RewardPanel_count,
                        self.i32(panel + field::RewardPanel_count).wrapping_add(1),
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_item,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_item) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_icon,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_icon) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_count,
                        self.i8(amounts + 8) as i32,
                    );
                    self.put_i32(panel + field::RewardPanel_showSpecial, 1);
                    block_id = 90;
                    continue 'jump;
                }
                92 => {
                    block_id = if self.i32(panel + field::RewardPanel_rank) == 0 {
                        91
                    } else {
                        90
                    };
                }
                93 => {
                    block_id = 89;
                    continue 'jump;
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    block_id = if i < (self.i8(counts + 2) as i32) {
                        97
                    } else {
                        94
                    }
                }
                96 => {
                    i = i.wrapping_add(1);
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_item,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_item) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_icon,
                        self.i16((special + (stage % 8) * 4) + field::RewardType_icon) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_count,
                        self.i8(amounts + (8 + i) * 1) as i32,
                    );
                    self.put_i32(
                        panel + field::RewardPanel_count,
                        self.i32(panel + field::RewardPanel_count).wrapping_add(1),
                    );
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    i = 0;
                    block_id = 95;
                    continue 'jump;
                }
                99 => {
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    block_id = if (self.i8(counts + 2) as i32) > 0 {
                        99
                    } else {
                        93
                    }
                }
                101 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 100;
                    continue 'jump;
                }
                102 => {
                    block_id = 101;
                    continue 'jump;
                }
                103 => {
                    block_id = if i < (self.i8(counts + 1) as i32) {
                        105
                    } else {
                        102
                    };
                }
                104 => {
                    i = i.wrapping_add(1);
                    block_id = 103;
                    continue 'jump;
                }
                105 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_item,
                        self.i16(
                            ((personal + self.i32(panel + field::RewardPanel_variant) * 12)
                                + self.i32(picks + i * 4) * 4)
                                + field::RewardType_item,
                        ) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_icon,
                        self.i16(
                            ((personal + self.i32(panel + field::RewardPanel_variant) * 12)
                                + self.i32(picks + i * 4) * 4)
                                + field::RewardType_icon,
                        ) as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_count,
                        self.i8(amounts + (5 + i) * 1) as i32,
                    );
                    self.put_i32(
                        panel + field::RewardPanel_count,
                        self.i32(panel + field::RewardPanel_count).wrapping_add(1),
                    );
                    block_id = 104;
                    continue 'jump;
                }
                106 => {
                    i = 0;
                    block_id = 103;
                    continue 'jump;
                }
                107 => {
                    block_id = 106;
                    continue 'jump;
                }
                108 => {
                    block_id = if i < (self.i8(counts + 1) as i32) {
                        125
                    } else {
                        107
                    };
                }
                109 => {
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    block_id = 109;
                    continue 'jump;
                }
                111 => {
                    i = i.wrapping_add(1);
                    block_id = 110;
                    continue 'jump;
                }
                112 => {
                    block_id = 111;
                    continue 'jump;
                }
                113 => {
                    block_id = 10;
                    continue 'jump;
                    block_id = 112;
                    continue 'jump;
                }
                114 => {
                    block_id = if self.i32(picks + 0) > self.i32(picks + i * 4) {
                        113
                    } else {
                        112
                    };
                }
                115 => {
                    block_id = 114;
                    continue 'jump;
                }
                116 => block_id = if j == i { 115 } else { 109 },
                117 => {
                    block_id = 116;
                    continue 'jump;
                }
                118 => block_id = if j < i { 123 } else { 117 },
                119 => {
                    j = j.wrapping_add(1);
                    block_id = 118;
                    continue 'jump;
                }
                120 => {
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    block_id = 117;
                    continue 'jump;
                    block_id = 120;
                    continue 'jump;
                }
                122 => {
                    block_id = if self.i32(picks + j * 4) == self.i32(picks + i * 4) {
                        121
                    } else {
                        120
                    };
                }
                123 => {
                    block_id = 122;
                    continue 'jump;
                }
                124 => {
                    j = 0;
                    block_id = 118;
                    continue 'jump;
                }
                125 => {
                    self.put_i32(picks + i * 4, self.nextRandom() % 3);
                    block_id = 124;
                    continue 'jump;
                }
                126 => {
                    self.put_i32(picks + 0, self.nextRandom() % 3);
                    i = 1;
                    block_id = 108;
                    continue 'jump;
                }
                127 => {
                    block_id = if i < (self.i8(counts + 1) as i32) {
                        129
                    } else {
                        126
                    };
                }
                128 => {
                    i = i.wrapping_add(1);
                    block_id = 127;
                    continue 'jump;
                }
                129 => {
                    self.put_i32(picks + i * 4, -1);
                    self.put_i32(reordered + i * 4, -1);
                    block_id = 128;
                    continue 'jump;
                }
                130 => {
                    i = 0;
                    block_id = 127;
                    continue 'jump;
                }
                131 => {
                    block_id = 130;
                    continue 'jump;
                }
                132 => {
                    block_id = if (self.i8(counts + 1) as i32) > 0 {
                        131
                    } else {
                        101
                    };
                }
                133 => {
                    block_id = 132;
                    continue 'jump;
                }
                134 => {
                    block_id = 133;
                    continue 'jump;
                }
                135 => {
                    block_id = if i < (self.i8(counts + 0) as i32) {
                        137
                    } else {
                        134
                    };
                }
                136 => {
                    i = i.wrapping_add(1);
                    block_id = 135;
                    continue 'jump;
                }
                137 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_item,
                        self.i16((common + self.i32(picks + i * 4) * 4) + field::RewardType_item)
                            as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_icon,
                        self.i16((common + self.i32(picks + i * 4) * 4) + field::RewardType_icon)
                            as i32,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards)
                            + self.i32(panel + field::RewardPanel_count) * 12)
                            + field::ResultReward_count,
                        self.i8(amounts + i) as i32,
                    );
                    self.put_i32(
                        panel + field::RewardPanel_count,
                        self.i32(panel + field::RewardPanel_count).wrapping_add(1),
                    );
                    block_id = 136;
                    continue 'jump;
                }
                138 => {
                    i = 0;
                    block_id = 135;
                    continue 'jump;
                }
                139 => {
                    block_id = 138;
                    continue 'jump;
                }
                140 => {
                    block_id = if i < (self.i8(counts + 0) as i32) {
                        157
                    } else {
                        139
                    };
                }
                141 => {
                    block_id = 140;
                    continue 'jump;
                }
                142 => {
                    block_id = 141;
                    continue 'jump;
                }
                143 => {
                    i = i.wrapping_add(1);
                    block_id = 142;
                    continue 'jump;
                }
                144 => {
                    block_id = 143;
                    continue 'jump;
                }
                145 => {
                    block_id = 17;
                    continue 'jump;
                    block_id = 144;
                    continue 'jump;
                }
                146 => {
                    block_id = if self.i32(picks + 0) > self.i32(picks + i * 4) {
                        145
                    } else {
                        144
                    };
                }
                147 => {
                    block_id = 146;
                    continue 'jump;
                }
                148 => block_id = if j == i { 147 } else { 141 },
                149 => {
                    block_id = 148;
                    continue 'jump;
                }
                150 => block_id = if j < i { 155 } else { 149 },
                151 => {
                    j = j.wrapping_add(1);
                    block_id = 150;
                    continue 'jump;
                }
                152 => {
                    block_id = 151;
                    continue 'jump;
                }
                153 => {
                    block_id = 149;
                    continue 'jump;
                    block_id = 152;
                    continue 'jump;
                }
                154 => {
                    block_id = if self.i32(picks + j * 4) == self.i32(picks + i * 4) {
                        153
                    } else {
                        152
                    };
                }
                155 => {
                    block_id = 154;
                    continue 'jump;
                }
                156 => {
                    j = 0;
                    block_id = 150;
                    continue 'jump;
                }
                157 => {
                    self.put_i32(picks + i * 4, self.nextRandom() % 5);
                    block_id = 156;
                    continue 'jump;
                }
                158 => {
                    self.put_i32(picks + 0, self.nextRandom() % 5);
                    i = 1;
                    block_id = 140;
                    continue 'jump;
                }
                159 => {
                    block_id = if i < (self.i8(counts + 0) as i32) {
                        161
                    } else {
                        158
                    };
                }
                160 => {
                    i = i.wrapping_add(1);
                    block_id = 159;
                    continue 'jump;
                }
                161 => {
                    self.put_i32(picks + i * 4, -1);
                    self.put_i32(reordered + i * 4, -1);
                    block_id = 160;
                    continue 'jump;
                }
                162 => {
                    i = 0;
                    block_id = 159;
                    continue 'jump;
                }
                163 => {
                    block_id = 162;
                    continue 'jump;
                }
                164 => {
                    block_id = if (self.i8(counts + 0) as i32) > 0 {
                        163
                    } else {
                        133
                    };
                }
                165 => {
                    block_id = 164;
                    continue 'jump;
                }
                166 => {
                    block_id = 82;
                    continue 'jump;
                    block_id = 165;
                    continue 'jump;
                }
                167 => {
                    block_id = if self.i32(panel + field::RewardPanel_variant) == 3 {
                        166
                    } else {
                        165
                    };
                }
                168 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_item,
                        0,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_icon,
                        0,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_count,
                        0,
                    );
                    self.put_i32(panel + field::RewardPanel_showSpecial, 0);
                    counts = rankCounts + self.i32(panel + field::RewardPanel_rank) * 3;
                    amounts = quantities + self.i32(panel + field::RewardPanel_rank) * 9;
                    block_id = 167;
                    continue 'jump;
                }
                169 => block_id = if i < 8 { 171 } else { 168 },
                170 => {
                    i = i.wrapping_add(1);
                    block_id = 169;
                    continue 'jump;
                }
                171 => {
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + i * 12) + field::ResultReward_item,
                        0,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + i * 12) + field::ResultReward_icon,
                        0,
                    );
                    self.put_i32(
                        ((panel + field::RewardPanel_rewards) + i * 12) + field::ResultReward_count,
                        0,
                    );
                    block_id = 170;
                    continue 'jump;
                }
                172 => {
                    i = 0;
                    block_id = 169;
                    continue 'jump;
                }
                173 => {
                    self.memset(rankCounts, 0, 15);
                    self.put_i8(rankCounts + 0, 5);
                    self.put_i8(rankCounts + 1, 3);
                    self.put_i8(rankCounts + 2, 1);
                    self.put_i8(rankCounts + 3, 5);
                    self.put_i8(rankCounts + 4, 2);
                    self.put_i8(rankCounts + 5, 1);
                    self.put_i8(rankCounts + 6, 4);
                    self.put_i8(rankCounts + 7, 1);
                    self.put_i8(rankCounts + 8, 0);
                    self.put_i8(rankCounts + 9, 4);
                    self.put_i8(rankCounts + 10, 0);
                    self.put_i8(rankCounts + 11, 0);
                    self.put_i8(rankCounts + 12, 3);
                    self.put_i8(rankCounts + 13, 0);
                    self.put_i8(rankCounts + 14, 0);
                    self.memset(quantities, 0, 45);
                    self.put_i8(quantities + 0, 3);
                    self.put_i8(quantities + 1, 3);
                    self.put_i8(quantities + 2, 3);
                    self.put_i8(quantities + 3, 2);
                    self.put_i8(quantities + 4, 2);
                    self.put_i8(quantities + 5, 1);
                    self.put_i8(quantities + 6, 1);
                    self.put_i8(quantities + 7, 1);
                    self.put_i8(quantities + 8, 2);
                    self.put_i8(quantities + 9, 2);
                    self.put_i8(quantities + 10, 2);
                    self.put_i8(quantities + 11, 2);
                    self.put_i8(quantities + 12, 2);
                    self.put_i8(quantities + 13, 2);
                    self.put_i8(quantities + 14, 1);
                    self.put_i8(quantities + 15, 1);
                    self.put_i8(quantities + 16, 0);
                    self.put_i8(quantities + 17, 1);
                    self.put_i8(quantities + 18, 2);
                    self.put_i8(quantities + 19, 2);
                    self.put_i8(quantities + 20, 2);
                    self.put_i8(quantities + 21, 2);
                    self.put_i8(quantities + 22, 0);
                    self.put_i8(quantities + 23, 1);
                    self.put_i8(quantities + 24, 0);
                    self.put_i8(quantities + 25, 0);
                    self.put_i8(quantities + 26, 0);
                    self.put_i8(quantities + 27, 2);
                    self.put_i8(quantities + 28, 2);
                    self.put_i8(quantities + 29, 1);
                    self.put_i8(quantities + 30, 1);
                    self.put_i8(quantities + 31, 0);
                    self.put_i8(quantities + 32, 0);
                    self.put_i8(quantities + 33, 0);
                    self.put_i8(quantities + 34, 0);
                    self.put_i8(quantities + 35, 0);
                    self.put_i8(quantities + 36, 1);
                    self.put_i8(quantities + 37, 1);
                    self.put_i8(quantities + 38, 1);
                    self.put_i8(quantities + 39, 0);
                    self.put_i8(quantities + 40, 0);
                    self.put_i8(quantities + 41, 0);
                    self.put_i8(quantities + 42, 0);
                    self.put_i8(quantities + 43, 0);
                    self.put_i8(quantities + 44, 0);
                    self.memset(common, 0, 20);
                    self.put_i16(common + 0, 0x2711);
                    self.put_i16(common + 2, 0);
                    self.put_i16(common + 4, 0x2713);
                    self.put_i16(common + 6, 1);
                    self.put_i16(common + 8, 0x2718);
                    self.put_i16(common + 10, 2);
                    self.put_i16(common + 12, 0x2724);
                    self.put_i16(common + 14, 3);
                    self.put_i16(common + 16, 0x2719);
                    self.put_i16(common + 18, 4);
                    self.memset(personal, 0, 48);
                    self.put_i16(personal + 0, 0x2742);
                    self.put_i16(personal + 2, 5);
                    self.put_i16(personal + 4, 0x2730);
                    self.put_i16(personal + 6, 6);
                    self.put_i16(personal + 8, 0x2739);
                    self.put_i16(personal + 10, 7);
                    self.put_i16(personal + 12, 0x2748);
                    self.put_i16(personal + 14, 8);
                    self.put_i16(personal + 16, 0x2749);
                    self.put_i16(personal + 18, 9);
                    self.put_i16(personal + 20, 0x2746);
                    self.put_i16(personal + 22, 10);
                    self.put_i16(personal + 24, 0x274d);
                    self.put_i16(personal + 26, 11);
                    self.put_i16(personal + 28, 0x2745);
                    self.put_i16(personal + 30, 12);
                    self.put_i16(personal + 32, 0x2744);
                    self.put_i16(personal + 34, 13);
                    self.put_i16(personal + 36, 0x2711);
                    self.put_i16(personal + 38, 0);
                    self.put_i16(personal + 40, 0x2724);
                    self.put_i16(personal + 42, 3);
                    self.put_i16(personal + 44, 0x2711);
                    self.put_i16(personal + 46, 0);
                    self.memset(special, 0, 32);
                    self.put_i16(special + 0, 0x2723);
                    self.put_i16(special + 2, 14);
                    self.put_i16(special + 4, 0x2715);
                    self.put_i16(special + 6, 15);
                    self.put_i16(special + 8, 0x2714);
                    self.put_i16(special + 10, 16);
                    self.put_i16(special + 12, 0x2734);
                    self.put_i16(special + 14, 17);
                    self.put_i16(special + 16, 0x2722);
                    self.put_i16(special + 18, 18);
                    self.put_i16(special + 20, 0x272f);
                    self.put_i16(special + 22, 19);
                    self.put_i16(special + 24, 0x2716);
                    self.put_i16(special + 26, 20);
                    self.put_i16(special + 28, 0x2743);
                    self.put_i16(special + 30, 21);
                    panel = result;
                    locked = (((data::profileData + field::SaveProfile_stock)
                        + self.getPlayerCharacter(self.i32(data::localPlayerSlot)) * 68)
                        + field::CharacterStock_locked)
                        + 14;
                    stage = self.i8(data::currentStage + field::MissionStage_storyMission) as i32;
                    self.put_i32(
                        panel + field::RewardPanel_rank,
                        self.getMissionRank(self.i32(data::localPlayerSlot), 0),
                    );
                    self.put_i32(
                        panel + field::RewardPanel_variant,
                        self.profileVariant(
                            self.getPlayerCharacter(self.i32(data::localPlayerSlot)),
                        ) - 2,
                    );
                    self.put_i32(panel + field::RewardPanel_count, 0);
                    block_id = 172;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
}
