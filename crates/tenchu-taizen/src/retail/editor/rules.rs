use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateRuleSetup(&self, menu: i32) -> i32 {
        let stage: i32 = data::currentStage;
        let profile: i32 = data::profileData;
        let mut vertical: i32 = 0;
        let mut horizontal: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            vertical = vertical.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            vertical = vertical.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            horizontal = horizontal.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            horizontal = horizontal.wrapping_add(1);
        }
        if self.i32(menu + field::RuleSetup_editing) != 0 {
            if self.updateKeyboard() != 0 {
                self.put_i32(menu + field::RuleSetup_editing, 0);
            }
            return 2;
        }
        'cases1: {
            match self.i32(menu + field::RuleSetup_step) {
                0 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        match self.i32(menu + field::RuleSetup_selection) {
                            0 | 1 | 2 => {}
                            3 => {
                                self.put_i32(
                                    menu + field::RuleSetup_savedValue,
                                    self.i8(stage + field::MissionStage_gameMode) as i32,
                                );
                            }
                            4 => {
                                self.put_i32(
                                    menu + field::RuleSetup_savedValue,
                                    self.i8(stage + field::MissionStage_mapMode) as i32,
                                );
                            }
                            5 => {
                                self.put_i32(
                                    menu + field::RuleSetup_savedValue,
                                    self.i8(stage + field::MissionStage_missionType) as i32,
                                );
                            }
                            6 => {
                                self.put_i32(
                                    menu + field::RuleSetup_savedValue,
                                    self.i8(stage + field::MissionStage_character) as i32,
                                );
                            }
                            7 => {
                                self.put_i32(
                                    menu + field::RuleSetup_savedValue,
                                    self.i8(stage + field::MissionStage_timedMission) as i32,
                                );
                            }
                            8 => {
                                self.put_i32(
                                    menu + field::RuleSetup_savedValue,
                                    self.i8(stage + field::MissionStage_avoidDetection) as i32,
                                );
                            }
                            _ => {}
                        }
                        if ((self.i8(stage + field::MissionStage_mapReady) as i32) != 1)
                            || (((self.i32(menu + field::RuleSetup_selection) != 3)
                                && (self.i32(menu + field::RuleSetup_selection) != 4))
                                && (self.i32(menu + field::RuleSetup_selection) != 5))
                        {
                            self.put_i32(
                                menu + field::RuleSetup_step,
                                self.i32(menu + field::RuleSetup_selection) + 1,
                            );
                            self.playSound(22, 4095, 4095);
                        } else {
                            self.playSound(27, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                        return 1;
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.put_i32(menu + field::RuleSetup_step, 10);
                        self.playSound(85, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8) != 0 {
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                        return 3;
                    } else if vertical != 0 {
                        self.put_i32(
                            menu + field::RuleSetup_selection,
                            if (self.i32(menu + field::RuleSetup_selection) + vertical) < 0 {
                                0
                            } else if (self.i32(menu + field::RuleSetup_selection) + vertical) > 8 {
                                8
                            } else {
                                self.i32(menu + field::RuleSetup_selection) + vertical
                            },
                        );
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    } else if horizontal != 0 {
                        match self.i32(menu + field::RuleSetup_selection) {
                            3 => {
                                self.put_i32(menu + field::RuleSetup_selection, 6);
                            }
                            4 => {
                                self.put_i32(menu + field::RuleSetup_selection, 7);
                            }
                            5 => {
                                self.put_i32(menu + field::RuleSetup_selection, 8);
                            }
                            6 => {
                                self.put_i32(menu + field::RuleSetup_selection, 3);
                            }
                            7 => {
                                self.put_i32(menu + field::RuleSetup_selection, 4);
                            }
                            8 => {
                                self.put_i32(menu + field::RuleSetup_selection, 5);
                            }
                            _ => {}
                        }
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                }
                1 => {
                    self.startKeyboard(
                        stage + field::MissionStage_title,
                        stage + field::MissionStage_titleLength,
                        12,
                        2,
                    );
                    self.put_i32(menu + field::RuleSetup_editing, 1);
                    self.put_i32(menu + field::RuleSetup_step, 0);
                }
                2 => {
                    self.startKeyboard(
                        stage + field::MissionStage_author,
                        stage + field::MissionStage_authorLength,
                        12,
                        3,
                    );
                    self.put_i32(menu + field::RuleSetup_editing, 1);
                    self.put_i32(menu + field::RuleSetup_step, 0);
                }
                3 => {
                    self.startKeyboard(
                        stage + field::MissionStage_editPassword,
                        stage + field::MissionStage_editPasswordLength,
                        12,
                        4,
                    );
                    self.put_i32(menu + field::RuleSetup_editing, 1);
                    self.put_i32(menu + field::RuleSetup_step, 0);
                }
                4 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if !(self.i8(stage + field::MissionStage_gameMode) != 0) {
                            self.put_i32(menu + field::RuleSetup_step, 0);
                            self.playSound(22, 4095, 4095);
                        } else if ((((self.i8(stage + field::MissionStage_missionType) as i32)
                            == 3)
                            || ((self.i8(stage + field::MissionStage_missionType) as i32) == 4))
                            || ((self.i8(stage + field::MissionStage_missionType) as i32) == 5))
                            || ((self.i8(stage + field::MissionStage_missionType) as i32) == 7)
                        {
                            self.playSound(27, 4095, 4095);
                        } else {
                            self.put_i8(stage + field::MissionStage_timedMission, 1);
                            self.put_i32(
                                stage + field::MissionStage_timeLimit,
                                if self.i32(stage + field::MissionStage_timeLimit) < 0 {
                                    0
                                } else if self.i32(stage + field::MissionStage_timeLimit) > 0xd2f0 {
                                    0xd2f0
                                } else {
                                    self.i32(stage + field::MissionStage_timeLimit)
                                },
                            );
                            self.put_i8(stage + field::MissionStage_character, 0);
                            self.put_i32(menu + field::RuleSetup_step, 0);
                            self.playSound(22, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            stage + field::MissionStage_gameMode,
                            self.i32(menu + field::RuleSetup_savedValue) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if vertical != 0 {
                        self.put_i8(
                            stage + field::MissionStage_gameMode,
                            (if ((self.i8(stage + field::MissionStage_gameMode) as i32) + vertical)
                                < 0
                            {
                                0
                            } else if ((self.i8(stage + field::MissionStage_gameMode) as i32)
                                + vertical)
                                > 2
                            {
                                2
                            } else {
                                (self.i8(stage + field::MissionStage_gameMode) as i32) + vertical
                            }) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                }
                5 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if ((self.i8(stage + field::MissionStage_mapMode) as i32) == 10)
                            && !(self.i8((profile + field::SaveProfile_bonusClear) + 0) != 0)
                        {
                            self.playSound(27, 4095, 4095);
                        } else if ((self.i8(stage + field::MissionStage_mapMode) as i32) == 11)
                            && !(self.i8((profile + field::SaveProfile_bonusClear) + 0) != 0)
                        {
                            self.playSound(27, 4095, 4095);
                        } else if ((self.i8(stage + field::MissionStage_mapMode) as i32) == 12)
                            && !(self.i8((profile + field::SaveProfile_bonusClear) + 1) != 0)
                        {
                            self.playSound(27, 4095, 4095);
                        } else {
                            self.put_i32(menu + field::RuleSetup_step, 0);
                            self.playSound(22, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            stage + field::MissionStage_mapMode,
                            self.i32(menu + field::RuleSetup_savedValue) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (vertical != 0) || (horizontal != 0) {
                        self.put_i8(
                            stage + field::MissionStage_mapMode,
                            (if (((self.i8(stage + field::MissionStage_mapMode) as i32) + vertical)
                                + (horizontal * 7))
                                < 0
                            {
                                0
                            } else if (((self.i8(stage + field::MissionStage_mapMode) as i32)
                                + vertical)
                                + (horizontal * 7))
                                > 12
                            {
                                12
                            } else {
                                ((self.i8(stage + field::MissionStage_mapMode) as i32) + vertical)
                                    + (horizontal * 7)
                            }) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                }
                6 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if (((self.i8(stage + field::MissionStage_gameMode) as i32) == 1)
                            || ((self.i8(stage + field::MissionStage_gameMode) as i32) == 2))
                            && (((((self.i8(stage + field::MissionStage_missionType) as i32)
                                == 3)
                                || ((self.i8(stage + field::MissionStage_missionType) as i32)
                                    == 4))
                                || ((self.i8(stage + field::MissionStage_missionType) as i32)
                                    == 5))
                                || ((self.i8(stage + field::MissionStage_missionType) as i32) == 7))
                        {
                            self.playSound(27, 4095, 4095);
                        } else {
                            self.put_i32(menu + field::RuleSetup_step, 0);
                            self.playSound(22, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            stage + field::MissionStage_missionType,
                            self.i32(menu + field::RuleSetup_savedValue) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (vertical != 0) || (horizontal != 0) {
                        self.put_i8(
                            stage + field::MissionStage_missionType,
                            (if (((self.i8(stage + field::MissionStage_missionType) as i32)
                                + vertical)
                                + (horizontal * 4))
                                < 0
                            {
                                0
                            } else if (((self.i8(stage + field::MissionStage_missionType) as i32)
                                + vertical)
                                + (horizontal * 4))
                                > 7
                            {
                                7
                            } else {
                                ((self.i8(stage + field::MissionStage_missionType) as i32)
                                    + vertical)
                                    + (horizontal * 4)
                            }) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                }
                7 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if (self.i8(stage + field::MissionStage_character) as i32) > 0 {
                            if self.i8((profile + field::SaveProfile_locked)
                                + ((self.i8(stage + field::MissionStage_character) as i32) - 1) * 1)
                                != 0
                            {
                                self.playSound(27, 4095, 4095);
                                break 'cases1;
                            }
                            if ((self.i8(stage + field::MissionStage_gameMode) as i32) == 1)
                                || ((self.i8(stage + field::MissionStage_gameMode) as i32) == 2)
                            {
                                self.playSound(27, 4095, 4095);
                                break 'cases1;
                            }
                        }
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            stage + field::MissionStage_character,
                            self.i32(menu + field::RuleSetup_savedValue) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (vertical != 0) || (horizontal != 0) {
                        self.put_i8(
                            stage + field::MissionStage_character,
                            (if (((self.i8(stage + field::MissionStage_character) as i32)
                                + vertical)
                                + (horizontal * 8))
                                < 0
                            {
                                0
                            } else if (((self.i8(stage + field::MissionStage_character) as i32)
                                + vertical)
                                + (horizontal * 8))
                                > 33
                            {
                                33
                            } else {
                                ((self.i8(stage + field::MissionStage_character) as i32) + vertical)
                                    + (horizontal * 8)
                            }) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                }
                8 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            stage + field::MissionStage_timedMission,
                            self.i32(menu + field::RuleSetup_savedValue) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if vertical != 0 {
                        if ((self.i8(stage + field::MissionStage_gameMode) as i32) == 1)
                            || ((self.i8(stage + field::MissionStage_gameMode) as i32) == 2)
                        {
                            self.put_i8(
                                stage + field::MissionStage_timedMission,
                                (if ((self.i8(stage + field::MissionStage_timedMission) as i32)
                                    + vertical)
                                    < 1
                                {
                                    1
                                } else if ((self.i8(stage + field::MissionStage_timedMission)
                                    as i32)
                                    + vertical)
                                    > 1
                                {
                                    1
                                } else {
                                    (self.i8(stage + field::MissionStage_timedMission) as i32)
                                        + vertical
                                }) as i8,
                            );
                        } else {
                            self.put_i8(
                                stage + field::MissionStage_timedMission,
                                (if ((self.i8(stage + field::MissionStage_timedMission) as i32)
                                    + vertical)
                                    < 0
                                {
                                    1
                                } else if ((self.i8(stage + field::MissionStage_timedMission)
                                    as i32)
                                    + vertical)
                                    > 1
                                {
                                    0
                                } else {
                                    (self.i8(stage + field::MissionStage_timedMission) as i32)
                                        + vertical
                                }) as i8,
                            );
                        }
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    } else if (horizontal != 0)
                        && ((self.i8(stage + field::MissionStage_timedMission) as i32) == 1)
                    {
                        self.put_i32(
                            menu + field::RuleSetup_timeRepeats,
                            self.i32(menu + field::RuleSetup_timeRepeats)
                                .wrapping_add(1),
                        );
                        if self.i32(menu + field::RuleSetup_timeRepeats) > 10 {
                            self.put_i32(menu + field::RuleSetup_timeStep, 10);
                        } else {
                            self.put_i32(menu + field::RuleSetup_timeStep, 1);
                        }
                        self.put_i32(
                            stage + field::MissionStage_timeLimit,
                            if (self.i32(stage + field::MissionStage_timeLimit)
                                + ((horizontal * 900) * self.i32(menu + field::RuleSetup_timeStep)))
                                < 900
                            {
                                900
                            } else if (self.i32(stage + field::MissionStage_timeLimit)
                                + ((horizontal * 900) * self.i32(menu + field::RuleSetup_timeStep)))
                                > 0x1a5e0
                            {
                                0x1a5e0
                            } else {
                                self.i32(stage + field::MissionStage_timeLimit)
                                    + ((horizontal * 900)
                                        * self.i32(menu + field::RuleSetup_timeStep))
                            },
                        );
                        if ((self.i8(stage + field::MissionStage_gameMode) as i32) == 1)
                            || ((self.i8(stage + field::MissionStage_gameMode) as i32) == 2)
                        {
                            self.put_i32(
                                stage + field::MissionStage_timeLimit,
                                if self.i32(stage + field::MissionStage_timeLimit) < 0 {
                                    0
                                } else if self.i32(stage + field::MissionStage_timeLimit) > 0xd2f0 {
                                    0xd2f0
                                } else {
                                    self.i32(stage + field::MissionStage_timeLimit)
                                },
                            );
                        }
                        self.playSound(23, 4095, 4095);
                    } else if !(((self.u32(data::buttonsHeld) | self.u32(data::analogHeld))
                        & ((32 | 128) as u32))
                        != 0)
                    {
                        self.put_i32(menu + field::RuleSetup_timeRepeats, 0);
                    }
                }
                9 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            stage + field::MissionStage_avoidDetection,
                            self.i32(menu + field::RuleSetup_savedValue) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if vertical != 0 {
                        self.put_i8(
                            stage + field::MissionStage_avoidDetection,
                            (if ((self.i8(stage + field::MissionStage_avoidDetection) as i32)
                                + vertical)
                                < 0
                            {
                                1
                            } else if ((self.i8(stage + field::MissionStage_avoidDetection) as i32)
                                + vertical)
                                > 1
                            {
                                0
                            } else {
                                (self.i8(stage + field::MissionStage_avoidDetection) as i32)
                                    + vertical
                            }) as i8,
                        );
                        self.put_i32(menu + field::RuleSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                }
                10 => {
                    if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::RuleSetup_scroll, 0);
                        self.put_i32(menu + field::RuleSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 16) != 0
                    {
                        self.put_i32(
                            menu + field::RuleSetup_scroll,
                            if (self.i32(menu + field::RuleSetup_scroll) - 4) > 0 {
                                self.i32(menu + field::RuleSetup_scroll) - 4
                            } else {
                                0
                            },
                        );
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 64) != 0
                    {
                        self.put_i32(
                            menu + field::RuleSetup_scroll,
                            if (self.i32(menu + field::RuleSetup_scroll) + 4) < 16 {
                                self.i32(menu + field::RuleSetup_scroll) + 4
                            } else {
                                16
                            },
                        );
                    }
                }
                _ => {}
            }
        }
        0
    }
    pub(crate) fn drawRuleClock(
        &self,
        x: i32,
        y: i32,
        mut frames: i32,
        color: u32,
        shadow: u32,
        alpha: u32,
    ) {
        let mut minutes: i32 = 0;
        let mut secondTens: i32 = 0;
        let mut seconds: i32 = 0;
        let minuteTens: i32 = frames / 0x4650;
        frames = frames % 0x4650;
        minutes = frames / 1800;
        frames = frames % 1800;
        secondTens = frames / 300;
        frames = frames % 300;
        seconds = frames / 30;
        self.setDepthMode(0, 0);
        self.bindTexture(39);
        self.setBlendMode(1);
        self.drawSprite(
            (x + 1) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            (minuteTens * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | shadow,
        );
        self.drawSprite(
            (x + 9) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            (minutes * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | shadow,
        );
        self.drawSprite(
            (x + 17) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            160,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | shadow,
        );
        self.drawSprite(
            (x + 25) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            (secondTens * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | shadow,
        );
        self.drawSprite(
            (x + 33) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            (seconds * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | shadow,
        );
        self.drawSprite(
            x as i16,
            y as i16,
            0,
            16,
            16,
            (minuteTens * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | color,
        );
        self.drawSprite(
            (x + 8) as i16,
            y as i16,
            0,
            16,
            16,
            (minutes * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | color,
        );
        self.drawSprite(
            (x + 16) as i16,
            y as i16,
            0,
            16,
            16,
            160,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | color,
        );
        self.drawSprite(
            (x + 24) as i16,
            y as i16,
            0,
            16,
            16,
            (secondTens * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | color,
        );
        self.drawSprite(
            (x + 32) as i16,
            y as i16,
            0,
            16,
            16,
            (seconds * 16) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | color,
        );
    }
    pub(crate) fn drawRuleSetup(&self, menu: i32) {
        let locals = self.locals(96);
        let mut stage: i32 = 0;
        let mut profile: i32 = 0;
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let left = locals.at(0);
        let top = locals.at(48);
        let mut cursorX: i32 = 0;
        let mut cursorY: i32 = 0;
        let mut cursorX2: i32 = 0;
        let mut cursorY2: i32 = 0;
        let mut cursorX3: i32 = 0;
        let mut cursorY3: i32 = 0;
        let mut cursorX4: i32 = 0;
        let mut cursorY4: i32 = 0;
        let mut cursorX5: i32 = 0;
        let mut cursorY5: i32 = 0;
        let mut cursorX6: i32 = 0;
        let mut cursorY6: i32 = 0;
        let mut cursorX7: i32 = 0;
        let mut cursorY7: i32 = 0;
        stage = data::currentStage;
        profile = data::profileData;
        self.memset(left, 0, 36);
        self.put_i32(left + 0, 80);
        self.put_i32(left + 4, 80);
        self.put_i32(left + 8, 80);
        self.put_i32(left + 12, 80);
        self.put_i32(left + 16, 80);
        self.put_i32(left + 20, 80);
        self.put_i32(left + 24, 280);
        self.put_i32(left + 28, 280);
        self.put_i32(left + 32, 280);
        self.memset(top, 0, 36);
        self.put_i32(top + 0, 44);
        self.put_i32(top + 4, 76);
        self.put_i32(top + 8, 108);
        self.put_i32(top + 12, 140);
        self.put_i32(top + 16, 172);
        self.put_i32(top + 20, 204);
        self.put_i32(top + 24, 140);
        self.put_i32(top + 28, 172);
        self.put_i32(top + 32, 204);
        self.put_f32(
            data::ruleArrow,
            if (self.f32(data::ruleArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::ruleArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::ruleArrow) + 0.25f32
            },
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(36);
        match self.i32(menu + field::RuleSetup_step) {
            0 => {
                self.drawSetupControls(1, 1, 1, 1, 1, 1, 1, 1);
            }
            1 => {
                self.drawSetupControls(1, 1, 1, 1, 1, 1, 1, 1);
            }
            2 => {
                self.drawSetupControls(1, 1, 1, 1, 1, 1, 1, 1);
            }
            3 => {
                self.drawSetupControls(1, 1, 1, 1, 1, 1, 1, 1);
            }
            4 => {
                self.drawSetupControls(1, 1, 1, 1, 0, 0, 0, 0);
            }
            5 => {
                self.drawSetupControls(1, 1, 1, 1, 0, 0, 0, 0);
            }
            6 => {
                self.drawSetupControls(1, 1, 1, 1, 0, 0, 0, 0);
            }
            7 => {
                self.drawSetupControls(1, 1, 1, 1, 0, 0, 0, 0);
            }
            8 => {
                self.drawSetupControls(1, 1, 1, 1, 0, 0, 0, 0);
            }
            9 => {
                self.drawSetupControls(1, 1, 1, 1, 0, 0, 0, 0);
            }
            10 => {
                self.drawSetupControls(0, 0, 1, 1, 0, 0, 0, 0);
            }
            _ => {}
        }
        if self.i32(menu + field::RuleSetup_step) != 10 {
            self.bindTexture(36);
            self.drawSprite(80, 58, 0, 288, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(80, 90, 0, 288, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(80, 122, 0, 288, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(80, 154, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(80, 186, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(80, 218, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(280, 154, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(280, 186, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(280, 218, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(
                self.i32(left + self.i32(menu + field::RuleSetup_selection) * 4) as i16,
                self.i32(top + self.i32(menu + field::RuleSetup_selection) * 4) as i16,
                0,
                80,
                24,
                176,
                120,
                80,
                24,
                0xffffffff,
            );
            self.bindTexture(38);
            self.drawSprite(80, 44, 0, 80, 24, 0, 0, 80, 24, 0xffffffff);
            self.drawSprite(80, 76, 0, 80, 24, 0, 24, 80, 24, 0xffffffff);
            self.drawSprite(80, 108, 0, 80, 24, 0, 48, 80, 24, 0xffffffff);
            if self.i8(stage + field::MissionStage_mapReady) != 0 {
                self.drawSprite(80, 140, 0, 80, 24, 0, 72, 80, 24, 0x80ffffff);
                self.drawSprite(80, 172, 0, 80, 24, 0, 96, 80, 24, 0x80ffffff);
                self.drawSprite(80, 204, 0, 80, 24, 80, 0, 80, 24, 0x80ffffff);
            } else {
                self.drawSprite(80, 140, 0, 80, 24, 0, 72, 80, 24, 0xffffffff);
                self.drawSprite(80, 172, 0, 80, 24, 0, 96, 80, 24, 0xffffffff);
                self.drawSprite(80, 204, 0, 80, 24, 80, 0, 80, 24, 0xffffffff);
            }
            self.drawSprite(280, 140, 0, 80, 24, 80, 24, 80, 24, 0xffffffff);
            self.drawSprite(280, 172, 0, 80, 24, 80, 48, 80, 24, 0xffffffff);
            self.drawSprite(280, 204, 0, 80, 24, 80, 72, 80, 24, 0xffffffff);
            if self.i32(menu + field::RuleSetup_step) == 0 {
                cursorY = self.i32(top + self.i32(menu + field::RuleSetup_selection) * 4) - 24;
                cursorX = self.i32(left + self.i32(menu + field::RuleSetup_selection) * 4) + 64;
                cursorX = cursorX
                    + self.i32(data::setupCursorX + self.i32(menu + field::RuleSetup_cursor) * 4);
                cursorY = cursorY
                    + self.i32(data::setupCursorY + self.i32(menu + field::RuleSetup_cursor) * 4);
                self.bindTexture(36);
                self.drawSprite(
                    cursorX as i16,
                    cursorY as i16,
                    0,
                    28,
                    48,
                    144,
                    128,
                    28,
                    48,
                    0xffffffff,
                );
                if self.i32(menu + field::RuleSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RuleSetup_cursor,
                        self.i32(menu + field::RuleSetup_cursor).wrapping_sub(1),
                    );
                }
            }
            self.setFontSize(16, 16);
            self.setFontColor(255, 0, 0, 0);
            self.drawText(
                169.0f32,
                49.0f32,
                stage + field::MissionStage_title,
                self.u16(stage + field::MissionStage_titleLength) as i32,
                0,
                0,
            );
            self.drawText(
                169.0f32,
                81.0f32,
                stage + field::MissionStage_author,
                self.u16(stage + field::MissionStage_authorLength) as i32,
                0,
                0,
            );
            self.drawText(
                169.0f32,
                113.0f32,
                stage + field::MissionStage_editPassword,
                self.u16(stage + field::MissionStage_editPasswordLength) as i32,
                0,
                0,
            );
            self.setFontColor(255, 255, 255, 255);
            self.drawText(
                168.0f32,
                48.0f32,
                stage + field::MissionStage_title,
                self.u16(stage + field::MissionStage_titleLength) as i32,
                0,
                0,
            );
            self.drawText(
                168.0f32,
                80.0f32,
                stage + field::MissionStage_author,
                self.u16(stage + field::MissionStage_authorLength) as i32,
                0,
                0,
            );
            self.drawText(
                168.0f32,
                112.0f32,
                stage + field::MissionStage_editPassword,
                self.u16(stage + field::MissionStage_editPasswordLength) as i32,
                0,
                0,
            );
            self.bindTexture(39);
            v = ((self.i8(stage + field::MissionStage_gameMode) as i32) * 24) + 120;
            self.drawSprite(
                (176 + 1) as i16,
                (140 + 1) as i16,
                0,
                64,
                24,
                64,
                v as u16,
                64,
                24,
                0xff000000,
            );
            self.drawSprite(176, 140, 0, 64, 24, 64, v as u16, 64, 24, 0xffffffff);
            u = ((self.i8(stage + field::MissionStage_mapMode) as i32) / 10) * 64;
            v = ((self.i8(stage + field::MissionStage_mapMode) as i32) % 10) * 24;
            self.drawSprite(
                (176 + 1) as i16,
                (172 + 1) as i16,
                0,
                64,
                24,
                u as u16,
                v as u16,
                64,
                24,
                0xff000000,
            );
            self.drawSprite(176, 172, 0, 64, 24, u as u16, v as u16, 64, 24, 0xffffffff);
            u = (((self.i8(stage + field::MissionStage_missionType) as i32) / 10) * 64) + 128;
            v = ((self.i8(stage + field::MissionStage_missionType) as i32) % 10) * 24;
            self.drawSprite(
                (176 + 1) as i16,
                (204 + 1) as i16,
                0,
                64,
                24,
                u as u16,
                v as u16,
                64,
                24,
                0xff000000,
            );
            self.drawSprite(176, 204, 0, 64, 24, u as u16, v as u16, 64, 24, 0xffffffff);
            self.bindTexture(40);
            u = ((self.i8(stage + field::MissionStage_character) as i32) / 10) * 64;
            v = ((self.i8(stage + field::MissionStage_character) as i32) % 10) * 24;
            self.drawSprite(
                (376 + 1) as i16,
                (140 + 1) as i16,
                0,
                64,
                24,
                u as u16,
                v as u16,
                64,
                24,
                0xff000000,
            );
            self.drawSprite(376, 140, 0, 64, 24, u as u16, v as u16, 64, 24, 0xffffffff);
            self.bindTexture(39);
            if !(self.i8(stage + field::MissionStage_timedMission) != 0) {
                self.drawSprite(
                    (376 + 1) as i16,
                    (172 + 1) as i16,
                    0,
                    64,
                    24,
                    64,
                    192,
                    64,
                    24,
                    0xff000000,
                );
                self.drawSprite(376, 172, 0, 64, 24, 64, 192, 64, 24, 0xffffffff);
            } else {
                self.drawRuleClock(
                    384,
                    176,
                    self.i32(stage + field::MissionStage_timeLimit),
                    0xffffff,
                    0,
                    255,
                );
            }
            v = ((self.i8(stage + field::MissionStage_avoidDetection) as i32) * 24) + 192;
            self.drawSprite(
                (376 + 1) as i16,
                (204 + 1) as i16,
                0,
                64,
                24,
                64,
                v as u16,
                64,
                24,
                0xff000000,
            );
            self.drawSprite(376, 204, 0, 64, 24, 64, v as u16, 64, 24, 0xffffffff);
        }
        self.bindTexture(5);
        match self.i32(menu + field::RuleSetup_step) {
            4 => {
                self.bindTexture(38);
                self.drawSprite(164, 128, 0, 96, 104, 160, 0, 96, 104, 0x80000000);
                self.drawSprite(160, 124, 0, 96, 104, 160, 0, 96, 104, 0xffffffff);
                self.bindTexture(36);
                self.drawSprite(
                    176,
                    (((self.i8(stage + field::MissionStage_gameMode) as i32) * 24) + 140) as i16,
                    0,
                    64,
                    24,
                    192,
                    96,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    192,
                    (124.0f32 - self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    192,
                    (212.0f32 + self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                cursorY2 = ((self.i8(stage + field::MissionStage_gameMode) as i32) * 24) + 116;
                cursorX2 = 228;
                cursorX2 = cursorX2
                    + self.i32(data::setupCursorX + self.i32(menu + field::RuleSetup_cursor) * 4);
                cursorY2 = cursorY2
                    + self.i32(data::setupCursorY + self.i32(menu + field::RuleSetup_cursor) * 4);
                self.bindTexture(36);
                self.drawSprite(
                    cursorX2 as i16,
                    cursorY2 as i16,
                    0,
                    28,
                    48,
                    144,
                    128,
                    28,
                    48,
                    0xffffffff,
                );
                if self.i32(menu + field::RuleSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RuleSetup_cursor,
                        self.i32(menu + field::RuleSetup_cursor).wrapping_sub(1),
                    );
                }
                self.bindTexture(39);
                i = 0;
                'cycle3: while i < 3 {
                    if (((((self.i8(stage + field::MissionStage_missionType) as i32) == 3)
                        || ((self.i8(stage + field::MissionStage_missionType) as i32) == 4))
                        || ((self.i8(stage + field::MissionStage_missionType) as i32) == 5))
                        || ((self.i8(stage + field::MissionStage_missionType) as i32) == 7))
                        && (0 < i)
                    {
                        self.drawSprite(
                            (176 + 1) as i16,
                            (((i * 24) + 140) + 1) as i16,
                            0,
                            64,
                            24,
                            64,
                            ((i * 24) + 120) as u16,
                            64,
                            24,
                            0x64ffffff,
                        );
                        self.drawSprite(
                            176,
                            ((i * 24) + 140) as i16,
                            0,
                            64,
                            24,
                            64,
                            ((i * 24) + 120) as u16,
                            64,
                            24,
                            0x64000000,
                        );
                    } else {
                        self.drawSprite(
                            (176 + 1) as i16,
                            (((i * 24) + 140) + 1) as i16,
                            0,
                            64,
                            24,
                            64,
                            ((i * 24) + 120) as u16,
                            64,
                            24,
                            0xffffffff,
                        );
                        self.drawSprite(
                            176,
                            ((i * 24) + 140) as i16,
                            0,
                            64,
                            24,
                            64,
                            ((i * 24) + 120) as u16,
                            64,
                            24,
                            0xff000000,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
            5 => {
                self.bindTexture(41);
                self.drawSprite(164, 48, 0, 160, 184, 0, 0, 256, 256, 0x80000000);
                self.drawSprite(160, 44, 0, 160, 184, 0, 0, 256, 256, 0xffffffff);
                self.bindTexture(36);
                x = ((self.i8(stage + field::MissionStage_mapMode) as i32) / 7) * 64;
                y = ((self.i8(stage + field::MissionStage_mapMode) as i32) % 7) * 24;
                self.drawSprite(
                    (x + 176) as i16,
                    (y + 52) as i16,
                    0,
                    64,
                    24,
                    192,
                    96,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (36.0f32 - self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (220.0f32 + self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    (152.0f32 - self.f32(data::ruleArrow)) as i16,
                    120,
                    0,
                    16,
                    32,
                    224,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    (312.0f32 + self.f32(data::ruleArrow)) as i16,
                    120,
                    0,
                    16,
                    32,
                    240,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.bindTexture(39);
                i = 0;
                'cycle4: while i < 13 {
                    x = (i / 7) * 64;
                    y = (i % 7) * 24;
                    u = (i / 10) * 64;
                    v = (i % 10) * 24;
                    if (i == 10) && !(self.i8((profile + field::SaveProfile_bonusClear) + 0) != 0) {
                        u = 64;
                        v = 72;
                    }
                    if (i == 11) && !(self.i8((profile + field::SaveProfile_bonusClear) + 0) != 0) {
                        u = 64;
                        v = 72;
                    }
                    if (i == 12) && !(self.i8((profile + field::SaveProfile_bonusClear) + 1) != 0) {
                        u = 64;
                        v = 72;
                    }
                    self.drawSprite(
                        (x + 177) as i16,
                        (y + 51) as i16,
                        0,
                        64,
                        24,
                        u as u16,
                        v as u16,
                        64,
                        24,
                        0xffffffff,
                    );
                    self.drawSprite(
                        (x + 176) as i16,
                        (y + 52) as i16,
                        0,
                        64,
                        24,
                        u as u16,
                        v as u16,
                        64,
                        24,
                        0xff000000,
                    );
                    i = i.wrapping_add(1);
                }
                x = ((self.i8(stage + field::MissionStage_mapMode) as i32) / 7) * 64;
                y = ((self.i8(stage + field::MissionStage_mapMode) as i32) % 7) * 24;
                cursorY3 = y + 28;
                cursorX3 = x + 232;
                cursorX3 = cursorX3
                    + self.i32(data::setupCursorX + self.i32(menu + field::RuleSetup_cursor) * 4);
                cursorY3 = cursorY3
                    + self.i32(data::setupCursorY + self.i32(menu + field::RuleSetup_cursor) * 4);
                self.bindTexture(36);
                self.drawSprite(
                    cursorX3 as i16,
                    cursorY3 as i16,
                    0,
                    28,
                    48,
                    144,
                    128,
                    28,
                    48,
                    0xffffffff,
                );
                if self.i32(menu + field::RuleSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RuleSetup_cursor,
                        self.i32(menu + field::RuleSetup_cursor).wrapping_sub(1),
                    );
                }
            }
            6 => {
                self.bindTexture(41);
                self.drawSprite(164, 128, 0, 160, 112, 0, 0, 256, 256, 0x80000000);
                self.drawSprite(160, 124, 0, 160, 112, 0, 0, 256, 256, 0xffffffff);
                self.bindTexture(36);
                x = ((self.i8(stage + field::MissionStage_missionType) as i32) / 4) * 64;
                y = ((self.i8(stage + field::MissionStage_missionType) as i32) % 4) * 24;
                self.drawSprite(
                    (x + 176) as i16,
                    (y + 132) as i16,
                    0,
                    64,
                    24,
                    192,
                    96,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (116.0f32 - self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (228.0f32 + self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    (152.0f32 - self.f32(data::ruleArrow)) as i16,
                    164,
                    0,
                    16,
                    32,
                    224,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    (312.0f32 + self.f32(data::ruleArrow)) as i16,
                    164,
                    0,
                    16,
                    32,
                    240,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.bindTexture(39);
                i = 0;
                'cycle5: while i < 8 {
                    x = (i / 4) * 64;
                    y = (i % 4) * 24;
                    u = (i / 10) * 64;
                    v = (i % 10) * 24;
                    if (((self.i8(stage + field::MissionStage_gameMode) as i32) == 1)
                        || ((self.i8(stage + field::MissionStage_gameMode) as i32) == 2))
                        && ((((i == 3) || (i == 4)) || (i == 5)) || (i == 7))
                    {
                        self.drawSprite(
                            ((x + 176) + 1) as i16,
                            ((y + 132) + 1) as i16,
                            0,
                            64,
                            24,
                            (u + 128) as u16,
                            v as u16,
                            64,
                            24,
                            0x64ffffff,
                        );
                        self.drawSprite(
                            (x + 176) as i16,
                            (y + 132) as i16,
                            0,
                            64,
                            24,
                            (u + 128) as u16,
                            v as u16,
                            64,
                            24,
                            0x64000000,
                        );
                    } else {
                        self.drawSprite(
                            ((x + 176) + 1) as i16,
                            ((y + 132) + 1) as i16,
                            0,
                            64,
                            24,
                            (u + 128) as u16,
                            v as u16,
                            64,
                            24,
                            0xffffffff,
                        );
                        self.drawSprite(
                            (x + 176) as i16,
                            (y + 132) as i16,
                            0,
                            64,
                            24,
                            (u + 128) as u16,
                            v as u16,
                            64,
                            24,
                            0xff000000,
                        );
                    }
                    i = i.wrapping_add(1);
                }
                x = ((self.i8(stage + field::MissionStage_missionType) as i32) / 4) * 64;
                y = ((self.i8(stage + field::MissionStage_missionType) as i32) % 4) * 24;
                cursorY4 = y + 108;
                cursorX4 = x + 232;
                cursorX4 = cursorX4
                    + self.i32(data::setupCursorX + self.i32(menu + field::RuleSetup_cursor) * 4);
                cursorY4 = cursorY4
                    + self.i32(data::setupCursorY + self.i32(menu + field::RuleSetup_cursor) * 4);
                self.bindTexture(36);
                self.drawSprite(
                    cursorX4 as i16,
                    cursorY4 as i16,
                    0,
                    28,
                    48,
                    144,
                    128,
                    28,
                    48,
                    0xffffffff,
                );
                if self.i32(menu + field::RuleSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RuleSetup_cursor,
                        self.i32(menu + field::RuleSetup_cursor).wrapping_sub(1),
                    );
                }
            }
            7 => {
                self.bindTexture(41);
                self.drawSprite(108, 40, 0, 352, 208, 0, 0, 256, 256, 0x80000000);
                self.drawSprite(104, 36, 0, 352, 208, 0, 0, 256, 256, 0xffffffff);
                self.bindTexture(36);
                x = ((self.i8(stage + field::MissionStage_character) as i32) / 8) * 64;
                y = ((self.i8(stage + field::MissionStage_character) as i32) % 8) * 24;
                self.drawSprite(
                    (x + 120) as i16,
                    (y + 44) as i16,
                    0,
                    64,
                    24,
                    192,
                    96,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    264,
                    (28.0f32 - self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    264,
                    (236.0f32 + self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    (96.0f32 - self.f32(data::ruleArrow)) as i16,
                    124,
                    0,
                    16,
                    32,
                    224,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    (448.0f32 + self.f32(data::ruleArrow)) as i16,
                    124,
                    0,
                    16,
                    32,
                    240,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.bindTexture(40);
                i = 0;
                'cycle6: while i < 34 {
                    x = (i / 8) * 64;
                    y = (i % 8) * 24;
                    u = (i / 10) * 64;
                    v = (i % 10) * 24;
                    if (i > 0)
                        && (self.i8((profile + field::SaveProfile_locked) + (i - 1) * 1) != 0)
                    {
                        u = 192;
                        v = 96;
                    }
                    if (i > 0)
                        && (((self.i8(stage + field::MissionStage_gameMode) as i32) == 1)
                            || ((self.i8(stage + field::MissionStage_gameMode) as i32) == 2))
                    {
                        self.drawSprite(
                            ((x + 120) + 1) as i16,
                            ((y + 44) + 1) as i16,
                            0,
                            64,
                            24,
                            u as u16,
                            v as u16,
                            64,
                            24,
                            0x64ffffff,
                        );
                        self.drawSprite(
                            (x + 120) as i16,
                            (y + 44) as i16,
                            0,
                            64,
                            24,
                            u as u16,
                            v as u16,
                            64,
                            24,
                            0x64000000,
                        );
                    } else {
                        self.drawSprite(
                            ((x + 120) + 1) as i16,
                            ((y + 44) + 1) as i16,
                            0,
                            64,
                            24,
                            u as u16,
                            v as u16,
                            64,
                            24,
                            0xffffffff,
                        );
                        self.drawSprite(
                            (x + 120) as i16,
                            (y + 44) as i16,
                            0,
                            64,
                            24,
                            u as u16,
                            v as u16,
                            64,
                            24,
                            0xff000000,
                        );
                    }
                    i = i.wrapping_add(1);
                }
                x = ((self.i8(stage + field::MissionStage_character) as i32) / 8) * 64;
                y = ((self.i8(stage + field::MissionStage_character) as i32) % 8) * 24;
                cursorY5 = y + 20;
                cursorX5 = x + 176;
                cursorX5 = cursorX5
                    + self.i32(data::setupCursorX + self.i32(menu + field::RuleSetup_cursor) * 4);
                cursorY5 = cursorY5
                    + self.i32(data::setupCursorY + self.i32(menu + field::RuleSetup_cursor) * 4);
                self.bindTexture(36);
                self.drawSprite(
                    cursorX5 as i16,
                    cursorY5 as i16,
                    0,
                    28,
                    48,
                    144,
                    128,
                    28,
                    48,
                    0xffffffff,
                );
                if self.i32(menu + field::RuleSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RuleSetup_cursor,
                        self.i32(menu + field::RuleSetup_cursor).wrapping_sub(1),
                    );
                }
            }
            8 => {
                self.bindTexture(38);
                self.drawSprite(364, 160, 0, 96, 80, 160, 0, 96, 104, 0x80000000);
                self.drawSprite(360, 156, 0, 96, 80, 160, 0, 96, 104, 0xffffffff);
                self.bindTexture(36);
                self.drawSprite(
                    376,
                    (((1 - (self.i8(stage + field::MissionStage_timedMission) as i32)) * 24) + 172)
                        as i16,
                    0,
                    64,
                    24,
                    192,
                    96,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    392,
                    (156.0f32 - self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    392,
                    (220.0f32 + self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    (360.0f32 - self.f32(data::ruleArrow)) as i16,
                    168,
                    0,
                    16,
                    32,
                    224,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    (440.0f32 + self.f32(data::ruleArrow)) as i16,
                    168,
                    0,
                    16,
                    32,
                    240,
                    0,
                    16,
                    32,
                    0xffffffff,
                );
                cursorY6 =
                    ((1 - (self.i8(stage + field::MissionStage_timedMission) as i32)) * 24) + 148;
                cursorX6 = 432;
                cursorX6 = cursorX6
                    + self.i32(data::setupCursorX + self.i32(menu + field::RuleSetup_cursor) * 4);
                cursorY6 = cursorY6
                    + self.i32(data::setupCursorY + self.i32(menu + field::RuleSetup_cursor) * 4);
                self.bindTexture(36);
                self.drawSprite(
                    cursorX6 as i16,
                    cursorY6 as i16,
                    0,
                    28,
                    48,
                    144,
                    128,
                    28,
                    48,
                    0xffffffff,
                );
                if self.i32(menu + field::RuleSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RuleSetup_cursor,
                        self.i32(menu + field::RuleSetup_cursor).wrapping_sub(1),
                    );
                }
                self.bindTexture(39);
                self.drawRuleClock(
                    384,
                    176,
                    self.i32(stage + field::MissionStage_timeLimit),
                    0,
                    0xffffff,
                    255,
                );
                if ((self.i8(stage + field::MissionStage_gameMode) as i32) == 1)
                    || ((self.i8(stage + field::MissionStage_gameMode) as i32) == 2)
                {
                    self.drawSprite(
                        (376 + 1) as i16,
                        (196 + 1) as i16,
                        0,
                        64,
                        24,
                        64,
                        192,
                        64,
                        24,
                        0x64ffffff,
                    );
                    self.drawSprite(376, 196, 0, 64, 24, 64, 192, 64, 24, 0x64000000);
                } else {
                    self.drawSprite(
                        (376 + 1) as i16,
                        (196 + 1) as i16,
                        0,
                        64,
                        24,
                        64,
                        192,
                        64,
                        24,
                        0xffffffff,
                    );
                    self.drawSprite(376, 196, 0, 64, 24, 64, 192, 64, 24, 0xff000000);
                }
            }
            9 => {
                self.bindTexture(38);
                self.drawSprite(364, 168, 0, 96, 80, 160, 0, 96, 104, 0x80000000);
                self.drawSprite(360, 164, 0, 96, 80, 160, 0, 96, 104, 0xffffffff);
                self.bindTexture(36);
                self.drawSprite(
                    376,
                    (((self.i8(stage + field::MissionStage_avoidDetection) as i32) * 24) + 180)
                        as i16,
                    0,
                    64,
                    24,
                    192,
                    96,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    392,
                    (164.0f32 - self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    392,
                    (228.0f32 + self.f32(data::ruleArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                cursorY7 =
                    ((self.i8(stage + field::MissionStage_avoidDetection) as i32) * 24) + 156;
                cursorX7 = 432;
                cursorX7 = cursorX7
                    + self.i32(data::setupCursorX + self.i32(menu + field::RuleSetup_cursor) * 4);
                cursorY7 = cursorY7
                    + self.i32(data::setupCursorY + self.i32(menu + field::RuleSetup_cursor) * 4);
                self.bindTexture(36);
                self.drawSprite(
                    cursorX7 as i16,
                    cursorY7 as i16,
                    0,
                    28,
                    48,
                    144,
                    128,
                    28,
                    48,
                    0xffffffff,
                );
                if self.i32(menu + field::RuleSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RuleSetup_cursor,
                        self.i32(menu + field::RuleSetup_cursor).wrapping_sub(1),
                    );
                }
                self.bindTexture(39);
                self.drawSprite(
                    (376 + 1) as i16,
                    (180 + 1) as i16,
                    0,
                    64,
                    24,
                    64,
                    192,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(376, 180, 0, 64, 24, 64, 192, 64, 24, 0xff000000);
                self.drawSprite(
                    (376 + 1) as i16,
                    (204 + 1) as i16,
                    0,
                    64,
                    24,
                    64,
                    216,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(376, 204, 0, 64, 24, 64, 216, 64, 24, 0xff000000);
            }
            10 => {
                self.bindTexture(42);
                self.drawSprite(
                    64,
                    48,
                    0,
                    416,
                    192,
                    0,
                    self.i32(menu + field::RuleSetup_scroll) as u16,
                    416,
                    192,
                    0xffffffff,
                );
            }
            _ => {}
        }
        self.resetFont();
    }
}
