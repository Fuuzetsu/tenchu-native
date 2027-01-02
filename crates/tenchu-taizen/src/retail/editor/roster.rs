use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateRosterSetup(&self, menu: i32) -> i32 {
        let locals = self.locals(32);
        let mut roster: i32 = 0;
        let mut vertical: i32 = 0;
        let mut horizontal: i32 = 0;
        let defaultPower = locals.at(0);
        roster = data::currentStage + field::MissionStage_roster;
        vertical = 0;
        horizontal = 0;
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
        match self.i32(menu + field::RosterSetup_step) {
            0 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    self.put_i32(
                        menu + field::RosterSetup_savedCharacter,
                        self.u8((roster + field::StageCharacters_ids)
                            + self.i32(menu + field::RosterSetup_slot) * 1)
                            as i32,
                    );
                    self.put_i32(menu + field::RosterSetup_step, 1);
                    self.playSound(22, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::RosterSetup_step, 0);
                    self.playSound(84, 4095, 4095);
                    return 1;
                } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                    self.put_i32(menu + field::RosterSetup_step, 2);
                    self.playSound(12, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                    self.put_i32(menu + field::RosterSetup_step, 3);
                    self.playSound(85, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 8) != 0 {
                    self.put_i32(menu + field::RosterSetup_step, 0);
                    self.playSound(22, 4095, 4095);
                    return 3;
                } else if vertical != 0 {
                    self.put_i32(
                        menu + field::RosterSetup_slot,
                        if (self.i32(menu + field::RosterSetup_slot) + vertical) < 0 {
                            0
                        } else if (self.i32(menu + field::RosterSetup_slot) + vertical) > 5 {
                            5
                        } else {
                            self.i32(menu + field::RosterSetup_slot) + vertical
                        },
                    );
                    self.put_i32(menu + field::RosterSetup_cursor, 2);
                    self.playSound(21, 4095, 4095);
                }
            }
            1 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    self.put_i32(menu + field::RosterSetup_step, 0);
                    self.playSound(22, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_u8(
                        (roster + field::StageCharacters_ids)
                            + self.i32(menu + field::RosterSetup_slot) * 1,
                        self.i32(menu + field::RosterSetup_savedCharacter) as u8,
                    );
                    self.put_i32(menu + field::RosterSetup_step, 0);
                    self.playSound(84, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                    self.put_i32(menu + field::RosterSetup_step, 2);
                    self.playSound(12, 4095, 4095);
                } else if vertical != 0 {
                    match self.i32(menu + field::RosterSetup_slot) {
                        0 => {
                            self.put_u8(
                                (roster + field::StageCharacters_ids) + 0,
                                (if ((self.u8((roster + field::StageCharacters_ids) + 0) as i32)
                                    + vertical)
                                    < 96
                                {
                                    137
                                } else if ((self.u8((roster + field::StageCharacters_ids) + 0)
                                    as i32)
                                    + vertical)
                                    > 137
                                {
                                    96
                                } else {
                                    (self.u8((roster + field::StageCharacters_ids) + 0) as i32)
                                        + vertical
                                }) as u8,
                            );
                        }
                        1 => {
                            self.put_u8(
                                (roster + field::StageCharacters_ids) + 1,
                                (if ((self.u8((roster + field::StageCharacters_ids) + 1) as i32)
                                    + vertical)
                                    < 61
                                {
                                    85
                                } else if ((self.u8((roster + field::StageCharacters_ids) + 1)
                                    as i32)
                                    + vertical)
                                    > 85
                                {
                                    61
                                } else {
                                    (self.u8((roster + field::StageCharacters_ids) + 1) as i32)
                                        + vertical
                                }) as u8,
                            );
                        }
                        2 => {
                            self.put_u8(
                                (roster + field::StageCharacters_ids) + 2,
                                (if ((self.u8((roster + field::StageCharacters_ids) + 2) as i32)
                                    + vertical)
                                    < 61
                                {
                                    85
                                } else if ((self.u8((roster + field::StageCharacters_ids) + 2)
                                    as i32)
                                    + vertical)
                                    > 85
                                {
                                    61
                                } else {
                                    (self.u8((roster + field::StageCharacters_ids) + 2) as i32)
                                        + vertical
                                }) as u8,
                            );
                        }
                        3 => {
                            self.put_u8(
                                (roster + field::StageCharacters_ids) + 3,
                                (if ((self.u8((roster + field::StageCharacters_ids) + 3) as i32)
                                    + vertical)
                                    < 61
                                {
                                    85
                                } else if ((self.u8((roster + field::StageCharacters_ids) + 3)
                                    as i32)
                                    + vertical)
                                    > 85
                                {
                                    61
                                } else {
                                    (self.u8((roster + field::StageCharacters_ids) + 3) as i32)
                                        + vertical
                                }) as u8,
                            );
                        }
                        4 => {
                            self.put_u8(
                                (roster + field::StageCharacters_ids) + 4,
                                (if ((self.u8((roster + field::StageCharacters_ids) + 4) as i32)
                                    + vertical)
                                    < 91
                                {
                                    95
                                } else if ((self.u8((roster + field::StageCharacters_ids) + 4)
                                    as i32)
                                    + vertical)
                                    > 95
                                {
                                    91
                                } else {
                                    (self.u8((roster + field::StageCharacters_ids) + 4) as i32)
                                        + vertical
                                }) as u8,
                            );
                        }
                        5 => {
                            self.put_u8(
                                (roster + field::StageCharacters_ids) + 5,
                                (if ((self.u8((roster + field::StageCharacters_ids) + 5) as i32)
                                    + vertical)
                                    < 91
                                {
                                    95
                                } else if ((self.u8((roster + field::StageCharacters_ids) + 5)
                                    as i32)
                                    + vertical)
                                    > 95
                                {
                                    91
                                } else {
                                    (self.u8((roster + field::StageCharacters_ids) + 5) as i32)
                                        + vertical
                                }) as u8,
                            );
                        }
                        _ => {}
                    }
                    self.playSound(21, 4095, 4095);
                }
            }
            2 => {
                if ((self.u32(data::buttonsPressed) & 8192) != 0)
                    && (self.i32(menu + field::RosterSetup_stat) == 2)
                {
                    self.memset(defaultPower, 0, 24);
                    self.put_i32(defaultPower + 0, 100);
                    self.put_i32(defaultPower + 4, 100);
                    self.put_i32(defaultPower + 8, 100);
                    self.put_i32(defaultPower + 12, 100);
                    self.put_i32(defaultPower + 16, 1);
                    self.put_i32(defaultPower + 20, 1);
                    self.put_u8(
                        (roster + field::StageCharacters_healthPercent)
                            + self.i32(menu + field::RosterSetup_slot) * 1,
                        100,
                    );
                    self.put_u8(
                        (roster + field::StageCharacters_powerPercent)
                            + self.i32(menu + field::RosterSetup_slot) * 1,
                        self.i32(defaultPower + self.i32(menu + field::RosterSetup_slot) * 4) as u8,
                    );
                    self.playSound(84, 4095, 4095);
                }
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::RosterSetup_step, 0);
                    self.playSound(84, 4095, 4095);
                } else if vertical != 0 {
                    self.put_i32(
                        menu + field::RosterSetup_stat,
                        if (self.i32(menu + field::RosterSetup_stat) + vertical) < 0 {
                            0
                        } else if (self.i32(menu + field::RosterSetup_stat) + vertical) > 2 {
                            2
                        } else {
                            self.i32(menu + field::RosterSetup_stat) + vertical
                        },
                    );
                    self.put_i32(menu + field::RosterSetup_cursor, 2);
                    self.playSound(21, 4095, 4095);
                } else if horizontal != 0 {
                    match self.i32(menu + field::RosterSetup_stat) {
                        0 => {
                            self.put_u8(
                                (roster + field::StageCharacters_healthPercent)
                                    + self.i32(menu + field::RosterSetup_slot) * 1,
                                (if ((self.u8((roster + field::StageCharacters_healthPercent)
                                    + self.i32(menu + field::RosterSetup_slot) * 1)
                                    as i32)
                                    + (horizontal * 10))
                                    < 10
                                {
                                    10
                                } else if ((self.u8((roster + field::StageCharacters_healthPercent)
                                    + self.i32(menu + field::RosterSetup_slot) * 1)
                                    as i32)
                                    + (horizontal * 10))
                                    > 200
                                {
                                    200
                                } else {
                                    (self.u8((roster + field::StageCharacters_healthPercent)
                                        + self.i32(menu + field::RosterSetup_slot) * 1)
                                        as i32)
                                        + (horizontal * 10)
                                }) as u8,
                            );
                        }
                        1 => {
                            if self.i32(menu + field::RosterSetup_slot) < 4 {
                                self.put_u8(
                                    (roster + field::StageCharacters_powerPercent)
                                        + self.i32(menu + field::RosterSetup_slot) * 1,
                                    (if ((self.u8((roster + field::StageCharacters_powerPercent)
                                        + self.i32(menu + field::RosterSetup_slot) * 1)
                                        as i32)
                                        + (horizontal * 10))
                                        < 10
                                    {
                                        10
                                    } else if ((self
                                        .u8((roster + field::StageCharacters_powerPercent)
                                            + self.i32(menu + field::RosterSetup_slot) * 1)
                                        as i32)
                                        + (horizontal * 10))
                                        > 200
                                    {
                                        200
                                    } else {
                                        (self.u8((roster + field::StageCharacters_powerPercent)
                                            + self.i32(menu + field::RosterSetup_slot) * 1)
                                            as i32)
                                            + (horizontal * 10)
                                    }) as u8,
                                );
                            }
                        }
                        _ => {}
                    }
                    self.put_i32(menu + field::RosterSetup_cursor, 2);
                    self.playSound(76, 4095, 4095);
                }
            }
            3 => {
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::RosterSetup_scroll, 0);
                    self.put_i32(menu + field::RosterSetup_step, 0);
                    self.playSound(84, 4095, 4095);
                } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 16) != 0 {
                    self.put_i32(
                        menu + field::RosterSetup_scroll,
                        if (self.i32(menu + field::RosterSetup_scroll) - 4) > 0 {
                            self.i32(menu + field::RosterSetup_scroll) - 4
                        } else {
                            0
                        },
                    );
                } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 64) != 0 {
                    self.put_i32(
                        menu + field::RosterSetup_scroll,
                        if (self.i32(menu + field::RosterSetup_scroll) + 4) < 48 {
                            self.i32(menu + field::RosterSetup_scroll) + 4
                        } else {
                            48
                        },
                    );
                }
            }
            _ => {}
        }
        if (self.i32(menu + field::RosterSetup_lastPortrait)
            != (self.i8(data::rosterPortraits
                + (self.u8((roster + field::StageCharacters_ids)
                    + self.i32(menu + field::RosterSetup_slot) * 1) as i32)
                    * 1) as i32))
            && (self.i32(menu + field::RosterSetup_portraitLoaded) != 0)
        {
            self.put_i32(
                menu + field::RosterSetup_lastPortrait,
                self.i8(data::rosterPortraits
                    + (self.u8((roster + field::StageCharacters_ids)
                        + self.i32(menu + field::RosterSetup_slot) * 1)
                        as i32)
                        * 1) as i32,
            );
            self.freeTexture(138);
            self.put_i32(menu + field::RosterSetup_portraitLoaded, 0);
            self.loadTexture(
                138,
                data::rosterArchive,
                self.i32(
                    (data::portraitTextures
                        + self.i32(menu + field::RosterSetup_lastPortrait) * 16)
                        + field::TextureEntry_offset,
                ),
                self.i32(
                    (data::portraitTextures
                        + self.i32(menu + field::RosterSetup_lastPortrait) * 16)
                        + field::TextureEntry_size,
                ),
                0,
                menu + field::RosterSetup_portraitLoaded,
            );
        }
        0
    }
    pub(crate) fn drawRosterControls(
        &self,
        confirm: i32,
        confirmText: i32,
        back: i32,
        backText: i32,
        stats: i32,
        statsText: i32,
        help: i32,
        helpText: i32,
        start: i32,
        startText: i32,
    ) {
        if confirm == 1 {
            self.drawSprite(16, 240, 0, 32, 32, 128, 0, 32, 32, 0xffffffff);
        }
        if confirmText == 1 {
            self.drawSprite(48, 248, 0, 64, 16, 0, 0, 64, 16, 0xffffffff);
        }
        if back == 1 {
            self.drawSprite(96, 240, 0, 32, 32, 160, 0, 32, 32, 0xffffffff);
        }
        if backText == 1 {
            self.drawSprite(128, 248, 0, 64, 16, 0, 48, 64, 16, 0xffffffff);
        }
        if stats == 1 {
            self.drawSprite(176, 240, 0, 32, 32, 160, 32, 32, 32, 0xffffffff);
        }
        if statsText == 1 {
            self.drawSprite(208, 248, 0, 64, 16, 0, 112, 64, 16, 0xffffffff);
        }
        if help == 1 {
            self.drawSprite(288, 240, 0, 32, 32, 128, 64, 32, 32, 0xffffffff);
        }
        if helpText == 1 {
            self.drawSprite(320, 248, 0, 64, 16, 0, 176, 64, 16, 0xffffffff);
        }
        if start == 1 {
            self.drawSprite(368, 240, 0, 32, 32, 160, 64, 32, 32, 0xffffffff);
        }
        if startText == 1 {
            self.drawSprite(400, 248, 0, 64, 16, 0, 192, 64, 16, 0xffffffff);
        }
    }
    pub(crate) fn drawRosterPercent(&self, x: i32, y: i32, mut value: i32, alpha: u32) {
        let mut tens: i32 = 0;
        let mut ones: i32 = 0;
        let hundreds: i32 = value / 100;
        value = value % 100;
        tens = value / 10;
        value = value % 10;
        ones = value % 10;
        self.setDepthMode(0, 0);
        self.bindTexture(36);
        self.setBlendMode(1);
        self.drawSprite(
            (x + 1) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            ((hundreds * 16) + 96) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24),
        );
        self.drawSprite(
            (x + 9) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            ((tens * 16) + 96) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24),
        );
        self.drawSprite(
            (x + 17) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            ((ones * 16) + 96) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24),
        );
        self.drawSprite(
            (x + 27) as i16,
            (y + 1) as i16,
            0,
            16,
            16,
            80,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24),
        );
        self.drawSprite(
            x as i16,
            y as i16,
            0,
            16,
            16,
            ((hundreds * 16) + 96) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            (x + 8) as i16,
            y as i16,
            0,
            16,
            16,
            ((tens * 16) + 96) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            (x + 16) as i16,
            y as i16,
            0,
            16,
            16,
            ((ones * 16) + 96) as u16,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            (x + 26) as i16,
            y as i16,
            0,
            16,
            16,
            80,
            240,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
    }
    pub(crate) fn drawRosterSetup(&self, menu: i32) {
        let locals = self.locals(224);
        let mut roster: i32 = 0;
        let mut alpha: i32 = 0;
        let mut i: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut id: i32 = 0;
        let mut health: f32 = 0.0f32;
        let mut power: f32 = 0.0f32;
        let y = locals.at(0);
        let colors = locals.at(32);
        let offsets = locals.at(64);
        let mut cursorX: i32 = 0;
        let mut cursorY: i32 = 0;
        let y2 = locals.at(96);
        let opacity = locals.at(144);
        let mut low: i32 = 0;
        let mut high: i32 = 0;
        let mut first: i32 = 0;
        let mut health2: f32 = 0.0f32;
        let mut power2: f32 = 0.0f32;
        let offsets2 = locals.at(192);
        let mut cursorX2: i32 = 0;
        let mut cursorY2: i32 = 0;
        let mut cursorX3: i32 = 0;
        let mut cursorY3: i32 = 0;
        let mut cursorX4: i32 = 0;
        let mut cursorY4: i32 = 0;
        roster = data::currentStage + field::MissionStage_roster;
        alpha = 255;
        self.put_f32(
            data::rosterArrow,
            if (self.f32(data::rosterArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::rosterArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::rosterArrow) + 0.25f32
            },
        );
        if self.i8(data::currentStage + field::MissionStage_gameMode) != 0 {
            alpha = 64;
        }
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(36);
        match self.i32(menu + field::RosterSetup_step) {
            0 => {
                self.drawRosterControls(1, 1, 1, 1, 1, 1, 1, 1, 1, 1);
            }
            1 => {
                self.drawRosterControls(1, 1, 1, 1, 1, 1, 0, 0, 0, 0);
            }
            2 => {
                self.drawRosterControls(1, 1, 1, 1, 0, 0, 0, 0, 0, 0);
            }
            3 => {
                self.drawRosterControls(0, 0, 1, 1, 0, 0, 0, 0, 0, 0);
            }
            _ => {}
        }
        if self.i32(menu + field::RosterSetup_step) != 3 {
            self.bindTexture(138);
            if (self.i32(menu + field::RosterSetup_lastPortrait)
                == (self.i8(data::rosterPortraits
                    + (self.u8((roster + field::StageCharacters_ids)
                        + self.i32(menu + field::RosterSetup_slot) * 1)
                        as i32)
                        * 1) as i32))
                && (self.i32(menu + field::RosterSetup_portraitLoaded) != 0)
            {
                self.put_i32(
                    menu + field::RosterSetup_portraitAlpha,
                    if (self.i32(menu + field::RosterSetup_portraitAlpha) + 32) < 0 {
                        0
                    } else if (self.i32(menu + field::RosterSetup_portraitAlpha) + 32) > 255 {
                        255
                    } else {
                        self.i32(menu + field::RosterSetup_portraitAlpha) + 32
                    },
                );
                self.bindTexture(138);
                self.drawSprite(
                    256,
                    0,
                    0,
                    224,
                    256,
                    0,
                    0,
                    224,
                    256,
                    (self
                        .i32(menu + field::RosterSetup_portraitAlpha)
                        .wrapping_shl(24)
                        | 0xffffff) as u32,
                );
            } else {
                self.put_i32(menu + field::RosterSetup_portraitAlpha, 0);
            }
            self.bindTexture(36);
            self.drawSprite(80, 58, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(80, 90, 0, 176, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(160, 122, 0, 96, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(160, 154, 0, 96, 16, 228, 64, 8, 16, 0xffffffff);
            self.drawSprite(
                80,
                186,
                0,
                176,
                16,
                228,
                64,
                8,
                16,
                ((alpha as i32).wrapping_shl(24) | 0xffffff) as u32,
            );
            self.drawSprite(
                160,
                218,
                0,
                96,
                16,
                228,
                64,
                8,
                16,
                ((alpha as i32).wrapping_shl(24) | 0xffffff) as u32,
            );
            self.bindTexture(75);
            self.drawSprite(80, 44, 0, 64, 24, 0, 0, 64, 24, 0xffffffff);
            self.drawSprite(80, 76, 0, 64, 24, 0, 24, 64, 24, 0xffffffff);
            self.drawSprite(
                80,
                172,
                0,
                80,
                24,
                0,
                48,
                80,
                24,
                ((alpha as i32).wrapping_shl(24) | 0xffffff) as u32,
            );
            self.bindTexture(75);
            i = 0;
            'cycle2: while i < 6 {
                health = ((self.u8((roster + field::StageCharacters_healthPercent) + i) as i32)
                    as f32)
                    / 200.0f32;
                power = ((self.u8((roster + field::StageCharacters_powerPercent) + i) as i32)
                    as f32)
                    / 200.0f32;
                if i < 4 {
                    self.drawSprite(
                        160,
                        (48 + (i * 32)) as i16,
                        0,
                        (96.0f32 * health) as i16,
                        8,
                        8,
                        100,
                        (96.0f32 * health) as u16,
                        8,
                        0xffffffff,
                    );
                    self.drawSprite(
                        160,
                        (56 + (i * 32)) as i16,
                        0,
                        (96.0f32 * power) as i16,
                        8,
                        8,
                        116,
                        (96.0f32 * power) as u16,
                        8,
                        0xffffffff,
                    );
                } else {
                    self.drawSprite(
                        160,
                        (56 + (i * 32)) as i16,
                        0,
                        (96.0f32 * health) as i16,
                        8,
                        8,
                        100,
                        (96.0f32 * health) as u16,
                        8,
                        ((alpha as i32).wrapping_shl(24) | 0xffffff) as u32,
                    );
                }
                i = i.wrapping_add(1);
            }
            self.bindTexture(36);
            if self.i32(menu + field::RosterSetup_slot) < 4 {
                self.drawSprite(
                    156,
                    (44 + (self.i32(menu + field::RosterSetup_slot) * 32)) as i16,
                    0,
                    80,
                    24,
                    176,
                    120,
                    80,
                    24,
                    0xffffffff,
                );
            } else {
                self.drawSprite(
                    156,
                    (44 + (self.i32(menu + field::RosterSetup_slot) * 32)) as i16,
                    0,
                    80,
                    24,
                    176,
                    120,
                    80,
                    24,
                    ((alpha as i32).wrapping_shl(24) | 0xffffff) as u32,
                );
            }
            self.memset(y, 0, 24);
            self.put_i32(y + 0, 44);
            self.put_i32(y + 4, 76);
            self.put_i32(y + 8, 108);
            self.put_i32(y + 12, 140);
            self.put_i32(y + 16, 172);
            self.put_i32(y + 20, 204);
            self.memset(colors, 0, 24);
            self.put_u32(colors + 0, 0xff8080ff);
            self.put_u32(colors + 4, 0xff80ffff);
            self.put_u32(colors + 8, 0xff80ffff);
            self.put_u32(colors + 12, 0xff80ffff);
            self.put_u32(colors + 16, 0x80ff80);
            self.put_u32(colors + 20, 0x80ff80);
            self.memset(offsets, 0, 24);
            self.put_i32(offsets + 0, -96);
            self.put_i32(offsets + 4, -46);
            self.put_i32(offsets + 8, -46);
            self.put_i32(offsets + 12, -46);
            self.put_i32(offsets + 16, -49);
            self.put_i32(offsets + 20, -49);
            self.bindTexture(76);
            i = 0;
            'cycle3: while i < 6 {
                id = self.u8((roster + field::StageCharacters_ids) + i) as i32;
                u = ((id + self.i32(offsets + i * 4)) / 10) * 96;
                v = ((id + self.i32(offsets + i * 4)) % 10) * 24;
                if i < 4 {
                    self.drawSprite(
                        160,
                        self.i32(y + i * 4) as i16,
                        0,
                        96,
                        24,
                        u as u16,
                        v as u16,
                        96,
                        24,
                        self.u32(colors + i * 4),
                    );
                } else {
                    self.drawSprite(
                        160,
                        self.i32(y + i * 4) as i16,
                        0,
                        96,
                        24,
                        u as u16,
                        v as u16,
                        96,
                        24,
                        ((alpha as i32).wrapping_shl(24) as u32) | self.u32(colors + i * 4),
                    );
                }
                i = i.wrapping_add(1);
            }
            if self.i32(menu + field::RosterSetup_step) == 0 {
                cursorY = 20 + (self.i32(menu + field::RosterSetup_slot) * 32);
                cursorX = 248;
                cursorX = cursorX
                    + self.i32(data::setupCursorX + self.i32(menu + field::RosterSetup_cursor) * 4);
                cursorY = cursorY
                    + self.i32(data::setupCursorY + self.i32(menu + field::RosterSetup_cursor) * 4);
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
                if self.i32(menu + field::RosterSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::RosterSetup_cursor,
                        self.i32(menu + field::RosterSetup_cursor).wrapping_sub(1),
                    );
                }
                self.drawSprite(
                    192,
                    (32.0f32 - self.f32(data::rosterArrow)) as i16,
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
                    (224.0f32 + self.f32(data::rosterArrow)) as i16,
                    0,
                    32,
                    16,
                    192,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
            }
        }
        let mut choice4 = self.i32(menu + field::RosterSetup_step);
        'cases4: loop {
            match choice4 {
                1 => {
                    self.memset(y2, 0, 36);
                    self.put_i32(y2 + 0, 20);
                    self.put_i32(y2 + 4, 44);
                    self.put_i32(y2 + 8, 68);
                    self.put_i32(y2 + 12, 92);
                    self.put_i32(y2 + 16, 116);
                    self.put_i32(y2 + 20, 140);
                    self.put_i32(y2 + 24, 164);
                    self.put_i32(y2 + 28, 188);
                    self.put_i32(y2 + 32, 212);
                    self.memset(opacity, 0, 36);
                    self.put_i32(opacity + 0, 51);
                    self.put_i32(opacity + 4, 102);
                    self.put_i32(opacity + 8, 153);
                    self.put_i32(opacity + 12, 204);
                    self.put_i32(opacity + 16, 255);
                    self.put_i32(opacity + 20, 204);
                    self.put_i32(opacity + 24, 153);
                    self.put_i32(opacity + 28, 102);
                    self.put_i32(opacity + 32, 51);
                    self.bindTexture(36);
                    self.drawSprite(308, 118, 0, 168, 24, 88, 216, 168, 24, 0xffffffff);
                    match self.i32(menu + field::RosterSetup_slot) {
                        0 => {
                            low = 96;
                            high = 137;
                            first = 0;
                        }
                        1 => {
                            low = 61;
                            high = 85;
                            first = 15;
                        }
                        2 => {
                            low = 61;
                            high = 85;
                            first = 15;
                        }
                        3 => {
                            low = 61;
                            high = 85;
                            first = 15;
                        }
                        4 => {
                            low = 91;
                            high = 95;
                            first = 42;
                        }
                        5 => {
                            low = 91;
                            high = 95;
                            first = 42;
                        }
                        _ => {}
                    }
                    self.bindTexture(76);
                    i = 0;
                    'cycle6: while i < 9 {
                        id = if ((i
                            + (self.u8((roster + field::StageCharacters_ids)
                                + self.i32(menu + field::RosterSetup_slot) * 1)
                                as i32))
                            - 4)
                            < low
                        {
                            (((i + (self.u8((roster + field::StageCharacters_ids)
                                + self.i32(menu + field::RosterSetup_slot) * 1)
                                as i32))
                                - 4)
                                + (high - low))
                                + 1
                        } else if ((i
                            + (self.u8((roster + field::StageCharacters_ids)
                                + self.i32(menu + field::RosterSetup_slot) * 1)
                                as i32))
                            - 4)
                            > high
                        {
                            (((i + (self.u8((roster + field::StageCharacters_ids)
                                + self.i32(menu + field::RosterSetup_slot) * 1)
                                as i32))
                                - 4)
                                - (high - low))
                                - 1
                        } else {
                            (i + (self.u8((roster + field::StageCharacters_ids)
                                + self.i32(menu + field::RosterSetup_slot) * 1)
                                as i32))
                                - 4
                        };
                        u = ((first + (id - low)) / 10) * 96;
                        v = ((first + (id - low)) % 10) * 24;
                        self.drawSprite(
                            320,
                            self.i32(y2 + i * 4) as i16,
                            0,
                            96,
                            24,
                            u as u16,
                            v as u16,
                            96,
                            24,
                            (self.i32(opacity + i * 4).wrapping_shl(24) | 0xffffff) as u32,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.bindTexture(36);
                    self.drawSprite(
                        320,
                        (80.0f32 - self.f32(data::rosterArrow)) as i16,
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
                        320,
                        (160.0f32 + self.f32(data::rosterArrow)) as i16,
                        0,
                        32,
                        16,
                        192,
                        16,
                        32,
                        16,
                        0xffffffff,
                    );
                    break 'cases4;
                    choice4 = 2;
                    continue 'cases4;
                }
                2 => {
                    self.bindTexture(36);
                    self.drawSprite(276, 118, 0, 168, 24, 88, 216, 168, 24, 0xffffffff);
                    self.memset(offsets2, 0, 24);
                    self.put_i32(offsets2 + 0, -96);
                    self.put_i32(offsets2 + 4, -46);
                    self.put_i32(offsets2 + 8, -46);
                    self.put_i32(offsets2 + 12, -46);
                    self.put_i32(offsets2 + 16, -49);
                    self.put_i32(offsets2 + 20, -49);
                    id = self.u8((roster + field::StageCharacters_ids)
                        + self.i32(menu + field::RosterSetup_slot) * 1)
                        as i32;
                    u = ((id + self.i32(offsets2 + self.i32(menu + field::RosterSetup_slot) * 4))
                        / 10)
                        * 96;
                    v = ((id + self.i32(offsets2 + self.i32(menu + field::RosterSetup_slot) * 4))
                        % 10)
                        * 24;
                    self.bindTexture(76);
                    self.drawSprite(288, 116, 0, 96, 24, u as u16, v as u16, 96, 24, 0xffffffff);
                    self.bindTexture(36);
                    self.drawSprite(288, 170, 0, 160, 16, 228, 64, 8, 16, 0xffffffff);
                    self.drawSprite(288, 194, 0, 160, 16, 228, 64, 8, 16, 0xffffffff);
                    self.drawSprite(288, 218, 0, 160, 16, 228, 64, 8, 16, 0xffffffff);
                    self.drawSprite(
                        288,
                        (156 + (self.i32(menu + field::RosterSetup_stat) * 24)) as i16,
                        0,
                        64,
                        24,
                        128,
                        96,
                        64,
                        24,
                        0xffffffff,
                    );
                    self.bindTexture(75);
                    self.drawSprite(288, 156, 0, 64, 24, 64, 0, 64, 24, 0xffffffff);
                    self.drawSprite(288, 180, 0, 64, 24, 64, 24, 64, 24, 0xffffffff);
                    self.drawSprite(288, 204, 0, 96, 24, 0, 72, 96, 24, 0xffffffff);
                    health2 = ((self.u8((roster + field::StageCharacters_healthPercent)
                        + self.i32(menu + field::RosterSetup_slot) * 1)
                        as i32) as f32)
                        / 200.0f32;
                    power2 = ((self.u8((roster + field::StageCharacters_powerPercent)
                        + self.i32(menu + field::RosterSetup_slot) * 1)
                        as i32) as f32)
                        / 200.0f32;
                    self.drawSprite(
                        352,
                        168,
                        0,
                        (96.0f32 * health2) as i16,
                        8,
                        8,
                        100,
                        (96.0f32 * health2) as u16,
                        8,
                        0xffffffff,
                    );
                    self.drawSprite(
                        352,
                        192,
                        0,
                        (96.0f32 * power2) as i16,
                        8,
                        8,
                        116,
                        (96.0f32 * power2) as u16,
                        8,
                        0xffffffff,
                    );
                    match self.i32(menu + field::RosterSetup_stat) {
                        0 => {
                            cursorY2 = 128;
                            cursorX2 = (352.0f32 + (96.0f32 * health2)) as i32;
                            cursorX2 = cursorX2
                                + self.i32(
                                    data::setupCursorX
                                        + self.i32(menu + field::RosterSetup_cursor) * 4,
                                );
                            cursorY2 = cursorY2
                                + self.i32(
                                    data::setupCursorY
                                        + self.i32(menu + field::RosterSetup_cursor) * 4,
                                );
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
                            if self.i32(menu + field::RosterSetup_cursor) != 0 {
                                self.put_i32(
                                    menu + field::RosterSetup_cursor,
                                    self.i32(menu + field::RosterSetup_cursor).wrapping_sub(1),
                                );
                            }
                        }
                        1 => {
                            cursorY3 = 152;
                            cursorX3 = (352.0f32 + (96.0f32 * power2)) as i32;
                            cursorX3 = cursorX3
                                + self.i32(
                                    data::setupCursorX
                                        + self.i32(menu + field::RosterSetup_cursor) * 4,
                                );
                            cursorY3 = cursorY3
                                + self.i32(
                                    data::setupCursorY
                                        + self.i32(menu + field::RosterSetup_cursor) * 4,
                                );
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
                            if self.i32(menu + field::RosterSetup_cursor) != 0 {
                                self.put_i32(
                                    menu + field::RosterSetup_cursor,
                                    self.i32(menu + field::RosterSetup_cursor).wrapping_sub(1),
                                );
                            }
                        }
                        2 => {
                            cursorY4 = 180;
                            cursorX4 = 380;
                            cursorX4 = cursorX4
                                + self.i32(
                                    data::setupCursorX
                                        + self.i32(menu + field::RosterSetup_cursor) * 4,
                                );
                            cursorY4 = cursorY4
                                + self.i32(
                                    data::setupCursorY
                                        + self.i32(menu + field::RosterSetup_cursor) * 4,
                                );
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
                            if self.i32(menu + field::RosterSetup_cursor) != 0 {
                                self.put_i32(
                                    menu + field::RosterSetup_cursor,
                                    self.i32(menu + field::RosterSetup_cursor).wrapping_sub(1),
                                );
                            }
                        }
                        _ => {}
                    }
                    self.drawRosterPercent(
                        340,
                        160,
                        self.u8((roster + field::StageCharacters_healthPercent)
                            + self.i32(menu + field::RosterSetup_slot) * 1)
                            as i32,
                        255,
                    );
                    self.drawRosterPercent(
                        340,
                        184,
                        self.u8((roster + field::StageCharacters_powerPercent)
                            + self.i32(menu + field::RosterSetup_slot) * 1)
                            as i32,
                        255,
                    );
                    self.bindTexture(36);
                    self.drawSprite(
                        304,
                        (140.0f32 - self.f32(data::rosterArrow)) as i16,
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
                        304,
                        (228.0f32 + self.f32(data::rosterArrow)) as i16,
                        0,
                        32,
                        16,
                        192,
                        16,
                        32,
                        16,
                        0xffffffff,
                    );
                    match self.i32(menu + field::RosterSetup_stat) {
                        0 => {
                            self.drawSprite(
                                (272.0f32 - self.f32(data::rosterArrow)) as i16,
                                152,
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
                                (448.0f32 + self.f32(data::rosterArrow)) as i16,
                                152,
                                0,
                                16,
                                32,
                                240,
                                0,
                                16,
                                32,
                                0xffffffff,
                            );
                        }
                        1 => {
                            self.drawSprite(
                                (272.0f32 - self.f32(data::rosterArrow)) as i16,
                                176,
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
                                (448.0f32 + self.f32(data::rosterArrow)) as i16,
                                176,
                                0,
                                16,
                                32,
                                240,
                                0,
                                16,
                                32,
                                0xffffffff,
                            );
                        }
                        _ => {}
                    }
                    break 'cases4;
                    choice4 = 3;
                    continue 'cases4;
                }
                3 => {
                    self.bindTexture(77);
                    self.drawSprite(
                        64,
                        48,
                        0,
                        416,
                        192,
                        0,
                        self.i32(menu + field::RosterSetup_scroll) as u16,
                        416,
                        192,
                        0xffffffff,
                    );
                    break 'cases4;
                }
                _ => {}
            }
            break;
        }
    }
}
