use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startExtras(&self, next: i32) {
        let menu: i32 = self.createTask(
            data::updateExtras,
            0x3a98,
            104,
            1,
            2,
            data::extrasName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::Extras_step, 0);
        self.put_i32(menu + field::Extras_next, next);
    }
    pub(crate) fn updateExtras(&self, task: i32) {
        let menu: i32 = task;
        let profile: i32 = data::profileData;
        let mut direction: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            direction = direction.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            direction = direction.wrapping_add(1);
        }
        match self.i32(menu + field::Extras_step) {
            0 => {
                self.put_i32(menu + field::Extras_loaded, 0);
                self.loadTextureGroup(
                    data::extrasTextures,
                    data::extrasArchive,
                    menu + field::Extras_loaded,
                );
                self.put_i32(
                    menu + field::Extras_step,
                    self.i32(menu + field::Extras_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i32(menu + field::Extras_loaded) != 0 {
                    self.put_i32(menu + field::Extras_step, 100);
                }
            }
            100 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.requestFade(5, 0x20000000);
                self.put_i32(
                    menu + field::Extras_step,
                    self.i32(menu + field::Extras_step).wrapping_add(1),
                );
                self.startMusic(data::extrasMusic, 0);
            }
            101 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(menu + field::Extras_step, 200);
                }
            }
            200 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    self.put_i32(menu + field::Extras_selection, 0);
                    if self.i32(menu + field::Extras_category) < 2 {
                        match self.i32(menu + field::Extras_category) {
                            0 => {
                                self.put_i32(menu + field::Extras_step, 300);
                            }
                            1 => {
                                self.put_i32(menu + field::Extras_step, 600);
                            }
                            _ => {}
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.i32(menu + field::Extras_category) == 2)
                        && (self.i8(profile + field::SaveProfile_storyComplete) != 0)
                    {
                        self.put_i32(menu + field::Extras_step, 800);
                        self.playSound(22, 4095, 4095);
                    } else if self.i32(menu + field::Extras_category) == 2 {
                        self.playSound(27, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::Extras_destination, 2);
                    self.put_i32(menu + field::Extras_step, 900);
                    self.playSound(84, 4095, 4095);
                } else if direction != 0 {
                    self.put_i32(
                        menu + field::Extras_category,
                        if (self.i32(menu + field::Extras_category) + direction) < 0 {
                            2
                        } else if (self.i32(menu + field::Extras_category) + direction) > 2 {
                            0
                        } else {
                            self.i32(menu + field::Extras_category) + direction
                        },
                    );
                    self.put_i32(menu + field::Extras_categoryFrame, 2);
                    self.playSound(21, 4095, 4095);
                }
            }
            300 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    if !(self.i32(menu + field::Extras_selection) != 0) {
                        self.put_i32(menu + field::Extras_step, 400);
                    } else {
                        self.put_i32(menu + field::Extras_step, 500);
                    }
                    self.playSound(22, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::Extras_step, 200);
                    self.playSound(84, 4095, 4095);
                } else if direction != 0 {
                    self.put_i32(
                        menu + field::Extras_selection,
                        if (self.i32(menu + field::Extras_selection) + direction) < 0 {
                            1
                        } else if (self.i32(menu + field::Extras_selection) + direction) > 1 {
                            0
                        } else {
                            self.i32(menu + field::Extras_selection) + direction
                        },
                    );
                    self.put_i32(menu + field::Extras_selectionFrame, 2);
                    self.playSound(21, 4095, 4095);
                }
            }
            400 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    menu + field::Extras_step,
                    self.i32(menu + field::Extras_step).wrapping_add(1),
                );
                self.stopMusic(1);
            }
            401 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(
                        menu + field::Extras_step,
                        self.i32(menu + field::Extras_step).wrapping_add(1),
                    );
                    self.startRanking(menu + field::Extras_loaded, 0, -1, -1, 1);
                }
            }
            402 => {
                if self.i32(menu + field::Extras_loaded) == 1 {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.requestFade(5, 0x20000000);
                    self.startMusic(data::extrasMusic, 0);
                    self.put_i32(menu + field::Extras_step, 300);
                }
                return;
            }
            500 => {
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::Extras_step, 300);
                    self.playSound(84, 4095, 4095);
                }
            }
            600 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    if !(self.i8((profile + field::SaveProfile_movies)
                        + self.i32(menu + field::Extras_selection) * 1)
                        != 0)
                    {
                        self.playSound(27, 4095, 4095);
                    } else {
                        self.put_i8(
                            data::movieRequest,
                            (self.i32(menu + field::Extras_selection) + 1) as i8,
                        );
                        self.playSound(22, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::Extras_step, 200);
                    self.playSound(84, 4095, 4095);
                } else if direction != 0 {
                    self.put_i32(
                        menu + field::Extras_selection,
                        if (self.i32(menu + field::Extras_selection) + direction) < 0 {
                            11
                        } else if (self.i32(menu + field::Extras_selection) + direction) > 11 {
                            0
                        } else {
                            self.i32(menu + field::Extras_selection) + direction
                        },
                    );
                    self.put_i32(menu + field::Extras_selectionFrame, 2);
                    self.playSound(21, 4095, 4095);
                }
            }
            700 => {
                if !(self.i16(data::movieBusy) != 0) {
                    self.put_i32(menu + field::Extras_step, 600);
                }
            }
            800 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    if (self.i32(menu + field::Extras_selection) == 1)
                        && !(self.i8((profile + field::SaveProfile_bonusClear) + 0) != 0)
                    {
                        self.playSound(27, 4095, 4095);
                    } else {
                        {
                            let place = data::missionRules;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.loadMissionStage(
                            menu + field::Extras_loaded,
                            self.i32(menu + field::Extras_selection) + 48,
                        );
                        self.put_i32(menu + field::Extras_step, 850);
                        self.playSound(22, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::Extras_step, 200);
                    self.playSound(84, 4095, 4095);
                } else if direction != 0 {
                    self.put_i32(
                        menu + field::Extras_selection,
                        if (self.i32(menu + field::Extras_selection) + direction) < 0 {
                            1
                        } else if (self.i32(menu + field::Extras_selection) + direction) > 1 {
                            0
                        } else {
                            self.i32(menu + field::Extras_selection) + direction
                        },
                    );
                    self.put_i32(menu + field::Extras_selectionFrame, 2);
                    self.playSound(21, 4095, 4095);
                }
            }
            850 => {
                if self.i32(menu + field::Extras_loaded) != 0 {
                    self.put_i32(menu + field::Extras_destination, 9);
                    self.put_i32(menu + field::Extras_step, 900);
                }
            }
            900 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    menu + field::Extras_step,
                    self.i32(menu + field::Extras_step).wrapping_add(1),
                );
                self.stopMusic(1);
            }
            901 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(menu + field::Extras_step, 999);
                }
            }
            999 => {
                self.freeTextureGroup(data::extrasTextures);
                self.put_i32(
                    self.i32(menu + field::Extras_next),
                    self.i32(menu + field::Extras_destination),
                );
                self.endTask(task);
            }
            _ => {}
        }
        self.drawExtras(menu);
    }
    pub(crate) fn drawRecordCount(&self, x: i32, y: i32, mut count: i32) {
        let locals = self.locals(16);
        let digits = locals.at(0);
        self.memset(digits, 0, 12);
        self.put_i32(digits + 0, 0);
        self.put_i32(digits + 0, count / 100);
        count = count % 100;
        self.put_i32(digits + 4, count / 10);
        self.put_i32(digits + 8, count % 10);
        self.setDepthMode(0, 0);
        self.bindTexture(157);
        self.setBlendMode(1);
        if self.i32(digits + 0) != 0 {
            self.drawSprite(
                x as i16,
                y as i16,
                0,
                16,
                24,
                (self.i32(digits + 0) * 16) as u16,
                160,
                16,
                24,
                0xffffffff,
            );
            self.drawSprite(
                (x + 12) as i16,
                y as i16,
                0,
                16,
                24,
                (self.i32(digits + 4) * 16) as u16,
                160,
                16,
                24,
                0xffffffff,
            );
            self.drawSprite(
                (x + 24) as i16,
                y as i16,
                0,
                16,
                24,
                (self.i32(digits + 8) * 16) as u16,
                160,
                16,
                24,
                0xffffffff,
            );
        } else if self.i32(digits + 4) != 0 {
            self.drawSprite(
                (x + 12) as i16,
                y as i16,
                0,
                16,
                24,
                (self.i32(digits + 4) * 16) as u16,
                160,
                16,
                24,
                0xffffffff,
            );
            self.drawSprite(
                (x + 24) as i16,
                y as i16,
                0,
                16,
                24,
                (self.i32(digits + 8) * 16) as u16,
                160,
                16,
                24,
                0xffffffff,
            );
        } else {
            self.drawSprite(
                (x + 24) as i16,
                y as i16,
                0,
                16,
                24,
                (self.i32(digits + 8) * 16) as u16,
                160,
                16,
                24,
                0xffffffff,
            );
        }
    }
    pub(crate) fn drawExtras(&self, menu: i32) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut percent: i32 = 0;
        let mut previous: i32 = 0;
        let mut next: i32 = 0;
        let mut current: i32 = 0;
        let profile: i32 = data::profileData;
        self.put_f32(
            data::extrasArrow,
            if (0.25f32 + self.f32(data::extrasArrow)) < 0.0f32 {
                4.0f32
            } else if (0.25f32 + self.f32(data::extrasArrow)) > 4.0f32 {
                0.0f32
            } else {
                0.25f32 + self.f32(data::extrasArrow)
            },
        );
        self.put_i32(
            menu + field::Extras_alpha,
            (255.0f32 * ((1.0f32 + self.f32(menu + field::Extras_phase).sin()) / 2.0f32)) as i32,
        );
        self.put_f32(
            menu + field::Extras_phase,
            self.wrapAngle(
                (8.0f32 * 0.01745329238474369f32) + self.f32(menu + field::Extras_phase),
            ),
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(159);
        self.drawSprite(0, 0, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        self.drawRectangle(0, 256, 0, 480, 272, 0xff000000);
        self.bindTexture(157);
        if self.i32(menu + field::Extras_step) != 500 {
            self.drawSprite(112, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
            self.drawSprite(144, 248, 0, 64, 16, 64, 64, 64, 16, 0xffffffff);
            self.drawSprite(272, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
            self.drawSprite(304, 248, 0, 64, 16, 64, 80, 64, 16, 0xffffffff);
        } else {
            self.drawSprite(192, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
            self.drawSprite(224, 248, 0, 64, 16, 64, 80, 64, 16, 0xffffffff);
        }
        match self.i32(menu + field::Extras_step) {
            300 => {
                self.bindTexture(157);
                self.drawSprite(
                    160,
                    (96 + (self.i32(menu + field::Extras_selection) * 48)) as i16,
                    0,
                    160,
                    32,
                    352,
                    128,
                    160,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    (160 + 2) as i16,
                    (96 + 2) as i16,
                    0,
                    160,
                    32,
                    352,
                    0,
                    160,
                    32,
                    0xff000000,
                );
                self.drawSprite(160, 96, 0, 160, 32, 352, 0, 160, 32, 0xffffffff);
                self.drawSprite(
                    (160 + 2) as i16,
                    (144 + 2) as i16,
                    0,
                    160,
                    32,
                    352,
                    32,
                    160,
                    32,
                    0xff000000,
                );
                self.drawSprite(160, 144, 0, 160, 32, 352, 32, 160, 32, 0xffffffff);
                self.drawSprite(
                    224,
                    (72.0f32 - self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (184.0f32 + self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                y = 72 + (self.i32(menu + field::Extras_selection) * 48);
                x = 312;
                x = x + self
                    .i32(data::extrasCursorX + self.i32(menu + field::Extras_selectionFrame) * 4);
                y = y + self
                    .i32(data::extrasCursorY + self.i32(menu + field::Extras_selectionFrame) * 4);
                self.bindTexture(157);
                self.drawSprite(x as i16, y as i16, 0, 32, 48, 176, 144, 32, 48, 0xffffffff);
                if self.i32(menu + field::Extras_selectionFrame) != 0 {
                    self.put_i32(
                        menu + field::Extras_selectionFrame,
                        self.i32(menu + field::Extras_selectionFrame)
                            .wrapping_sub(1),
                    );
                }
            }
            400 => {}
            500 => {
                percent = 0;
                self.bindTexture(157);
                self.drawSprite(160, 0, 0, 160, 48, 352, 208, 160, 48, 0xffffffff);
                self.drawSprite(288, 96, 0, 160, 32, 352, 128, 160, 32, 0xffffffff);
                self.drawSprite(288, 200, 0, 160, 32, 352, 128, 160, 32, 0xffffffff);
                self.drawSprite(64, 48, 0, 128, 24, 0, 96, 128, 24, 0xffffffff);
                self.drawSprite(64, 152, 0, 128, 24, 0, 120, 128, 24, 0xffffffff);
                self.drawSprite(224, 48, 0, 64, 24, 128, 0, 64, 24, 0xffffffff);
                self.drawSprite(224, 72, 0, 64, 24, 128, 24, 64, 24, 0xffffffff);
                self.drawSprite(224, 96, 0, 64, 24, 128, 48, 64, 24, 0xffffffff);
                self.drawSprite(
                    (288 + 2) as i16,
                    (96 + 2) as i16,
                    0,
                    64,
                    24,
                    192,
                    72,
                    64,
                    24,
                    0xff000000,
                );
                self.drawSprite(288, 96, 0, 64, 24, 192, 72, 64, 24, 0xffffffff);
                self.drawSprite(
                    (400 + 2) as i16,
                    (96 + 2) as i16,
                    0,
                    64,
                    24,
                    192,
                    48,
                    64,
                    24,
                    0xff000000,
                );
                self.drawSprite(400, 96, 0, 64, 24, 192, 48, 64, 24, 0xffffffff);
                self.drawSprite(224, 152, 0, 64, 24, 128, 72, 64, 24, 0xffffffff);
                self.drawSprite(224, 176, 0, 64, 24, 192, 0, 64, 24, 0xffffffff);
                self.drawSprite(224, 200, 0, 64, 24, 192, 24, 64, 24, 0xffffffff);
                self.drawSprite(
                    (288 + 2) as i16,
                    (200 + 2) as i16,
                    0,
                    64,
                    24,
                    192,
                    96,
                    64,
                    24,
                    0xff000000,
                );
                self.drawSprite(288, 200, 0, 64, 24, 192, 96, 64, 24, 0xffffffff);
                self.drawSprite(
                    (400 + 2) as i16,
                    (200 + 2) as i16,
                    0,
                    64,
                    24,
                    192,
                    48,
                    64,
                    24,
                    0xff000000,
                );
                self.drawSprite(400, 200, 0, 64, 24, 192, 48, 64, 24, 0xffffffff);
                self.drawSprite(382, 96, 0, 16, 24, 160, 160, 16, 24, 0xffffffff);
                self.drawSprite(382, 200, 0, 16, 24, 160, 160, 16, 24, 0xffffffff);
                self.drawRecordCount(192, 48, self.i32(profile + field::SaveProfile_versusWins));
                self.drawRecordCount(192, 72, self.i32(profile + field::SaveProfile_versusLosses));
                self.drawRecordCount(
                    192,
                    96,
                    (self.i32(data::profileData + field::SaveProfile_versusMatches)
                        - self.i32(data::profileData + field::SaveProfile_versusWins))
                        - self.i32(data::profileData + field::SaveProfile_versusLosses),
                );
                if (self.i32(profile + field::SaveProfile_versusMatches)
                    - ((self.i32(data::profileData + field::SaveProfile_versusMatches)
                        - self.i32(data::profileData + field::SaveProfile_versusWins))
                        - self.i32(data::profileData + field::SaveProfile_versusLosses)))
                    != 0
                {
                    percent = (self.i32(profile + field::SaveProfile_versusWins) * 100)
                        / (self.i32(profile + field::SaveProfile_versusMatches)
                            - ((self.i32(data::profileData + field::SaveProfile_versusMatches)
                                - self.i32(data::profileData + field::SaveProfile_versusWins))
                                - self.i32(data::profileData + field::SaveProfile_versusLosses)));
                }
                self.drawRecordCount(352, 96, percent);
                if (self.i32(profile + field::SaveProfile_versusMatches)
                    - ((self.i32(data::profileData + field::SaveProfile_versusMatches)
                        - self.i32(data::profileData + field::SaveProfile_versusWins))
                        - self.i32(data::profileData + field::SaveProfile_versusLosses)))
                    != 0
                {
                    percent = ((self.i32(profile + field::SaveProfile_versusWins) * 1000)
                        / (self.i32(profile + field::SaveProfile_versusMatches)
                            - ((self.i32(data::profileData + field::SaveProfile_versusMatches)
                                - self.i32(data::profileData + field::SaveProfile_versusWins))
                                - self.i32(data::profileData + field::SaveProfile_versusLosses))))
                        % 10;
                }
                self.drawRecordCount(368, 96, percent);
                self.drawRecordCount(
                    192,
                    152,
                    self.i32(profile + field::SaveProfile_coopAttempts),
                );
                self.drawRecordCount(192, 176, self.i32(profile + field::SaveProfile_coopClears));
                self.drawRecordCount(
                    192,
                    200,
                    self.i32(profile + field::SaveProfile_coopAttempts)
                        - self.i32(profile + field::SaveProfile_coopClears),
                );
                percent = 0;
                if self.i32(profile + field::SaveProfile_coopAttempts) != 0 {
                    percent = (self.i32(profile + field::SaveProfile_coopClears) * 100)
                        / self.i32(profile + field::SaveProfile_coopAttempts);
                }
                self.drawRecordCount(352, 200, percent);
                if self.i32(profile + field::SaveProfile_coopAttempts) != 0 {
                    percent = ((self.i32(profile + field::SaveProfile_coopClears) * 1000)
                        / self.i32(profile + field::SaveProfile_coopAttempts))
                        % 10;
                }
                self.drawRecordCount(368, 200, percent);
            }
            600 => {
                previous = if (self.i32(menu + field::Extras_selection) - 1) < 0 {
                    11
                } else if (self.i32(menu + field::Extras_selection) - 1) > 11 {
                    0
                } else {
                    self.i32(menu + field::Extras_selection) - 1
                };
                next = if (self.i32(menu + field::Extras_selection) + 1) < 0 {
                    11
                } else if (self.i32(menu + field::Extras_selection) + 1) > 11 {
                    0
                } else {
                    self.i32(menu + field::Extras_selection) + 1
                };
                current = self.i32(menu + field::Extras_selection);
                if !(self.i8((profile + field::SaveProfile_movies) + previous) != 0) {
                    previous = 12;
                }
                if !(self.i8((profile + field::SaveProfile_movies) + next) != 0) {
                    next = 12;
                }
                if !(self.i8((profile + field::SaveProfile_movies) + current) != 0) {
                    current = 12;
                }
                self.bindTexture(160 + previous);
                self.drawSprite(296, 32, 0, 160, 86, 0, 0, 240, 128, 0x7fffffff);
                self.bindTexture(160 + next);
                self.drawSprite(120, 154, 0, 160, 86, 0, 0, 240, 128, 0x7fffffff);
                self.bindTexture(157);
                self.drawSprite(152, 56, 0, 16, 16, 256, 208, 16, 16, 0xffffffff);
                self.drawSprite(
                    168,
                    56,
                    0,
                    240,
                    16,
                    (256 + 16) as u16,
                    208,
                    16,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    408,
                    56,
                    0,
                    16,
                    16,
                    (256 + 32) as u16,
                    208,
                    16,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    408,
                    72,
                    0,
                    16,
                    128,
                    (256 + 32) as u16,
                    224,
                    16,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    408,
                    200,
                    0,
                    16,
                    16,
                    (256 + 32) as u16,
                    240,
                    16,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    168,
                    200,
                    0,
                    240,
                    16,
                    (256 + 16) as u16,
                    240,
                    16,
                    16,
                    0xffffffff,
                );
                self.drawSprite(152, 200, 0, 16, 16, 256, 240, 16, 16, 0xffffffff);
                self.drawSprite(152, 72, 0, 16, 128, 256, 224, 16, 16, 0xffffffff);
                self.drawSprite(
                    152,
                    56,
                    0,
                    16,
                    16,
                    304,
                    208,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    168,
                    56,
                    0,
                    240,
                    16,
                    (304 + 16) as u16,
                    208,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    408,
                    56,
                    0,
                    16,
                    16,
                    (304 + 32) as u16,
                    208,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    408,
                    72,
                    0,
                    16,
                    128,
                    (304 + 32) as u16,
                    224,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    408,
                    200,
                    0,
                    16,
                    16,
                    (304 + 32) as u16,
                    240,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    168,
                    200,
                    0,
                    240,
                    16,
                    (304 + 16) as u16,
                    240,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    152,
                    200,
                    0,
                    16,
                    16,
                    304,
                    240,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    152,
                    72,
                    0,
                    16,
                    128,
                    304,
                    224,
                    16,
                    16,
                    (self.i32(menu + field::Extras_alpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.bindTexture(160 + current);
                self.drawSprite(168, 72, 0, 240, 128, 0, 0, 240, 128, 0xffffffff);
                self.bindTexture(157);
                self.drawSprite(
                    272,
                    (48.0f32 - self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    272,
                    (208.0f32 + self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
            }
            800 => {
                self.bindTexture(157);
                self.drawSprite(
                    160,
                    (96 + (self.i32(menu + field::Extras_selection) * 48)) as i16,
                    0,
                    160,
                    32,
                    352,
                    128,
                    160,
                    32,
                    0xffffffff,
                );
                self.drawSprite(
                    (160 + 2) as i16,
                    (96 + 2) as i16,
                    0,
                    160,
                    32,
                    352,
                    64,
                    160,
                    32,
                    0xff000000,
                );
                self.drawSprite(160, 96, 0, 160, 32, 352, 64, 160, 32, 0xffffffff);
                if self.i8((profile + field::SaveProfile_bonusClear) + 0) != 0 {
                    self.drawSprite(
                        (160 + 2) as i16,
                        (144 + 2) as i16,
                        0,
                        160,
                        32,
                        352,
                        96,
                        160,
                        32,
                        0xff000000,
                    );
                    self.drawSprite(160, 144, 0, 160, 32, 352, 96, 160, 32, 0xffffffff);
                } else {
                    self.drawSprite(
                        (192 + 2) as i16,
                        (144 + 2) as i16,
                        0,
                        96,
                        32,
                        264,
                        96,
                        96,
                        32,
                        0xff000000,
                    );
                    self.drawSprite(192, 144, 0, 96, 32, 264, 96, 96, 32, 0xffffffff);
                }
                self.drawSprite(
                    224,
                    (72.0f32 - self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (184.0f32 + self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                y = 72 + (self.i32(menu + field::Extras_selection) * 48);
                x = 312;
                x = x + self
                    .i32(data::extrasCursorX + self.i32(menu + field::Extras_selectionFrame) * 4);
                y = y + self
                    .i32(data::extrasCursorY + self.i32(menu + field::Extras_selectionFrame) * 4);
                self.bindTexture(157);
                self.drawSprite(x as i16, y as i16, 0, 32, 48, 176, 144, 32, 48, 0xffffffff);
                if self.i32(menu + field::Extras_selectionFrame) != 0 {
                    self.put_i32(
                        menu + field::Extras_selectionFrame,
                        self.i32(menu + field::Extras_selectionFrame)
                            .wrapping_sub(1),
                    );
                }
            }
            _ => {}
        }
        if self.i32(menu + field::Extras_step) != 500 {
            self.bindTexture(157);
            self.drawSprite(160, 0, 0, 160, 48, 352, 160, 160, 48, 0xffffffff);
            self.drawSprite(
                0,
                (32 + (self.i32(menu + field::Extras_category) * 40)) as i16,
                0,
                96,
                32,
                256,
                128,
                96,
                32,
                0xffffffff,
            );
            self.drawSprite(
                (0 + 2) as i16,
                (32 + 2) as i16,
                0,
                96,
                32,
                256,
                0,
                96,
                32,
                0xff000000,
            );
            self.drawSprite(0, 32, 0, 96, 32, 256, 0, 96, 32, 0xffffffff);
            self.drawSprite(
                (0 + 2) as i16,
                (72 + 2) as i16,
                0,
                96,
                32,
                256,
                32,
                96,
                32,
                0xff000000,
            );
            self.drawSprite(0, 72, 0, 96, 32, 256, 32, 96, 32, 0xffffffff);
            if self.i8(profile + field::SaveProfile_storyComplete) != 0 {
                self.drawSprite(
                    (0 + 2) as i16,
                    (112 + 2) as i16,
                    0,
                    96,
                    32,
                    256,
                    64,
                    96,
                    32,
                    0xff000000,
                );
                self.drawSprite(0, 112, 0, 96, 32, 256, 64, 96, 32, 0xffffffff);
            } else {
                self.drawSprite(
                    (0 + 2) as i16,
                    (112 + 2) as i16,
                    0,
                    96,
                    32,
                    256,
                    96,
                    96,
                    32,
                    0xff000000,
                );
                self.drawSprite(0, 112, 0, 96, 32, 256, 96, 96, 32, 0xffffffff);
            }
            if self.i32(menu + field::Extras_step) == 200 {
                self.drawSprite(40, 171, 0, 32, 64, 0, 192, 32, 64, 0xffffffff);
                self.drawSprite(72, 171, 0, 336, 64, 32, 192, 192, 64, 0xffffffff);
                self.drawSprite(408, 171, 0, 32, 64, 224, 192, 32, 64, 0xffffffff);
                self.drawSprite(
                    32,
                    (8.0f32 - self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    0,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    32,
                    (152.0f32 + self.f32(data::extrasArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                y = 16 + (self.i32(menu + field::Extras_category) * 40);
                x = 80;
                x = x + self
                    .i32(data::extrasCursorX + self.i32(menu + field::Extras_categoryFrame) * 4);
                y = y + self
                    .i32(data::extrasCursorY + self.i32(menu + field::Extras_categoryFrame) * 4);
                self.bindTexture(157);
                self.drawSprite(x as i16, y as i16, 0, 32, 48, 176, 144, 32, 48, 0xffffffff);
                if self.i32(menu + field::Extras_categoryFrame) != 0 {
                    self.put_i32(
                        menu + field::Extras_categoryFrame,
                        self.i32(menu + field::Extras_categoryFrame).wrapping_sub(1),
                    );
                }
                self.bindTexture(158);
                if (self.i32(menu + field::Extras_category) == 2)
                    && !(self.i8(profile + field::SaveProfile_storyComplete) != 0)
                {
                    self.drawSprite(48, 184, 0, 384, 32, 0, 96, 384, 32, 0xff000000);
                } else {
                    self.drawSprite(
                        48,
                        184,
                        0,
                        384,
                        32,
                        0,
                        (self.i32(menu + field::Extras_category) * 32) as u16,
                        384,
                        32,
                        0xff000000,
                    );
                }
            }
        }
    }
}
