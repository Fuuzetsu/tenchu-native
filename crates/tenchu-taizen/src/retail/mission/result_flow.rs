use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn showResultHelp(&self, screen: i32) {
        self.put_i32(screen + field::Results_step, 501);
        self.put_i32(screen + field::Results_panel, 4);
        self.put_i32((screen + field::Results_help) + field::ResultHelp_step, 0);
        self.playSound(85, 4095, 4095);
    }
    pub(crate) fn showRanking(&self, screen: i32) {
        self.put_i32(screen + field::Results_step, 501);
        self.put_i32(screen + field::Results_panel, 2);
        self.put_i32(screen + field::Results_panelStatus, 0);
        self.playSound(38, 4095, 4095);
    }
    pub(crate) fn showRewards(&self, screen: i32) {
        self.put_i32(screen + field::Results_step, 501);
        self.put_i32(screen + field::Results_panel, 3);
        self.playSound(22, 4095, 4095);
    }
    pub(crate) fn showResultExit(&self, screen: i32) {
        self.playSound(22, 4095, 4095);
        self.put_i32(screen + field::Results_step, 501);
        self.put_i32(screen + field::Results_panel, 5);
        self.put_i32((screen + field::Results_exit) + field::ResultExit_step, 0);
    }
    pub(crate) fn hideScoreDetail(&self, screen: i32) {
        self.put_i32(screen + field::Results_panel, 1);
        self.put_i32(
            (screen + field::Results_breakdown) + field::ScoreDetail_step,
            0,
        );
        self.put_i32(screen + field::Results_step, 600);
        self.playSound(12, 4095, 4095);
    }
    pub(crate) fn updateResults(&self, task: i32) {
        let mut screen: i32 = 0;
        let mut index: i32 = 0;
        let mut progress: i32 = 0;
        let mut chapter: i32 = 0;
        let mut stage: i32 = 0;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut block_id = 312;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.drawResultExit(screen);
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 11;
                    continue 'jump;
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.drawResultHelp(screen + field::Results_help);
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = 14;
                    continue 'jump;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.drawRewardPanel(screen + field::Results_reward);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    return;
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = if self.i32(screen + field::Results_showExit) != 0 {
                        10
                    } else {
                        9
                    };
                }
                12 => {
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    block_id = 4;
                    continue 'jump;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = if self.i32(screen + field::Results_showHelp) != 0 {
                        13
                    } else {
                        12
                    };
                }
                15 => {
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    block_id = 6;
                    continue 'jump;
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = if self.i32(screen + field::Results_showRewards) != 0 {
                        16
                    } else {
                        15
                    };
                }
                18 => {
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    self.drawResultSummary(screen);
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = 77;
                    continue 'jump;
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    self.drawResultBackground(screen, self.i32(screen + field::Results_rank));
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 80;
                    continue 'jump;
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    self.startNarration(screen + field::Results_narrationDone);
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    self.put_i32(screen + field::Results_showScore, 1);
                    self.put_i32(screen + field::Results_showExit, 0);
                    block_id = 125;
                    continue 'jump;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    self.put_i32(screen + field::Results_showBackground, 1);
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    self.put_i32(screen + field::Results_showScore, 1);
                    block_id = 125;
                    continue 'jump;
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    self.put_i32(screen + field::Results_showBackground, 1);
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = 136;
                    continue 'jump;
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    self.put_i32(screen + field::Results_step, 700);
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = 136;
                    continue 'jump;
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    self.put_i32(screen + field::Results_step, 900);
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    self.put_i32(screen + field::Results_step, 500);
                    block_id = 136;
                    continue 'jump;
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    self.put_i32(screen + field::Results_panel, -1);
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    self.put_i32(screen + field::Results_showRewards, 1);
                    block_id = 165;
                    continue 'jump;
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    self.put_i32(screen + field::Results_showScore, 0);
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    self.put_i32(screen + field::Results_showHelp, 1);
                    block_id = 165;
                    continue 'jump;
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    self.put_i32(screen + field::Results_showScore, 0);
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    self.put_i32(screen + field::Results_showScore, 0);
                    self.put_i32(screen + field::Results_rankingDone, 0);
                    self.startRanking(
                        screen + field::Results_rankingDone,
                        index,
                        self.i32(screen + field::Results_scoreRow),
                        self.i32(screen + field::Results_timeRow),
                        0,
                    );
                    block_id = 165;
                    continue 'jump;
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    self.put_i32(screen + field::Results_showBackground, 0);
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    self.showRanking(screen);
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    self.hideScoreDetail(screen);
                    block_id = 42;
                    continue 'jump;
                }
                44 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    self.showRewards(screen);
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    self.hideScoreDetail(screen);
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    self.showResultExit(screen);
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    self.put_i32(screen + field::Results_step, 600);
                    self.put_i32(screen + field::Results_panel, 0);
                    self.put_i32(
                        (screen + field::Results_breakdown) + field::ScoreDetail_step,
                        0,
                    );
                    self.put_i32(
                        (screen + field::Results_breakdown) + field::ScoreDetail_showStats,
                        0,
                    );
                    self.playSound(12, 4095, 4095);
                    block_id = 80;
                    continue 'jump;
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    self.put_i32(screen + field::Results_detail, 1);
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    self.showRanking(screen);
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    self.showRewards(screen);
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    self.put_i32(screen + field::Results_step, 600);
                    self.put_i32(screen + field::Results_panelStatus, 0);
                    self.put_i32(screen + field::Results_panel, 0);
                    self.put_i32(
                        (screen + field::Results_breakdown) + field::ScoreDetail_step,
                        0,
                    );
                    self.put_i32(
                        (screen + field::Results_breakdown) + field::ScoreDetail_showStats,
                        0,
                    );
                    self.playSound(12, 4095, 4095);
                    block_id = 80;
                    continue 'jump;
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    self.put_i32(screen + field::Results_detail, 1);
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    block_id = 80;
                    continue 'jump;
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    self.showResultExit(screen);
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    block_id = 234;
                    continue 'jump;
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    self.playSound(
                        (self.i32((screen + field::Results_sounds) + i * 4) as u16) as u32,
                        4095,
                        4095,
                    );
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    block_id = if self.i32((screen + field::Results_sounds) + i * 4) != -1 {
                        62
                    } else {
                        61
                    };
                }
                64 => {
                    self.put_i32((screen + field::Results_visible) + i * 4, 1);
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    block_id = if {
                        let place = (screen + field::Results_timers) + i * 4;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        64
                    } else {
                        60
                    };
                }
                66 => {
                    self.loadTexture(
                        277,
                        data::resultPortraits,
                        self.i32(
                            (data::rankingPortraits
                                + self.getPlayerCharacter(self.i32(data::localPlayerSlot)) * 16)
                                + field::TextureEntry_offset,
                        ),
                        self.i32(
                            (data::rankingPortraits
                                + self.getPlayerCharacter(self.i32(data::localPlayerSlot)) * 16)
                                + field::TextureEntry_size,
                        ),
                        0,
                        screen + field::Results_loaded,
                    );
                    block_id = 275;
                    continue 'jump;
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    self.put_i32(screen + field::Results_loaded, 0);
                    block_id = 66;
                    continue 'jump;
                }
                68 => {
                    block_id = 284;
                    continue 'jump;
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    self.recordStoryClear();
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    self.put_i32(
                        screen + field::Results_timeRow,
                        self.updateMissionRecord(screen, index, 1),
                    );
                    block_id = 287;
                    continue 'jump;
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    self.put_i32(
                        screen + field::Results_scoreRow,
                        self.updateMissionRecord(screen, index, 0),
                    );
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    self.drawScoreDetail(screen + field::Results_breakdown);
                    block_id = 17;
                    continue 'jump;
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = 19;
                    continue 'jump;
                    block_id = 72;
                    continue 'jump;
                }
                74 => {
                    block_id = if !(self.i32(screen + field::Results_detail) != 0) {
                        73
                    } else {
                        72
                    };
                }
                75 => {
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    block_id = 17;
                    continue 'jump;
                    block_id = 75;
                    continue 'jump;
                }
                77 => {
                    block_id = if !(self.i32(screen + field::Results_showScore) != 0) {
                        76
                    } else {
                        75
                    };
                }
                78 => {
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    block_id = 21;
                    continue 'jump;
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    block_id = if self.i32(screen + field::Results_showBackground) != 0 {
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
                    self.freeTextureGroup(data::resultTextures);
                    self.freeTexture(277);
                    self.put_i32(
                        self.i32(screen + field::Results_next),
                        self.i32(screen + field::Results_destination),
                    );
                    self.endTask(task);
                    return;
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 82;
                    continue 'jump;
                }
                84 => {
                    self.put_i32(screen + field::Results_step, 999);
                    block_id = 83;
                    continue 'jump;
                }
                85 => block_id = if self.fadeFinished() != 0 { 84 } else { 83 },
                86 => {
                    block_id = 85;
                    continue 'jump;
                }
                87 => {
                    self.requestFade(5, 0x40000000);
                    self.stopMusic(1);
                    self.put_i32(screen + field::Results_step, 903);
                    block_id = 81;
                    continue 'jump;
                    block_id = 86;
                    continue 'jump;
                }
                88 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 87;
                    continue 'jump;
                }
                89 => {
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    block_id = if self.i32(screen + field::Results_saved) != 0 {
                        89
                    } else {
                        88
                    };
                }
                91 => {
                    block_id = 90;
                    continue 'jump;
                }
                92 => {
                    self.startSaveTask(2, 0, screen + field::Results_saved);
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 91;
                    continue 'jump;
                }
                93 => {
                    self.put_i32(screen + field::Results_destination, 10);
                    self.put_i32(screen + field::Results_step, 999);
                    block_id = 81;
                    continue 'jump;
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    block_id = if self.i32(screen + field::Results_narrationDone) == 1 {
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
                    {
                        let place = screen + field::Results_step;
                        self.put_i32(place, self.i32(place) + 2);
                    };
                    block_id = 81;
                    continue 'jump;
                    block_id = 97;
                    continue 'jump;
                }
                99 => {
                    block_id = 23;
                    continue 'jump;
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    block_id = if ((self.u32(data::missionRules) & 1) != 0)
                        || ((self.u32(data::missionRules) & 16) != 0)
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
                    block_id = 81;
                    continue 'jump;
                    block_id = 101;
                    continue 'jump;
                }
                103 => {
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 102;
                    continue 'jump;
                }
                104 => {
                    block_id = if self.i32(screen + field::Results_stageReady) != 0 {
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
                    block_id = 81;
                    continue 'jump;
                    block_id = 105;
                    continue 'jump;
                }
                107 => {
                    self.put_i32(screen + field::Results_showBackground, 0);
                    self.put_i32(screen + field::Results_showScore, 0);
                    self.put_i32(screen + field::Results_showHelp, 0);
                    self.put_i32(screen + field::Results_showRewards, 0);
                    self.put_i32(screen + field::Results_showExit, 0);
                    self.put_i32(screen + field::Results_stageReady, 0);
                    self.loadMissionStage(
                        screen + field::Results_stageReady,
                        self.i32(screen + field::Results_nextMission),
                    );
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 106;
                    continue 'jump;
                }
                108 => block_id = if self.fadeFinished() != 0 { 107 } else { 106 },
                109 => {
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 109;
                    continue 'jump;
                }
                111 => {
                    self.stopMusic(1);
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 110;
                    continue 'jump;
                }
                112 => {
                    block_id = if self.i32(screen + field::Results_saved) != 0 {
                        111
                    } else {
                        110
                    };
                }
                113 => {
                    block_id = 112;
                    continue 'jump;
                }
                114 => {
                    self.startSaveTask(2, 0, screen + field::Results_saved);
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 113;
                    continue 'jump;
                }
                115 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 114;
                    continue 'jump;
                }
                116 => {
                    self.put_i32(screen + field::Results_nextMission, 0);
                    self.put_i32(screen + field::Results_destination, 2);
                    self.put_i32(screen + field::Results_step, 900);
                    block_id = 115;
                    continue 'jump;
                }
                117 => {
                    self.put_i32(screen + field::Results_panel, 6);
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 115;
                    continue 'jump;
                }
                118 => {
                    block_id = if (self.i32(screen + field::Results_nextMission) % 8) == 0 {
                        116
                    } else {
                        117
                    };
                }
                119 => {
                    self.put_i32(screen + field::Results_nextMission, index + 1);
                    block_id = 118;
                    continue 'jump;
                }
                120 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    self.put_i32(screen + field::Results_step, 500);
                    block_id = 120;
                    continue 'jump;
                }
                122 => block_id = if self.fadeFinished() != 0 { 121 } else { 120 },
                123 => {
                    block_id = 122;
                    continue 'jump;
                }
                124 => {
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 81;
                    continue 'jump;
                    block_id = 123;
                    continue 'jump;
                }
                125 => {
                    self.put_i32(screen + field::Results_panel, -1);
                    block_id = 124;
                    continue 'jump;
                }
                126 => {
                    block_id = 125;
                    continue 'jump;
                }
                127 => {
                    block_id = 27;
                    continue 'jump;
                    block_id = 126;
                    continue 'jump;
                }
                128 => {
                    block_id = 25;
                    continue 'jump;
                    block_id = 126;
                    continue 'jump;
                }
                129 => {
                    self.put_i32(screen + field::Results_showBackground, 1);
                    self.put_i32(screen + field::Results_showScore, 1);
                    self.put_i32(screen + field::Results_showHelp, 0);
                    block_id = 126;
                    continue 'jump;
                }
                130 => {
                    block_id = if self.i32(screen + field::Results_panel) == 4 {
                        129
                    } else {
                        126
                    };
                }
                131 => {
                    block_id = if self.i32(screen + field::Results_panel) == 5 {
                        128
                    } else {
                        130
                    };
                }
                132 => {
                    block_id = if self.i32(screen + field::Results_panel) == 2 {
                        127
                    } else {
                        131
                    };
                }
                133 => {
                    self.requestFade(5, 0x20000000);
                    block_id = 132;
                    continue 'jump;
                }
                134 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 133;
                    continue 'jump;
                }
                135 => {
                    self.put_i32(screen + field::Results_step, 601);
                    block_id = 134;
                    continue 'jump;
                }
                136 => {
                    block_id = if self.i32(screen + field::Results_panelStatus) == 3 {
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
                    block_id = 33;
                    continue 'jump;
                    block_id = 137;
                    continue 'jump;
                }
                139 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 137;
                    continue 'jump;
                }
                140 => {
                    block_id = 31;
                    continue 'jump;
                    block_id = 137;
                    continue 'jump;
                }
                141 => {
                    block_id = 29;
                    continue 'jump;
                    block_id = 137;
                    continue 'jump;
                }
                142 => {
                    block_id = 137;
                    continue 'jump;
                }
                143 => {
                    self.put_i32(screen + field::Results_step, 501);
                    block_id = 142;
                    continue 'jump;
                }
                144 => {
                    self.put_i32(screen + field::Results_step, 600);
                    block_id = 142;
                    continue 'jump;
                }
                145 => {
                    block_id = if self.i32(screen + field::Results_panel) == 2 {
                        143
                    } else {
                        144
                    };
                }
                146 => {
                    self.put_i32(
                        screen + field::Results_panel,
                        self.i32(screen + field::Results_panelStatus) - 6,
                    );
                    block_id = 145;
                    continue 'jump;
                }
                147 => {
                    block_id = if self.i32(screen + field::Results_panelStatus) >= 6 {
                        146
                    } else {
                        137
                    };
                }
                148 => {
                    block_id = if self.i32(screen + field::Results_panelStatus) == 5 {
                        141
                    } else {
                        147
                    };
                }
                149 => {
                    block_id = if self.i32(screen + field::Results_panelStatus) == 4 {
                        140
                    } else {
                        148
                    };
                }
                150 => {
                    block_id = if self.i32(screen + field::Results_panelStatus) == 2 {
                        139
                    } else {
                        149
                    };
                }
                151 => {
                    block_id = if self.i32(screen + field::Results_panelStatus) == 1 {
                        138
                    } else {
                        150
                    };
                }
                152 => {
                    block_id = 151;
                    continue 'jump;
                }
                153 => {
                    self.put_i32(
                        screen + field::Results_panelStatus,
                        self.updateResultExit(
                            self.i32(screen + field::Results_detail),
                            screen + field::Results_destination,
                            screen + field::Results_exit,
                        ),
                    );
                    block_id = 152;
                    continue 'jump;
                    block_id = 152;
                    continue 'jump;
                }
                154 => {
                    self.put_i32(
                        screen + field::Results_panelStatus,
                        self.updateResultHelp(screen + field::Results_help),
                    );
                    block_id = 152;
                    continue 'jump;
                    block_id = 153;
                    continue 'jump;
                }
                155 => {
                    self.put_i32(
                        screen + field::Results_panelStatus,
                        self.updateRewardPanel(
                            screen + field::Results_destination,
                            screen + field::Results_reward,
                        ),
                    );
                    block_id = 152;
                    continue 'jump;
                    block_id = 154;
                    continue 'jump;
                }
                156 => {
                    block_id = 152;
                    continue 'jump;
                    block_id = 155;
                    continue 'jump;
                }
                157 => {
                    self.put_i32(screen + field::Results_panelStatus, 3);
                    block_id = 156;
                    continue 'jump;
                }
                158 => {
                    block_id = if self.i32(screen + field::Results_rankingDone) != 0 {
                        157
                    } else {
                        156
                    };
                }
                159 => {
                    self.put_i32(screen + field::Results_panelStatus, 2);
                    block_id = 158;
                    continue 'jump;
                }
                160 => {
                    self.put_i32(
                        screen + field::Results_panelStatus,
                        self.closeScoreDetail(
                            screen + field::Results_breakdown,
                            screen + field::Results_detail,
                        ),
                    );
                    block_id = 152;
                    continue 'jump;
                    block_id = 159;
                    continue 'jump;
                }
                161 => {
                    self.put_i32(
                        screen + field::Results_panelStatus,
                        self.openScoreDetail(
                            screen + field::Results_breakdown,
                            screen + field::Results_detail,
                        ),
                    );
                    block_id = 152;
                    continue 'jump;
                    block_id = 160;
                    continue 'jump;
                }
                162 => {
                    block_id = match self.i32(screen + field::Results_panel) {
                        5 => 153,
                        4 => 154,
                        3 => 155,
                        2 => 159,
                        1 => 160,
                        0 => 161,
                        _ => 152,
                    };
                }
                163 => {
                    block_id = 162;
                    continue 'jump;
                }
                164 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 163;
                    continue 'jump;
                }
                165 => {
                    self.put_i32(screen + field::Results_step, 600);
                    block_id = 164;
                    continue 'jump;
                }
                166 => {
                    block_id = 165;
                    continue 'jump;
                }
                167 => {
                    block_id = 39;
                    continue 'jump;
                    block_id = 166;
                    continue 'jump;
                }
                168 => {
                    block_id = 37;
                    continue 'jump;
                    block_id = 166;
                    continue 'jump;
                }
                169 => {
                    block_id = 35;
                    continue 'jump;
                    block_id = 166;
                    continue 'jump;
                }
                170 => {
                    self.put_i32(screen + field::Results_showScore, 0);
                    self.put_i32(screen + field::Results_showExit, 1);
                    block_id = 166;
                    continue 'jump;
                }
                171 => {
                    block_id = if self.i32(screen + field::Results_panel) == 5 {
                        170
                    } else {
                        166
                    };
                }
                172 => {
                    block_id = if self.i32(screen + field::Results_panel) == 3 {
                        169
                    } else {
                        171
                    };
                }
                173 => {
                    block_id = if self.i32(screen + field::Results_panel) == 4 {
                        168
                    } else {
                        172
                    };
                }
                174 => {
                    block_id = if self.i32(screen + field::Results_panel) == 2 {
                        167
                    } else {
                        173
                    };
                }
                175 => {
                    block_id = 174;
                    continue 'jump;
                }
                176 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 175;
                    continue 'jump;
                }
                177 => {
                    block_id = if !(self.fadeFinished() != 0) {
                        176
                    } else {
                        175
                    }
                }
                178 => {
                    block_id = 177;
                    continue 'jump;
                }
                179 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 81;
                    continue 'jump;
                    block_id = 178;
                    continue 'jump;
                }
                180 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 179;
                    continue 'jump;
                }
                181 => {
                    block_id = 180;
                    continue 'jump;
                }
                182 => {
                    block_id = 181;
                    continue 'jump;
                }
                183 => {
                    block_id = 59;
                    continue 'jump;
                    block_id = 182;
                    continue 'jump;
                }
                184 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 182;
                    continue 'jump;
                }
                185 => {
                    self.showResultHelp(screen);
                    block_id = 182;
                    continue 'jump;
                }
                186 => {
                    block_id = if (self.u32(data::buttonsPressed) & 1) != 0 {
                        185
                    } else {
                        182
                    };
                }
                187 => {
                    block_id = if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        184
                    } else {
                        186
                    };
                }
                188 => {
                    block_id = if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        183
                    } else {
                        187
                    };
                }
                189 => {
                    block_id = 188;
                    continue 'jump;
                }
                190 => {
                    block_id = 181;
                    continue 'jump;
                }
                191 => {
                    block_id = 55;
                    continue 'jump;
                    block_id = 190;
                    continue 'jump;
                }
                192 => {
                    block_id = 53;
                    continue 'jump;
                    block_id = 190;
                    continue 'jump;
                }
                193 => {
                    block_id = 51;
                    continue 'jump;
                    block_id = 190;
                    continue 'jump;
                }
                194 => {
                    self.showResultHelp(screen);
                    block_id = 190;
                    continue 'jump;
                }
                195 => {
                    block_id = if (self.u32(data::buttonsPressed) & 1) != 0 {
                        194
                    } else {
                        190
                    };
                }
                196 => {
                    block_id = if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        193
                    } else {
                        195
                    };
                }
                197 => {
                    block_id = if (self.u32(data::buttonsPressed) & 4096) != 0 {
                        192
                    } else {
                        196
                    };
                }
                198 => {
                    block_id = if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        191
                    } else {
                        197
                    };
                }
                199 => {
                    block_id = 198;
                    continue 'jump;
                }
                200 => {
                    block_id = if (self.u32(data::missionRules) & 16) != 0 {
                        189
                    } else {
                        199
                    };
                }
                201 => {
                    block_id = 200;
                    continue 'jump;
                }
                202 => {
                    block_id = 180;
                    continue 'jump;
                }
                203 => {
                    block_id = 202;
                    continue 'jump;
                }
                204 => {
                    block_id = 49;
                    continue 'jump;
                    block_id = 203;
                    continue 'jump;
                }
                205 => {
                    block_id = 47;
                    continue 'jump;
                    block_id = 203;
                    continue 'jump;
                }
                206 => {
                    self.showResultHelp(screen);
                    block_id = 203;
                    continue 'jump;
                }
                207 => {
                    block_id = if (self.u32(data::buttonsPressed) & 1) != 0 {
                        206
                    } else {
                        203
                    };
                }
                208 => {
                    block_id = if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        205
                    } else {
                        207
                    };
                }
                209 => {
                    block_id = if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        204
                    } else {
                        208
                    };
                }
                210 => {
                    block_id = 209;
                    continue 'jump;
                }
                211 => {
                    block_id = 202;
                    continue 'jump;
                }
                212 => {
                    block_id = 45;
                    continue 'jump;
                    block_id = 211;
                    continue 'jump;
                }
                213 => {
                    block_id = 43;
                    continue 'jump;
                    block_id = 211;
                    continue 'jump;
                }
                214 => {
                    block_id = 41;
                    continue 'jump;
                    block_id = 211;
                    continue 'jump;
                }
                215 => {
                    self.showResultHelp(screen);
                    block_id = 211;
                    continue 'jump;
                }
                216 => {
                    block_id = if (self.u32(data::buttonsPressed) & 1) != 0 {
                        215
                    } else {
                        211
                    };
                }
                217 => {
                    block_id = if (self.u32(data::buttonsPressed) & 4096) != 0 {
                        214
                    } else {
                        216
                    };
                }
                218 => {
                    block_id = if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        213
                    } else {
                        217
                    };
                }
                219 => {
                    block_id = if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        212
                    } else {
                        218
                    };
                }
                220 => {
                    block_id = 219;
                    continue 'jump;
                }
                221 => {
                    block_id = if (self.u32(data::missionRules) & 16) != 0 {
                        210
                    } else {
                        220
                    };
                }
                222 => {
                    block_id = 221;
                    continue 'jump;
                }
                223 => {
                    block_id = if !(self.i32(screen + field::Results_detail) != 0) {
                        201
                    } else {
                        222
                    };
                }
                224 => {
                    block_id = 223;
                    continue 'jump;
                }
                225 => {
                    self.put_i32(screen + field::Results_step, 500);
                    block_id = 81;
                    continue 'jump;
                    block_id = 224;
                    continue 'jump;
                }
                226 => {
                    self.put_i32(screen + field::Results_step, 403);
                    block_id = 81;
                    continue 'jump;
                    block_id = 225;
                    continue 'jump;
                }
                227 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 226;
                    continue 'jump;
                }
                228 => {
                    self.put_i32(screen + field::Results_step, 402);
                    block_id = 227;
                    continue 'jump;
                }
                229 => block_id = if count == 8 { 228 } else { 227 },
                230 => {
                    block_id = 229;
                    continue 'jump;
                }
                231 => block_id = if i < 8 { 238 } else { 230 },
                232 => {
                    i = i.wrapping_add(1);
                    block_id = 231;
                    continue 'jump;
                }
                233 => {
                    block_id = 232;
                    continue 'jump;
                }
                234 => {
                    block_id = 232;
                    continue 'jump;
                    block_id = 233;
                    continue 'jump;
                }
                235 => {
                    count = count.wrapping_add(1);
                    block_id = 234;
                    continue 'jump;
                }
                236 => {
                    block_id = 65;
                    continue 'jump;
                    block_id = 235;
                    continue 'jump;
                }
                237 => {
                    block_id = if !(self.i32((screen + field::Results_visible) + i * 4) != 0) {
                        236
                    } else {
                        235
                    };
                }
                238 => {
                    block_id = 237;
                    continue 'jump;
                }
                239 => {
                    i = 0;
                    block_id = 231;
                    continue 'jump;
                }
                240 => {
                    count = 0;
                    block_id = 239;
                    continue 'jump;
                }
                241 => {
                    self.put_i32(screen + field::Results_step, 401);
                    block_id = 81;
                    continue 'jump;
                    block_id = 240;
                    continue 'jump;
                }
                242 => block_id = if i < 8 { 244 } else { 241 },
                243 => {
                    i = i.wrapping_add(1);
                    block_id = 242;
                    continue 'jump;
                }
                244 => {
                    self.put_i32(
                        (screen + field::Results_timers) + i * 4,
                        self.i32((data::resultCues + i * 8) + field::Local_delay),
                    );
                    self.put_i32(
                        (screen + field::Results_sounds) + i * 4,
                        self.i32((data::resultCues + i * 8) + field::Local_sound),
                    );
                    block_id = 243;
                    continue 'jump;
                }
                245 => {
                    i = 0;
                    block_id = 242;
                    continue 'jump;
                }
                246 => {
                    block_id = 245;
                    continue 'jump;
                }
                247 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 246;
                    continue 'jump;
                }
                248 => {
                    self.put_i32(screen + field::Results_step, 400);
                    block_id = 247;
                    continue 'jump;
                }
                249 => {
                    block_id = if {
                        let place = screen + field::Results_delay;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        248
                    } else {
                        247
                    };
                }
                250 => {
                    block_id = 249;
                    continue 'jump;
                }
                251 => {
                    self.put_i32(screen + field::Results_shade, 1);
                    self.put_i32(screen + field::Results_showScore, 1);
                    self.put_i32(screen + field::Results_delay, 30);
                    self.put_i32(screen + field::Results_step, 303);
                    block_id = 81;
                    continue 'jump;
                    block_id = 250;
                    continue 'jump;
                }
                252 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 251;
                    continue 'jump;
                }
                253 => {
                    self.put_i32(screen + field::Results_delay, 0);
                    self.put_i32(screen + field::Results_step, 302);
                    block_id = 252;
                    continue 'jump;
                }
                254 => {
                    self.put_i32(screen + field::Results_step, 302);
                    block_id = 252;
                    continue 'jump;
                }
                255 => {
                    block_id = if {
                        let place = screen + field::Results_delay;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        254
                    } else {
                        252
                    };
                }
                256 => {
                    block_id = if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        253
                    } else {
                        255
                    };
                }
                257 => {
                    block_id = 256;
                    continue 'jump;
                }
                258 => {
                    self.put_i32(screen + field::Results_delay, 126);
                    self.put_i32(screen + field::Results_animate, 1);
                    self.put_i32(screen + field::Results_step, 301);
                    block_id = 81;
                    continue 'jump;
                    block_id = 257;
                    continue 'jump;
                }
                259 => {
                    self.put_i32(screen + field::Results_step, 300);
                    block_id = 81;
                    continue 'jump;
                    block_id = 258;
                    continue 'jump;
                }
                260 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 259;
                    continue 'jump;
                }
                261 => {
                    self.put_i32(screen + field::Results_step, 200);
                    block_id = 260;
                    continue 'jump;
                }
                262 => block_id = if self.fadeFinished() != 0 { 261 } else { 260 },
                263 => {
                    block_id = 262;
                    continue 'jump;
                }
                264 => {
                    self.startMusic(data::resultTrack, 1);
                    self.requestFade(5, 0x20000000);
                    self.put_i32(screen + field::Results_showBackground, 1);
                    self.put_i32(screen + field::Results_showScore, 0);
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 81;
                    continue 'jump;
                    block_id = 263;
                    continue 'jump;
                }
                265 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 264;
                    continue 'jump;
                }
                266 => {
                    self.put_i32(screen + field::Results_panel, -1);
                    self.put_i32(screen + field::Results_step, 100);
                    block_id = 265;
                    continue 'jump;
                }
                267 => {
                    block_id = if self.i32(screen + field::Results_rankingDone) != 0 {
                        266
                    } else {
                        265
                    };
                }
                268 => {
                    block_id = 267;
                    continue 'jump;
                }
                269 => {
                    self.put_i32(screen + field::Results_rankingDone, 0);
                    self.startRanking(
                        screen + field::Results_rankingDone,
                        index,
                        self.i32(screen + field::Results_scoreRow),
                        self.i32(screen + field::Results_timeRow),
                        0,
                    );
                    self.put_i32(screen + field::Results_step, 51);
                    block_id = 81;
                    continue 'jump;
                    block_id = 268;
                    continue 'jump;
                }
                270 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 269;
                    continue 'jump;
                }
                271 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.startMusic(data::resultTrack, 1);
                    self.put_i32(screen + field::Results_panel, -1);
                    self.put_i32(screen + field::Results_step, 100);
                    self.put_i32(screen + field::Results_showBackground, 1);
                    self.put_i32(screen + field::Results_showScore, 1);
                    block_id = 270;
                    continue 'jump;
                }
                272 => {
                    block_id = if self.i32(screen + field::Results_loaded) != 0 {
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
                    block_id = 81;
                    continue 'jump;
                    block_id = 273;
                    continue 'jump;
                }
                275 => {
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 274;
                    continue 'jump;
                }
                276 => {
                    block_id = 275;
                    continue 'jump;
                }
                277 => {
                    block_id = 67;
                    continue 'jump;
                    block_id = 276;
                    continue 'jump;
                }
                278 => {
                    block_id = if ((self.i32(screen + field::Results_rank) == 1)
                        || (self.i32(screen + field::Results_rank) == 2))
                        || (self.i32(screen + field::Results_rank) == 3)
                    {
                        277
                    } else {
                        276
                    };
                }
                279 => {
                    block_id = 278;
                    continue 'jump;
                }
                280 => {
                    block_id = 81;
                    continue 'jump;
                    block_id = 279;
                    continue 'jump;
                }
                281 => {
                    block_id = if !(self.i32(screen + field::Results_loaded) != 0) {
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
                    block_id = 81;
                    continue 'jump;
                    block_id = 282;
                    continue 'jump;
                }
                284 => {
                    self.put_i32(
                        screen + field::Results_step,
                        self.i32(screen + field::Results_step).wrapping_add(1),
                    );
                    block_id = 283;
                    continue 'jump;
                }
                285 => {
                    block_id = 284;
                    continue 'jump;
                }
                286 => {
                    block_id = 69;
                    continue 'jump;
                    block_id = 285;
                    continue 'jump;
                }
                287 => {
                    block_id = if (self.u32(data::missionRules) & 1) != 0 {
                        286
                    } else {
                        285
                    };
                }
                288 => {
                    self.put_i32(screen + field::Results_scoreRow, -1);
                    self.put_i32(screen + field::Results_timeRow, -1);
                    block_id = 287;
                    continue 'jump;
                }
                289 => {
                    block_id = 71;
                    continue 'jump;
                    block_id = 288;
                    continue 'jump;
                }
                290 => {
                    block_id = if ((self.u32(data::missionRules) & 1) != 0)
                        || ((self.u32(data::missionRules) & 2) != 0)
                    {
                        289
                    } else {
                        288
                    };
                }
                291 => {
                    block_id = 290;
                    continue 'jump;
                }
                292 => {
                    block_id = 291;
                    continue 'jump;
                }
                293 => {
                    self.put_i32(
                        (screen + field::Results_reward) + field::RewardPanel_canContinue,
                        1,
                    );
                    block_id = 292;
                    continue 'jump;
                }
                294 => {
                    self.put_i32(
                        (screen + field::Results_reward) + field::RewardPanel_canContinue,
                        0,
                    );
                    block_id = 292;
                    continue 'jump;
                }
                295 => {
                    block_id = if (stage + 1) <= (progress - 1) {
                        293
                    } else {
                        294
                    }
                }
                296 => {
                    block_id = 295;
                    continue 'jump;
                }
                297 => {
                    progress =
                        self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32;
                    block_id = 296;
                    continue 'jump;
                    block_id = 296;
                    continue 'jump;
                }
                298 => {
                    progress =
                        self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32;
                    block_id = 296;
                    continue 'jump;
                    block_id = 297;
                    continue 'jump;
                }
                299 => {
                    progress =
                        self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32;
                    block_id = 296;
                    continue 'jump;
                    block_id = 298;
                    continue 'jump;
                }
                300 => {
                    progress =
                        self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32;
                    block_id = 296;
                    continue 'jump;
                    block_id = 299;
                    continue 'jump;
                }
                301 => {
                    progress =
                        self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32;
                    block_id = 296;
                    continue 'jump;
                    block_id = 300;
                    continue 'jump;
                }
                302 => {
                    block_id = match chapter {
                        4 => 297,
                        3 => 298,
                        2 => 299,
                        1 => 300,
                        0 => 301,
                        _ => 296,
                    };
                }
                303 => {
                    chapter = index / 8;
                    stage = index % 8;
                    block_id = 302;
                    continue 'jump;
                }
                304 => {
                    block_id = 291;
                    continue 'jump;
                }
                305 => {
                    self.put_i32(
                        (screen + field::Results_reward) + field::RewardPanel_canContinue,
                        0,
                    );
                    block_id = 304;
                    continue 'jump;
                }
                306 => {
                    self.put_i32(
                        (screen + field::Results_reward) + field::RewardPanel_canContinue,
                        1,
                    );
                    block_id = 304;
                    continue 'jump;
                }
                307 => block_id = if index > 47 { 305 } else { 306 },
                308 => {
                    block_id = 307;
                    continue 'jump;
                }
                309 => {
                    block_id = if (self.u32(data::missionRules) & 2) != 0 {
                        303
                    } else {
                        308
                    };
                }
                310 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i32(screen + field::Results_loaded, 0);
                    self.loadTextureGroup(
                        data::resultTextures,
                        data::resultArchive,
                        screen + field::Results_loaded,
                    );
                    self.put_i32(
                        screen + field::Results_rank,
                        self.getMissionRank(self.i32(data::localPlayerSlot), 1),
                    );
                    self.put_i32(
                        screen + field::Results_variant,
                        self.profileVariant(
                            self.getPlayerCharacter(self.i32(data::localPlayerSlot)),
                        ) - 2,
                    );
                    self.put_i32(
                        screen + field::Results_score,
                        data::missionScores + self.i32(data::localPlayerSlot) * 80,
                    );
                    self.put_i32(screen + field::Results_rankingDone, 0);
                    self.put_i32(
                        (screen + field::Results_breakdown) + field::ScoreDetail_rank,
                        self.i32(screen + field::Results_rank),
                    );
                    self.put_i32(
                        (screen + field::Results_breakdown) + field::ScoreDetail_variant,
                        self.i32(screen + field::Results_variant),
                    );
                    self.put_i32(
                        (screen + field::Results_breakdown) + field::ScoreDetail_score,
                        self.i32(screen + field::Results_score),
                    );
                    block_id = 309;
                    continue 'jump;
                }
                311 => {
                    block_id = match self.i32(screen + field::Results_step) {
                        999 => 82,
                        903 => 86,
                        902 => 87,
                        901 => 91,
                        900 => 92,
                        707 => 93,
                        706 => 97,
                        705 => 101,
                        704 => 105,
                        703 => 109,
                        702 => 113,
                        701 => 114,
                        700 => 119,
                        602 => 123,
                        601 => 133,
                        600 => 163,
                        502 => 178,
                        501 => 179,
                        500 => 224,
                        403 => 225,
                        402 => 226,
                        401 => 240,
                        400 => 246,
                        303 => 250,
                        302 => 251,
                        301 => 257,
                        300 => 258,
                        200 => 259,
                        101 => 263,
                        100 => 264,
                        51 => 268,
                        50 => 269,
                        2 => 273,
                        1 => 282,
                        0 => 310,
                        _ => 81,
                    };
                }
                312 => {
                    screen = task;
                    index = self.i8(data::currentStage + field::MissionStage_storyMission) as i32;
                    progress = 0;
                    block_id = 311;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
}
