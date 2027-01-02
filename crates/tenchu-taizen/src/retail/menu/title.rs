use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startTitle(&self, next: i32) {
        let title: i32 = self.createTask(
            data::updateTitle,
            0x3a98,
            120,
            1,
            2,
            data::titleName,
            0,
            0,
            0,
        );
        self.put_i32(title + field::Title_step, 0);
        self.put_i32(title + field::Title_next, next);
        self.put_i32(title + field::Title_lightAlpha, 128);
    }
    pub(crate) fn updateTitle(&self, task: i32) {
        let title: i32 = task;
        let profile: i32 = data::profileData;
        let mut direction: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            direction = direction.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            direction = direction.wrapping_add(1);
        }
        'cases1: {
            match self.i32(title + field::Title_step) {
                0 => {
                    self.put_u32(data::missionRules, 0);
                    self.memset(data::currentStage, 0, 0x15920);
                    self.put_i32(title + field::Title_loaded, 0);
                    self.loadTextureGroup(
                        data::titleTextures,
                        data::titleArchive,
                        title + field::Title_loaded,
                    );
                    self.put_i32(
                        title + field::Title_step,
                        self.i32(title + field::Title_step).wrapping_add(1),
                    );
                }
                1 => {
                    if self.i32(title + field::Title_loaded) != 0 {
                        self.put_i32(title + field::Title_step, 100);
                    }
                }
                100 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        title + field::Title_step,
                        self.i32(title + field::Title_step).wrapping_add(1),
                    );
                    self.startMusic(data::titleMusic, 1);
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        if !(self.i32(data::passedTitlePrompt) != 0) {
                            self.put_i32(title + field::Title_step, 200);
                        } else {
                            self.put_i32(title + field::Title_step, 300);
                        }
                    }
                }
                200 => {
                    if (self.u32(data::buttonsPressed) & 8) != 0 {
                        self.put_i32(data::passedTitlePrompt, 1);
                        if !(self.i32(profile + field::SaveProfile_visitedOptions) != 0) {
                            self.put_i32(title + field::Title_destination, 14);
                            self.put_i32(title + field::Title_step, 900);
                        } else {
                            self.put_i32(title + field::Title_step, 300);
                        }
                        self.playSound(22, 4095, 4095);
                    } else if self.musicIdle() != 0 {
                        self.put_i32(
                            title + field::Title_idleFrames,
                            self.i32(title + field::Title_idleFrames).wrapping_add(1),
                        );
                        if self.i32(title + field::Title_idleFrames) > 150 {
                            self.put_i32(title + field::Title_destination, 1);
                            self.put_i32(title + field::Title_step, 900);
                        }
                    }
                }
                300 => {
                    self.put_i32(
                        title + field::Title_menuAlpha,
                        if (self.i32(title + field::Title_menuAlpha) + 32) < 0 {
                            0
                        } else if (self.i32(title + field::Title_menuAlpha) + 32) > 255 {
                            255
                        } else {
                            self.i32(title + field::Title_menuAlpha) + 32
                        },
                    );
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if (self.i32(title + field::Title_selection) == 1)
                            && !(self.i8(profile + field::SaveProfile_storyStarted) != 0)
                        {
                            break 'cases1;
                        }
                        self.put_i32(
                            title + field::Title_destination,
                            self.i32(
                                data::titleDestinations
                                    + self.i32(title + field::Title_selection) * 4,
                            ),
                        );
                        self.put_i32(title + field::Title_step, 900);
                        self.playSound(22, 4095, 4095);
                    } else if direction != 0 {
                        self.put_i32(title + field::Title_cursorFrame, 2);
                        self.put_i32(
                            title + field::Title_selection,
                            if (self.i32(title + field::Title_selection) + direction) < 0 {
                                1 + (6 + (self.i32(title + field::Title_selection) + direction))
                            } else if (self.i32(title + field::Title_selection) + direction) > 6 {
                                ((self.i32(title + field::Title_selection) + direction) - 6) - 1
                            } else {
                                self.i32(title + field::Title_selection) + direction
                            },
                        );
                        self.playSound(21, 4095, 4095);
                    }
                }
                900 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        title + field::Title_step,
                        self.i32(title + field::Title_step).wrapping_add(1),
                    );
                    self.stopMusic(1);
                }
                901 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(title + field::Title_step, 999);
                    }
                }
                999 => {
                    match self.i32(title + field::Title_selection) {
                        0 => {
                            {
                                let place = data::missionRules;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                        }
                        1 => {
                            {
                                let place = data::missionRules;
                                self.put_u32(place, self.u32(place) | 2);
                            };
                        }
                        2 => {
                            {
                                let place = data::missionRules;
                                self.put_u32(place, self.u32(place) | 8);
                            };
                        }
                        3 => {
                            {
                                let place = data::missionRules;
                                self.put_u32(place, self.u32(place) | 4);
                            };
                        }
                        4 => {
                            self.put_u32(data::missionRules, 0);
                        }
                        5 => {
                            self.put_u32(data::missionRules, 0);
                        }
                        6 => {
                            self.put_u32(data::missionRules, 0);
                        }
                        7 => {
                            self.put_u32(data::missionRules, 0);
                        }
                        8 => {
                            {
                                let place = data::missionRules;
                                self.put_u32(place, self.u32(place) | 64);
                            };
                        }
                        9 => {
                            {
                                let place = data::missionRules;
                                self.put_u32(place, self.u32(place) | 64);
                            };
                        }
                        _ => {}
                    }
                    self.freeTextureGroup(data::titleTextures);
                    self.put_i32(
                        self.i32(title + field::Title_next),
                        self.i32(title + field::Title_destination),
                    );
                    self.endTask(task);
                    return;
                }
                _ => {}
            }
        }
        if (self.i32(title + field::Title_step) == 200)
            || (self.i32(title + field::Title_step) == 300)
        {
            if self.i32(title + field::Title_lightFrame) < 15 {
                self.put_i32(
                    title + field::Title_lightFrame,
                    self.i32(title + field::Title_lightFrame).wrapping_add(1),
                );
                self.put_i32(
                    title + field::Title_lightAlpha,
                    if (self.i32(title + field::Title_lightAlpha) + 8) < 128 {
                        128
                    } else if (self.i32(title + field::Title_lightAlpha) + 8) > 255 {
                        255
                    } else {
                        self.i32(title + field::Title_lightAlpha) + 8
                    },
                );
            } else if self.i32(title + field::Title_lightFrame) < 30 {
                self.put_i32(
                    title + field::Title_lightFrame,
                    self.i32(title + field::Title_lightFrame).wrapping_add(1),
                );
                self.put_i32(
                    title + field::Title_lightAlpha,
                    if (self.i32(title + field::Title_lightAlpha) - 8) < 128 {
                        128
                    } else if (self.i32(title + field::Title_lightAlpha) - 8) > 255 {
                        255
                    } else {
                        self.i32(title + field::Title_lightAlpha) - 8
                    },
                );
            }
        }
        self.drawTitle(title);
    }
    pub(crate) fn drawTitle(&self, title: i32) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut alpha: i32 = 0;
        let profile: i32 = data::profileData;
        self.put_f32(
            data::titleArrow,
            if (0.25f32 + self.f32(data::titleArrow)) < 0.0f32 {
                4.0f32
            } else if (0.25f32 + self.f32(data::titleArrow)) > 4.0f32 {
                0.0f32
            } else {
                0.25f32 + self.f32(data::titleArrow)
            },
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(17);
        self.drawSprite(0, 0, 0, 480, 272, 0, 0, 480, 272, 0xffffffff);
        self.put_f32(
            title + field::Title_clouds,
            if (self.f32(title + field::Title_clouds) - 0.5f32) < 0.0f32 {
                1.0f32 + (512.0f32 + (self.f32(title + field::Title_clouds) - 0.5f32))
            } else if (self.f32(title + field::Title_clouds) - 0.5f32) > 512.0f32 {
                ((self.f32(title + field::Title_clouds) - 0.5f32) - 512.0f32) - 1.0f32
            } else {
                self.f32(title + field::Title_clouds) - 0.5f32
            },
        );
        self.put_f32(
            title + field::Title_mist,
            if (1.5f32 + self.f32(title + field::Title_mist)) < 0.0f32 {
                1.0f32 + (512.0f32 + (1.5f32 + self.f32(title + field::Title_mist)))
            } else if (1.5f32 + self.f32(title + field::Title_mist)) > 512.0f32 {
                ((1.5f32 + self.f32(title + field::Title_mist)) - 512.0f32) - 1.0f32
            } else {
                1.5f32 + self.f32(title + field::Title_mist)
            },
        );
        self.sceGuTexWrap(0, 0);
        self.bindTexture(20);
        self.drawSprite(
            0,
            0,
            0,
            512,
            272,
            self.f32(title + field::Title_clouds) as u16,
            0,
            512,
            256,
            0xffc0ffc0,
        );
        self.bindTexture(19);
        self.setBlendMode(3);
        self.drawSprite(
            0,
            0,
            0,
            512,
            272,
            self.f32(title + field::Title_mist) as u16,
            0,
            128,
            256,
            0x40ffffff,
        );
        self.sceGuTexWrap(1, 1);
        self.bindTexture(17);
        self.setBlendMode(2);
        self.drawSprite(
            0,
            0,
            0,
            480,
            272,
            0,
            280,
            480,
            224,
            (self.i32(title + field::Title_lightAlpha) as u32).wrapping_shl(24) | 0xffffff,
        );
        self.bindTexture(18);
        self.setBlendMode(1);
        self.drawSprite(0, 6, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        self.bindTexture(21);
        self.drawSprite(328, 256, 0, 152, 16, 0, 32, 152, 16, 0xffffffff);
        if self.i32(title + field::Title_step) == 200 {
            self.put_i32(
                title + field::Title_promptAlpha,
                (if (255.0f32 * self.f32(title + field::Title_phase).sin()) < 0.0f32 {
                    -(255.0f32 * self.f32(title + field::Title_phase).sin())
                } else {
                    255.0f32 * self.f32(title + field::Title_phase).sin()
                }) as i32,
            );
            self.put_f32(
                title + field::Title_phase,
                self.wrapAngle(
                    (4.0f32 * 0.01745329238474369f32) + self.f32(title + field::Title_phase),
                ),
            );
            self.bindTexture(21);
            self.drawSprite(
                112,
                if self.language == crate::Language::Japanese {
                    136
                } else {
                    230
                },
                0,
                256,
                32,
                0,
                0,
                256,
                32,
                (self.i32(title + field::Title_promptAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
        }
        if self.i32(title + field::Title_menuAlpha) != 0 {
            self.drawRectangle(
                0,
                0,
                0,
                480,
                272,
                ((self.i32(title + field::Title_menuAlpha) / 2) as u32).wrapping_shl(24),
            );
            self.bindTexture(21);
            self.drawSprite(
                192,
                (52 + (self.i32(title + field::Title_selection) * 24)) as i16,
                0,
                96,
                24,
                0,
                224,
                96,
                24,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                192,
                52,
                0,
                96,
                24,
                0,
                48,
                96,
                24,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            if !(self.i8(profile + field::SaveProfile_storyStarted) != 0) {
                self.drawSprite(
                    192,
                    76,
                    0,
                    96,
                    24,
                    0,
                    72,
                    96,
                    24,
                    ((self.i32(title + field::Title_menuAlpha) / 2) as u32).wrapping_shl(24)
                        | 0x7f7f7f,
                );
            } else {
                self.drawSprite(
                    192,
                    76,
                    0,
                    96,
                    24,
                    0,
                    72,
                    96,
                    24,
                    (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
                );
            }
            self.drawSprite(
                192,
                100,
                0,
                96,
                24,
                0,
                96,
                96,
                24,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                192,
                124,
                0,
                96,
                24,
                0,
                120,
                96,
                24,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                192,
                148,
                0,
                96,
                24,
                0,
                144,
                96,
                24,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                192,
                172,
                0,
                96,
                24,
                0,
                168,
                96,
                24,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                192,
                196,
                0,
                96,
                24,
                0,
                192,
                96,
                24,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                224,
                (36.0f32 - self.f32(data::titleArrow)) as i16,
                0,
                32,
                16,
                96,
                224,
                32,
                16,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                224,
                (220.0f32 + self.f32(data::titleArrow)) as i16,
                0,
                32,
                16,
                96,
                240,
                32,
                16,
                (self.i32(title + field::Title_menuAlpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            alpha = self.i32(title + field::Title_menuAlpha);
            y = 28 + (self.i32(title + field::Title_selection) * 24);
            x = 280;
            x = x + self.i32(data::titleCursorX + self.i32(title + field::Title_cursorFrame) * 4);
            y = y + self.i32(data::titleCursorY + self.i32(title + field::Title_cursorFrame) * 4);
            self.bindTexture(21);
            self.drawSprite(
                x as i16,
                y as i16,
                0,
                32,
                48,
                96,
                48,
                32,
                48,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            if self.i32(title + field::Title_cursorFrame) != 0 {
                self.put_i32(
                    title + field::Title_cursorFrame,
                    self.i32(title + field::Title_cursorFrame).wrapping_sub(1),
                );
            }
        }
    }
}
