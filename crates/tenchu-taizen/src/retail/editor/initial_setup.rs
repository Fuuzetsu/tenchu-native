use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawSetupControls(
        &self,
        confirm: i32,
        confirmText: i32,
        back: i32,
        backText: i32,
        select: i32,
        selectText: i32,
        start: i32,
        startText: i32,
    ) {
        if confirm == 1 {
            self.drawSprite(48, 240, 0, 32, 32, 128, 0, 32, 32, 0xffffffff);
        }
        if confirmText == 1 {
            self.drawSprite(80, 248, 0, 64, 16, 0, 0, 64, 16, 0xffffffff);
        }
        if back == 1 {
            self.drawSprite(144, 240, 0, 32, 32, 160, 0, 32, 32, 0xffffffff);
        }
        if backText == 1 {
            self.drawSprite(176, 248, 0, 64, 16, 0, 48, 64, 16, 0xffffffff);
        }
        if select == 1 {
            self.drawSprite(240, 240, 0, 32, 32, 128, 64, 32, 32, 0xffffffff);
        }
        if selectText == 1 {
            self.drawSprite(272, 248, 0, 64, 16, 0, 176, 64, 16, 0xffffffff);
        }
        if start == 1 {
            self.drawSprite(336, 240, 0, 32, 32, 160, 64, 32, 32, 0xffffffff);
        }
        if startText == 1 {
            self.drawSprite(368, 248, 0, 64, 16, 0, 192, 64, 16, 0xffffffff);
        }
    }
    pub(crate) fn startInitialSetup(&self, next: i32) {
        let menu: i32 = self.createTask(
            data::updateInitialSetup,
            0x7fbc,
            9200,
            1,
            2,
            data::initialSetupName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::InitialSetup_next, next);
        self.initNarrationSetup(menu + field::InitialSetup_narration);
        self.put_i32(
            (menu + field::InitialSetup_roster) + field::RosterSetup_portraitLoaded,
            1,
        );
        self.put_i32(
            (menu + field::InitialSetup_roster) + field::RosterSetup_lastPortrait,
            -1,
        );
    }
    pub(crate) fn updateInitialSetup(&self, task: i32) {
        let mut result: i32 = 0;
        let menu: i32 = task;
        let stage: i32 = data::currentStage;
        let mut move_: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            move_ = move_.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            move_ = move_.wrapping_add(1);
        }
        match self.i32(menu + field::InitialSetup_step) {
            0 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) | 0x1000000);
                };
                self.put_i32(menu + field::InitialSetup_result, 0);
                self.loadTextureGroup(
                    data::initialSetupTextures,
                    data::initialSetupArchive,
                    menu + field::InitialSetup_result,
                );
                self.put_i32(
                    menu + field::InitialSetup_step,
                    self.i32(menu + field::InitialSetup_step).wrapping_add(1),
                );
                return;
            }
            1 => {
                if self.i32(menu + field::InitialSetup_result) != 0 {
                    self.put_i32(menu + field::InitialSetup_step, 100);
                }
                return;
            }
            100 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.requestFade(5, 0x20000000);
                self.put_i32(
                    menu + field::InitialSetup_step,
                    self.i32(menu + field::InitialSetup_step).wrapping_add(1),
                );
                self.startMusic(0x330ce0, 0);
            }
            101 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(menu + field::InitialSetup_step, 200);
                }
            }
            200 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    if (self.i32(menu + field::InitialSetup_selection) == 2)
                        && (self.i8(stage + field::MissionStage_gameMode) != 0)
                    {
                        self.playSound(27, 4095, 4095);
                    } else {
                        self.put_i32(menu + field::InitialSetup_step, 300);
                        if self.i32(menu + field::InitialSetup_selection) == 4 {
                            self.put_i32(menu + field::InitialSetup_step, 400);
                        }
                        self.playSound(22, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::InitialSetup_choice, 1);
                    self.put_i32(menu + field::InitialSetup_step, 500);
                    self.playSound(84, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 8) != 0 {
                    if !(self.i8(stage + field::MissionStage_mapReady) != 0) {
                        self.put_i8(stage + field::MissionStage_mapReady, 1);
                        self.prepareMap();
                    }
                    self.put_i32(menu + field::InitialSetup_destination, 8);
                    self.put_i32(menu + field::InitialSetup_step, 900);
                    self.playSound(22, 4095, 4095);
                } else if move_ != 0 {
                    self.put_i32(menu + field::InitialSetup_cursor, 2);
                    self.put_i32(
                        menu + field::InitialSetup_selection,
                        if (self.i32(menu + field::InitialSetup_selection) + move_) < 0 {
                            (self.i32(menu + field::InitialSetup_selection) + move_) + 5
                        } else if (self.i32(menu + field::InitialSetup_selection) + move_) > 4 {
                            (self.i32(menu + field::InitialSetup_selection) + move_) - 5
                        } else {
                            self.i32(menu + field::InitialSetup_selection) + move_
                        },
                    );
                    self.playSound(21, 4095, 4095);
                }
            }
            300 => {
                result = 0;
                match self.i32(menu + field::InitialSetup_selection) {
                    0 => result = self.updateRuleSetup(menu + field::InitialSetup_rules),
                    1 => {
                        result = self.updateRosterSetup(menu + field::InitialSetup_roster);
                    }
                    2 => {
                        result = self.updateNarrationSetup(menu + field::InitialSetup_narration);
                    }
                    3 => result = self.updateItemSetup(menu + field::InitialSetup_items),
                    _ => {}
                }
                if result == 1 {
                    self.put_i32(menu + field::InitialSetup_step, 200);
                } else if result == 2 {
                    return;
                } else if result == 3 {
                    if !(self.i8(stage + field::MissionStage_mapReady) != 0) {
                        self.put_i8(stage + field::MissionStage_mapReady, 1);
                        self.prepareMap();
                    }
                    self.put_i32(menu + field::InitialSetup_destination, 8);
                    self.put_i32(menu + field::InitialSetup_step, 900);
                }
            }
            400 => {
                if !(self.i8(stage + field::MissionStage_mapReady) != 0) {
                    self.put_i8(stage + field::MissionStage_mapReady, 1);
                    self.put_i32(menu + field::InitialSetup_newMap, 1);
                    self.prepareMap();
                }
                self.startSaveTask(6, 0, menu + field::InitialSetup_result);
                self.put_i32(
                    menu + field::InitialSetup_step,
                    self.i32(menu + field::InitialSetup_step).wrapping_add(1),
                );
            }
            401 => {
                if self.i32(menu + field::InitialSetup_result) != 0 {
                    if self.i32(menu + field::InitialSetup_newMap) != 0 {
                        if self.i32(menu + field::InitialSetup_result) != 1 {
                            self.put_i8(stage + field::MissionStage_mapReady, 0);
                        }
                        self.put_i32(menu + field::InitialSetup_newMap, 0);
                    }
                    self.put_i32(menu + field::InitialSetup_step, 200);
                }
            }
            500 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    if !(self.i32(menu + field::InitialSetup_choice) != 0) {
                        self.put_i32(menu + field::InitialSetup_destination, 4);
                        self.put_i32(
                            menu + field::InitialSetup_step,
                            self.i32(menu + field::InitialSetup_step).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(menu + field::InitialSetup_step, 200);
                    }
                    self.playSound(22, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::InitialSetup_step, 200);
                    self.playSound(84, 4095, 4095);
                } else if move_ != 0 {
                    self.put_i32(menu + field::InitialSetup_cursor, 2);
                    self.put_i32(
                        menu + field::InitialSetup_choice,
                        if (self.i32(menu + field::InitialSetup_choice) + move_) < 0 {
                            1
                        } else if (self.i32(menu + field::InitialSetup_choice) + move_) > 1 {
                            0
                        } else {
                            self.i32(menu + field::InitialSetup_choice) + move_
                        },
                    );
                    self.playSound(21, 4095, 4095);
                }
            }
            501 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    self.playSound(22, 4095, 4095);
                    if !(self.i32(menu + field::InitialSetup_choice) != 0) {
                        if !(self.i8(stage + field::MissionStage_mapReady) != 0) {
                            self.put_i8(stage + field::MissionStage_mapReady, 1);
                            self.prepareMap();
                        }
                        self.startSaveTask(6, 0, menu + field::InitialSetup_result);
                        self.put_i32(
                            menu + field::InitialSetup_step,
                            self.i32(menu + field::InitialSetup_step).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(menu + field::InitialSetup_step, 900);
                    }
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::InitialSetup_step, 900);
                    self.playSound(84, 4095, 4095);
                } else if move_ != 0 {
                    self.put_i32(menu + field::InitialSetup_cursor, 2);
                    self.put_i32(
                        menu + field::InitialSetup_choice,
                        if (self.i32(menu + field::InitialSetup_choice) + move_) < 0 {
                            1
                        } else if (self.i32(menu + field::InitialSetup_choice) + move_) > 1 {
                            0
                        } else {
                            self.i32(menu + field::InitialSetup_choice) + move_
                        },
                    );
                    self.playSound(21, 4095, 4095);
                }
            }
            502 => {
                if self.i32(menu + field::InitialSetup_result) == 1 {
                    self.put_i32(menu + field::InitialSetup_step, 900);
                } else if self.i32(menu + field::InitialSetup_result) != 0 {
                    self.put_i32(menu + field::InitialSetup_step, 200);
                }
            }
            900 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    menu + field::InitialSetup_step,
                    self.i32(menu + field::InitialSetup_step).wrapping_add(1),
                );
                self.stopMusic(1);
            }
            901 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(menu + field::InitialSetup_step, 999);
                }
            }
            999 => {
                self.freeTextureGroup(data::initialSetupTextures);
                self.put_i32(
                    self.i32(menu + field::InitialSetup_next),
                    self.i32(menu + field::InitialSetup_destination),
                );
                self.endTask(task);
                return;
            }
            _ => {}
        }
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(31);
        self.drawSprite(0, 0, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        self.drawRectangle(0, 256, 0, 480, 272, 0xff000000);
        if self.i32(menu + field::InitialSetup_step) == 300 {
            match self.i32(menu + field::InitialSetup_selection) {
                0 => {
                    self.drawRuleSetup(menu + field::InitialSetup_rules);
                }
                1 => {
                    self.drawRosterSetup(menu + field::InitialSetup_roster);
                }
                2 => {
                    self.drawNarrationSetup(menu + field::InitialSetup_narration);
                }
                3 => {
                    self.drawItemSetup(menu + field::InitialSetup_items);
                }
                _ => {}
            }
        }
        self.drawInitialSetup(menu);
    }
    pub(crate) fn drawInitialSetup(&self, menu: i32) {
        let mut i: i32 = 0;
        let mut cursorX: i32 = 0;
        let mut cursorY: i32 = 0;
        let mut cursorX2: i32 = 0;
        let mut cursorY2: i32 = 0;
        let stage: i32 = data::currentStage;
        self.put_f32(
            data::setupArrow,
            if (self.f32(data::setupArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::setupArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::setupArrow) + 0.25f32
            },
        );
        self.bindTexture(36);
        self.drawSprite(184, 0, 0, 112, 40, 144, 176, 112, 40, 0xffffffff);
        self.bindTexture(36);
        i = 0;
        'cycle1: while i < 5 {
            if i == self.i32(menu + field::InitialSetup_selection) {
                self.drawSprite(
                    0,
                    (36 + (i * 32)) as i16,
                    0,
                    64,
                    24,
                    128,
                    96,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    0,
                    (36 + (i * 32)) as i16,
                    0,
                    64,
                    24,
                    64,
                    (i * 24) as u16,
                    64,
                    24,
                    0xffffffff,
                );
                if self.i32(menu + field::InitialSetup_step) == 200 {
                    cursorY = 12 + (self.i32(menu + field::InitialSetup_selection) * 32);
                    cursorX = 56;
                    cursorX = cursorX
                        + self.i32(
                            data::setupCursorX + self.i32(menu + field::InitialSetup_cursor) * 4,
                        );
                    cursorY = cursorY
                        + self.i32(
                            data::setupCursorY + self.i32(menu + field::InitialSetup_cursor) * 4,
                        );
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
                    if self.i32(menu + field::InitialSetup_cursor) != 0 {
                        self.put_i32(
                            menu + field::InitialSetup_cursor,
                            self.i32(menu + field::InitialSetup_cursor).wrapping_sub(1),
                        );
                    }
                }
            } else {
                self.drawSprite(
                    0,
                    (36 + (i * 32)) as i16,
                    0,
                    64,
                    24,
                    64,
                    (i * 24) as u16,
                    64,
                    24,
                    0xff9f9f9f,
                );
            }
            i = i.wrapping_add(1);
        }
        if self.i8(stage + field::MissionStage_gameMode) != 0 {
            self.drawSprite(0, 96, 0, 80, 32, 176, 144, 80, 32, 0xffffffff);
        }
        if self.i32(menu + field::InitialSetup_step) == 200 {
            self.put_i32(
                menu + field::InitialSetup_helpAlpha,
                if (self.i32(menu + field::InitialSetup_helpAlpha) + 32) < 0 {
                    0
                } else if (self.i32(menu + field::InitialSetup_helpAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(menu + field::InitialSetup_helpAlpha) + 32
                },
            );
        } else {
            self.put_i32(
                menu + field::InitialSetup_helpAlpha,
                if (self.i32(menu + field::InitialSetup_helpAlpha) - 32) < 0 {
                    0
                } else if (self.i32(menu + field::InitialSetup_helpAlpha) - 32) > 255 {
                    255
                } else {
                    self.i32(menu + field::InitialSetup_helpAlpha) - 32
                },
            );
        }
        self.bindTexture(37);
        self.drawSprite(
            53,
            170,
            0,
            208,
            64,
            16,
            0,
            208,
            64,
            (self
                .i32(menu + field::InitialSetup_helpAlpha)
                .wrapping_shl(24)
                | 0xffffff) as u32,
        );
        self.drawSprite(
            261,
            170,
            0,
            208,
            64,
            32,
            64,
            208,
            64,
            (self
                .i32(menu + field::InitialSetup_helpAlpha)
                .wrapping_shl(24)
                | 0xffffff) as u32,
        );
        self.setBlendMode(3);
        self.drawSprite(
            152,
            192,
            0,
            224,
            16,
            16,
            (128 + (self.i32(menu + field::InitialSetup_selection) * 16)) as u16,
            224,
            16,
            (self
                .i32(menu + field::InitialSetup_helpAlpha)
                .wrapping_shl(24)
                | 0xffffff) as u32,
        );
        self.setBlendMode(1);
        if self.i32(menu + field::InitialSetup_step) == 200 {
            self.bindTexture(36);
            self.drawSetupControls(1, 1, 1, 1, 0, 0, 1, 1);
            self.drawSprite(
                11,
                (16.0f32 - self.f32(data::setupArrow)) as i16,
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
                11,
                (192.0f32 + self.f32(data::setupArrow)) as i16,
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
        match self.i32(menu + field::InitialSetup_step) {
            500 | 501 => {
                self.bindTexture(79);
                self.drawSprite(0, 0, 0, 480, 272, 216, 8, 32, 32, 0xffffffff);
                self.drawSprite(112, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
                self.drawSprite(272, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
                self.drawSprite(144, 248, 0, 64, 16, 64, 32, 64, 16, 0xffffffff);
                self.drawSprite(304, 248, 0, 64, 16, 64, 48, 64, 16, 0xffffffff);
                if self.i32(menu + field::InitialSetup_step) == 500 {
                    self.drawSprite(112, 70, 0, 256, 24, 0, 76, 256, 24, 0xffffffff);
                } else {
                    self.drawSprite(112, 70, 0, 256, 24, 0, 100, 256, 24, 0xffffffff);
                }
                self.drawSprite(192, 132, 0, 96, 96, 160, 0, 48, 48, 0xffffffff);
                self.drawSprite(
                    208,
                    (152 + (32 * self.i32(menu + field::InitialSetup_choice))) as i16,
                    0,
                    64,
                    24,
                    0,
                    32,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(208, 152, 0, 64, 24, 128, 48, 64, 24, 0xffffffff);
                self.drawSprite(208, 184, 0, 64, 24, 192, 48, 64, 24, 0xffffffff);
                self.drawSprite(
                    224,
                    (136.0f32 - self.f32(data::setupArrow)) as i16,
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
                    (208.0f32 + self.f32(data::setupArrow)) as i16,
                    0,
                    32,
                    16,
                    64,
                    16,
                    32,
                    16,
                    0xffffffff,
                );
                cursorY2 = 128 + (self.i32(menu + field::InitialSetup_choice) * 32);
                cursorX2 = 272;
                cursorX2 = cursorX2
                    + self
                        .i32(data::setupCursorX + self.i32(menu + field::InitialSetup_cursor) * 4);
                cursorY2 = cursorY2
                    + self
                        .i32(data::setupCursorY + self.i32(menu + field::InitialSetup_cursor) * 4);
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
                if self.i32(menu + field::InitialSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::InitialSetup_cursor,
                        self.i32(menu + field::InitialSetup_cursor).wrapping_sub(1),
                    );
                }
            }
            _ => {}
        }
    }
}
