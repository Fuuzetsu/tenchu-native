use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startOptions(&self, next: i32) {
        let menu: i32 = self.createTask(
            data::updateOptions,
            0x3a98,
            0x5050,
            1,
            2,
            data::optionsName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::OptionsMenu_step, 0);
        self.put_i32(menu + field::OptionsMenu_next, next);
        self.memcpy(menu + field::OptionsMenu_backup, data::profileData, 0x4fb8);
    }
    pub(crate) fn showOptionHelp(&self, menu: i32, step: i32, page: i32) {
        self.put_i32(menu + field::OptionsMenu_nextStep, step);
        self.put_i32(menu + field::OptionsMenu_step, 201);
        self.put_i32(menu + field::OptionsMenu_page, page);
        self.playSound(85, 4095, 4095);
    }
    pub(crate) fn resetButtons(&self) {
        self.put_i8((data::profileData + field::SaveProfile_options) + 0, 0);
        self.put_i8((data::profileData + field::SaveProfile_options) + 1, 1);
        self.put_i8((data::profileData + field::SaveProfile_options) + 2, 2);
        self.put_i8((data::profileData + field::SaveProfile_options) + 3, 3);
        self.put_i8((data::profileData + field::SaveProfile_options) + 4, 4);
        self.put_i8((data::profileData + field::SaveProfile_options) + 5, 5);
        self.put_i8((data::profileData + field::SaveProfile_options) + 6, 0);
        self.put_i8((data::profileData + field::SaveProfile_options) + 7, 0);
    }
    pub(crate) fn updateOptions(&self, task: i32) {
        let locals = self.locals(32);
        let mut menu: i32 = 0;
        let mut profile: i32 = 0;
        let mut dy: i32 = 0;
        let mut dx: i32 = 0;
        let mut i: i32 = 0;
        let maximum = locals.at(0);
        let mut original: i32 = 0;
        let mut changed: i32 = 0;
        menu = task;
        profile = data::profileData;
        dy = 0;
        dx = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            dy = dy.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            dy = dy.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            dx = dx.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            dx = dx.wrapping_add(1);
        }
        if self.i32(menu + field::OptionsMenu_editingName) != 0 {
            if self.updateKeyboard() != 0 {
                self.put_i32(menu + field::OptionsMenu_editingName, 0);
                if !(self.u16(profile + field::SaveProfile_nameLength) != 0) {
                    self.memcpy(
                        profile + field::SaveProfile_name,
                        menu + field::OptionsMenu_savedName,
                        24,
                    );
                    self.put_u16(
                        profile + field::SaveProfile_nameLength,
                        self.u16(menu + field::OptionsMenu_savedLength),
                    );
                }
            }
            return;
        }
        let mut choice1 = self.i32(menu + field::OptionsMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(menu + field::OptionsMenu_loaded, 0);
                    self.loadTextureGroup(
                        data::optionsTextures,
                        data::optionsArchive,
                        menu + field::OptionsMenu_loaded,
                    );
                    self.put_i32(
                        menu + field::OptionsMenu_step,
                        self.i32(menu + field::OptionsMenu_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32(menu + field::OptionsMenu_loaded) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 100);
                    }
                    break 'cases1;
                }
                100 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        menu + field::OptionsMenu_step,
                        self.i32(menu + field::OptionsMenu_step).wrapping_add(1),
                    );
                    self.startMusic(data::optionsTrack, 0);
                    break 'cases1;
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        if !(self.i32(profile + field::SaveProfile_visitedOptions) != 0) {
                            self.put_i32(profile + field::SaveProfile_visitedOptions, 1);
                            self.put_i32(menu + field::OptionsMenu_step, 207);
                        } else {
                            self.put_i32(menu + field::OptionsMenu_step, 200);
                        }
                    }
                    break 'cases1;
                }
                200 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::OptionsMenu_selection, 0);
                        self.put_i32(menu + field::OptionsMenu_top, 0);
                        match self.i32(menu + field::OptionsMenu_category) {
                            0 => {
                                self.put_i32(menu + field::OptionsMenu_step, 202);
                            }
                            1 => {
                                self.put_i32(menu + field::OptionsMenu_step, 204);
                            }
                            2 => {
                                self.put_i32(menu + field::OptionsMenu_step, 205);
                            }
                            3 => {
                                self.put_i32(menu + field::OptionsMenu_step, 206);
                            }
                            4 => {
                                self.put_i32(menu + field::OptionsMenu_step, 207);
                            }
                            5 => {
                                self.put_i32(menu + field::OptionsMenu_step, 208);
                                self.put_i32(
                                    menu + field::OptionsMenu_previous,
                                    self.i8(profile + field::SaveProfile_autoSave) as i32,
                                );
                            }
                            6 => {
                                self.put_i32(menu + field::OptionsMenu_step, 210);
                                self.put_i32(menu + field::OptionsMenu_selection, 1);
                            }
                            _ => {}
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 800);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 200, 0);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_category,
                            if (self.i32(menu + field::OptionsMenu_category) + dy) < 0 {
                                6
                            } else if (self.i32(menu + field::OptionsMenu_category) + dy) > 6 {
                                0
                            } else {
                                self.i32(menu + field::OptionsMenu_category) + dy
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                202 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i32(menu + field::OptionsMenu_selection) == 8 {
                            self.resetButtons();
                        } else {
                            self.put_i32(
                                menu + field::OptionsMenu_previous,
                                self.i8((profile + field::SaveProfile_options)
                                    + self.i32(menu + field::OptionsMenu_selection) * 1)
                                    as i32,
                            );
                            self.put_i32(menu + field::OptionsMenu_step, 203);
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 200);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 202, 1);
                    } else if (self.u32(data::buttonsRepeated) & 16) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_selection,
                            if (self.i32(menu + field::OptionsMenu_selection) - 1) < 0 {
                                0
                            } else if (self.i32(menu + field::OptionsMenu_selection) - 1) > 8 {
                                8
                            } else {
                                self.i32(menu + field::OptionsMenu_selection) - 1
                            },
                        );
                        self.put_i32(
                            menu + field::OptionsMenu_top,
                            if self.i32(menu + field::OptionsMenu_selection)
                                < self.i32(menu + field::OptionsMenu_top)
                            {
                                self.i32(menu + field::OptionsMenu_selection)
                            } else {
                                self.i32(menu + field::OptionsMenu_top)
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_selection,
                            if (self.i32(menu + field::OptionsMenu_selection) + 1) < 0 {
                                0
                            } else if (self.i32(menu + field::OptionsMenu_selection) + 1) > 8 {
                                8
                            } else {
                                self.i32(menu + field::OptionsMenu_selection) + 1
                            },
                        );
                        self.put_i32(
                            menu + field::OptionsMenu_top,
                            if (self.i32(menu + field::OptionsMenu_selection) - 5)
                                > self.i32(menu + field::OptionsMenu_top)
                            {
                                self.i32(menu + field::OptionsMenu_selection) - 5
                            } else {
                                self.i32(menu + field::OptionsMenu_top)
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                203 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i32(menu + field::OptionsMenu_selection) < 6 {
                            i = 0;
                            'cycle3: while i < 6 {
                                if (i != self.i32(menu + field::OptionsMenu_selection))
                                    && ((self.i8((profile + field::SaveProfile_options) + i)
                                        as i32)
                                        == (self.i8((profile + field::SaveProfile_options)
                                            + self.i32(menu + field::OptionsMenu_selection) * 1)
                                            as i32))
                                {
                                    self.put_i8(
                                        (profile + field::SaveProfile_options) + i,
                                        self.i32(menu + field::OptionsMenu_previous) as i8,
                                    );
                                }
                                i = i.wrapping_add(1);
                            }
                        }
                        self.put_i32(menu + field::OptionsMenu_step, 202);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            (profile + field::SaveProfile_options)
                                + self.i32(menu + field::OptionsMenu_selection) * 1,
                            self.i32(menu + field::OptionsMenu_previous) as i8,
                        );
                        self.put_i32(menu + field::OptionsMenu_step, 202);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 203, 1);
                    } else if dx != 0 {
                        self.memset(maximum, 0, 32);
                        self.put_i32(maximum + 0, 5);
                        self.put_i32(maximum + 4, 5);
                        self.put_i32(maximum + 8, 5);
                        self.put_i32(maximum + 12, 5);
                        self.put_i32(maximum + 16, 5);
                        self.put_i32(maximum + 20, 5);
                        self.put_i32(maximum + 24, 1);
                        self.put_i32(maximum + 28, 1);
                        self.put_i8(
                            (profile + field::SaveProfile_options)
                                + self.i32(menu + field::OptionsMenu_selection) * 1,
                            (if ((self.i8((profile + field::SaveProfile_options)
                                + self.i32(menu + field::OptionsMenu_selection) * 1)
                                as i32)
                                + dx)
                                < 0
                            {
                                self.i32(
                                    maximum + self.i32(menu + field::OptionsMenu_selection) * 4,
                                )
                            } else if ((self.i8((profile + field::SaveProfile_options)
                                + self.i32(menu + field::OptionsMenu_selection) * 1)
                                as i32)
                                + dx)
                                > self.i32(
                                    maximum + self.i32(menu + field::OptionsMenu_selection) * 4,
                                )
                            {
                                0
                            } else {
                                (self.i8((profile + field::SaveProfile_options)
                                    + self.i32(menu + field::OptionsMenu_selection) * 1)
                                    as i32)
                                    + dx
                            }) as i8,
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                204 => {
                    if (self.u32(data::buttonsPressed) & ((8192 | 0x4000) as u32)) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 200);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 204, 2);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_selection,
                            if (self.i32(menu + field::OptionsMenu_selection) + dy) < 0 {
                                1
                            } else if (self.i32(menu + field::OptionsMenu_selection) + dy) > 1 {
                                0
                            } else {
                                self.i32(menu + field::OptionsMenu_selection) + dy
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.put_i32(menu + field::OptionsMenu_pulse2, 2);
                        self.playSound(21, 4095, 4095);
                    } else if dx != 0 {
                        if self.i32(menu + field::OptionsMenu_selection) == 0 {
                            self.put_i8(
                                profile + field::SaveProfile_mode,
                                (if ((self.i8(profile + field::SaveProfile_mode) as i32) + dx) < 0 {
                                    1
                                } else if ((self.i8(profile + field::SaveProfile_mode) as i32) + dx)
                                    > 1
                                {
                                    0
                                } else {
                                    (self.i8(profile + field::SaveProfile_mode) as i32) + dx
                                }) as i8,
                            );
                        }
                        if self.i32(menu + field::OptionsMenu_selection) == 1 {
                            self.put_i8(
                                profile + field::SaveProfile_bloodEffects,
                                (if ((self.i8(profile + field::SaveProfile_bloodEffects) as i32)
                                    + dx)
                                    < 0
                                {
                                    1
                                } else if ((self.i8(profile + field::SaveProfile_bloodEffects)
                                    as i32)
                                    + dx)
                                    > 1
                                {
                                    0
                                } else {
                                    (self.i8(profile + field::SaveProfile_bloodEffects) as i32) + dx
                                }) as i8,
                            );
                        }
                        self.put_i32(menu + field::OptionsMenu_pulse2, 2);
                        self.playSound(43, 4095, 4095);
                    }
                    break 'cases1;
                }
                205 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i32(menu + field::OptionsMenu_selection) == 1 {
                            self.playSound(9, 4095, 4095);
                        } else if self.i32(menu + field::OptionsMenu_selection) == 2 {
                            self.put_i32(data::profileData + field::SaveProfile_musicVolume, 16);
                            self.put_i32(data::profileData + field::SaveProfile_soundVolume, 16);
                            self.setMusicVolume(
                                (self.i32(profile + field::SaveProfile_musicVolume) * 5) as u8,
                            );
                            self.setSoundLevel(
                                (self.i32(profile + field::SaveProfile_soundVolume) * 5) as u8,
                            );
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 200);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 205, 3);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_selection,
                            if (self.i32(menu + field::OptionsMenu_selection) + dy) < 0 {
                                2
                            } else if (self.i32(menu + field::OptionsMenu_selection) + dy) > 2 {
                                0
                            } else {
                                self.i32(menu + field::OptionsMenu_selection) + dy
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    } else if dx != 0 {
                        if self.i32(menu + field::OptionsMenu_selection) == 0 {
                            self.put_i32(
                                profile + field::SaveProfile_musicVolume,
                                if (self.i32(profile + field::SaveProfile_musicVolume) + dx) < 0 {
                                    0
                                } else if (self.i32(profile + field::SaveProfile_musicVolume) + dx)
                                    > 20
                                {
                                    20
                                } else {
                                    self.i32(profile + field::SaveProfile_musicVolume) + dx
                                },
                            );
                            self.setMusicVolume(
                                (self.i32(profile + field::SaveProfile_musicVolume) * 5) as u8,
                            );
                            self.put_i32(menu + field::OptionsMenu_pulse2, 2);
                            self.playSound(9, 4095, 4095);
                        } else if self.i32(menu + field::OptionsMenu_selection) == 1 {
                            self.put_i32(
                                profile + field::SaveProfile_soundVolume,
                                if (self.i32(profile + field::SaveProfile_soundVolume) + dx) < 0 {
                                    0
                                } else if (self.i32(profile + field::SaveProfile_soundVolume) + dx)
                                    > 20
                                {
                                    20
                                } else {
                                    self.i32(profile + field::SaveProfile_soundVolume) + dx
                                },
                            );
                            self.setSoundLevel(
                                (self.i32(profile + field::SaveProfile_soundVolume) * 5) as u8,
                            );
                            self.put_i32(menu + field::OptionsMenu_pulse3, 2);
                            self.playSound(9, 4095, 4095);
                        }
                    }
                    break 'cases1;
                }
                206 => {
                    if (self.u32(data::buttonsPressed) & ((8192 | 0x4000) as u32)) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 200);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 206, 4);
                    } else if dx != 0 {
                        self.put_i8(
                            profile + field::SaveProfile_difficulty,
                            (if ((self.i8(profile + field::SaveProfile_difficulty) as i32) + dx) < 0
                            {
                                0
                            } else if ((self.i8(profile + field::SaveProfile_difficulty) as i32)
                                + dx)
                                > 2
                            {
                                2
                            } else {
                                (self.i8(profile + field::SaveProfile_difficulty) as i32) + dx
                            }) as i8,
                        );
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                207 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i32(menu + field::OptionsMenu_selection) == 0 {
                            self.memcpy(
                                menu + field::OptionsMenu_savedName,
                                profile + field::SaveProfile_name,
                                24,
                            );
                            self.put_u16(
                                menu + field::OptionsMenu_savedLength,
                                self.u16(profile + field::SaveProfile_nameLength),
                            );
                            self.startKeyboard(
                                profile + field::SaveProfile_name,
                                profile + field::SaveProfile_nameLength,
                                12,
                                6,
                            );
                            self.put_i32(menu + field::OptionsMenu_editingName, 1);
                        } else {
                            self.put_i32(menu + field::OptionsMenu_step, 200);
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 200);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 207, 5);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_selection,
                            if (self.i32(menu + field::OptionsMenu_selection) + dy) < 0 {
                                1
                            } else if (self.i32(menu + field::OptionsMenu_selection) + dy) > 1 {
                                0
                            } else {
                                self.i32(menu + field::OptionsMenu_selection) + dy
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                208 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.playSound(22, 4095, 4095);
                        match self.i32(menu + field::OptionsMenu_selection) {
                            0 => {
                                self.put_i32(menu + field::OptionsMenu_loaded, 0);
                                self.startSaveTask(4, 0, menu + field::OptionsMenu_loaded);
                                self.put_i32(menu + field::OptionsMenu_step, 700);
                            }
                            1 => {
                                self.put_i32(menu + field::OptionsMenu_loaded, 0);
                                self.startSaveTask(3, 0, menu + field::OptionsMenu_loaded);
                                self.put_i32(menu + field::OptionsMenu_step, 700);
                            }
                            2 => {
                                self.put_i32(menu + field::OptionsMenu_loaded, 0);
                                self.startSaveTask(8, 0, menu + field::OptionsMenu_loaded);
                                self.put_i32(menu + field::OptionsMenu_step, 700);
                            }
                            _ => {}
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        if !(self.i8(profile + field::SaveProfile_autoSave) != 0)
                            || (self.i32(menu + field::OptionsMenu_previous) != 0)
                        {
                            self.put_i32(menu + field::OptionsMenu_step, 200);
                            self.playSound(84, 4095, 4095);
                        } else {
                            self.put_i32(menu + field::OptionsMenu_step, 209);
                            self.playSound(12, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 208, 6);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_selection,
                            if (self.i32(menu + field::OptionsMenu_selection) + dy) < 0 {
                                3
                            } else if (self.i32(menu + field::OptionsMenu_selection) + dy) > 3 {
                                0
                            } else {
                                self.i32(menu + field::OptionsMenu_selection) + dy
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    } else if (dx != 0) && (self.i32(menu + field::OptionsMenu_selection) == 3) {
                        self.put_i8(
                            profile + field::SaveProfile_autoSave,
                            (if ((self.i8(profile + field::SaveProfile_autoSave) as i32) + dx) < 0 {
                                1
                            } else if ((self.i8(profile + field::SaveProfile_autoSave) as i32) + dx)
                                > 1
                            {
                                0
                            } else {
                                (self.i8(profile + field::SaveProfile_autoSave) as i32) + dx
                            }) as i8,
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse2, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                209 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 200);
                        self.playSound(22, 4095, 4095);
                    }
                    break 'cases1;
                }
                210 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i32(menu + field::OptionsMenu_selection) == 0 {
                            self.resetButtons();
                            self.put_i8(data::profileData + field::SaveProfile_difficulty, 1);
                            self.put_i8(data::profileData + field::SaveProfile_mode, 1);
                            self.put_i8(data::profileData + field::SaveProfile_bloodEffects, 1);
                            self.put_i32(data::profileData + field::SaveProfile_musicVolume, 16);
                            self.put_i32(data::profileData + field::SaveProfile_soundVolume, 16);
                            self.put_i8(data::profileData + field::SaveProfile_autoSave, 0);
                            self.setMusicVolume(
                                (self.i32(profile + field::SaveProfile_musicVolume) * 5) as u8,
                            );
                            self.setSoundLevel(
                                (self.i32(profile + field::SaveProfile_soundVolume) * 5) as u8,
                            );
                            self.put_i32(menu + field::OptionsMenu_step, 200);
                        } else {
                            self.put_i32(menu + field::OptionsMenu_step, 200);
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 200);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.showOptionHelp(menu, 210, 0);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_selection,
                            if (self.i32(menu + field::OptionsMenu_selection) + dy) < 0 {
                                1
                            } else if (self.i32(menu + field::OptionsMenu_selection) + dy) > 1 {
                                0
                            } else {
                                self.i32(menu + field::OptionsMenu_selection) + dy
                            },
                        );
                        self.put_i32(menu + field::OptionsMenu_pulse, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                201 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::OptionsMenu_scroll, 0);
                        self.put_i32(
                            menu + field::OptionsMenu_step,
                            self.i32(menu + field::OptionsMenu_nextStep),
                        );
                        self.playSound(84, 4095, 4095);
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 16) != 0
                    {
                        self.put_i32(
                            menu + field::OptionsMenu_scroll,
                            if (self.i32(menu + field::OptionsMenu_scroll) - 4) > 0 {
                                self.i32(menu + field::OptionsMenu_scroll) - 4
                            } else {
                                0
                            },
                        );
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 64) != 0
                    {
                        match self.i32(menu + field::OptionsMenu_page) {
                            0 => {
                                self.put_i32(
                                    menu + field::OptionsMenu_scroll,
                                    if (self.i32(menu + field::OptionsMenu_scroll) + 4) < 0 {
                                        self.i32(menu + field::OptionsMenu_scroll) + 4
                                    } else {
                                        0
                                    },
                                );
                            }
                            1 => {
                                self.put_i32(
                                    menu + field::OptionsMenu_scroll,
                                    if (self.i32(menu + field::OptionsMenu_scroll) + 4) < 112 {
                                        self.i32(menu + field::OptionsMenu_scroll) + 4
                                    } else {
                                        112
                                    },
                                );
                            }
                            2 => {
                                self.put_i32(
                                    menu + field::OptionsMenu_scroll,
                                    if (self.i32(menu + field::OptionsMenu_scroll) + 4) < 0 {
                                        self.i32(menu + field::OptionsMenu_scroll) + 4
                                    } else {
                                        0
                                    },
                                );
                            }
                            3 => {
                                self.put_i32(
                                    menu + field::OptionsMenu_scroll,
                                    if (self.i32(menu + field::OptionsMenu_scroll) + 4) < 0 {
                                        self.i32(menu + field::OptionsMenu_scroll) + 4
                                    } else {
                                        0
                                    },
                                );
                            }
                            4 => {
                                self.put_i32(
                                    menu + field::OptionsMenu_scroll,
                                    if (self.i32(menu + field::OptionsMenu_scroll) + 4) < 0 {
                                        self.i32(menu + field::OptionsMenu_scroll) + 4
                                    } else {
                                        0
                                    },
                                );
                            }
                            5 => {
                                self.put_i32(
                                    menu + field::OptionsMenu_scroll,
                                    if (self.i32(menu + field::OptionsMenu_scroll) + 4) < 0 {
                                        self.i32(menu + field::OptionsMenu_scroll) + 4
                                    } else {
                                        0
                                    },
                                );
                            }
                            6 => {
                                self.put_i32(
                                    menu + field::OptionsMenu_scroll,
                                    if (self.i32(menu + field::OptionsMenu_scroll) + 4) < 16 {
                                        self.i32(menu + field::OptionsMenu_scroll) + 4
                                    } else {
                                        16
                                    },
                                );
                            }
                            _ => {}
                        }
                    }
                    break 'cases1;
                }
                700 => {
                    if self.i32(menu + field::OptionsMenu_loaded) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 208);
                        self.setMusicVolume(
                            (self.i32(profile + field::SaveProfile_musicVolume) * 5) as u8,
                        );
                        self.setSoundLevel(
                            (self.i32(profile + field::SaveProfile_soundVolume) * 5) as u8,
                        );
                    }
                    break 'cases1;
                }
                800 => {
                    original = menu + field::OptionsMenu_backup;
                    changed = 0;
                    if self.i32(profile + field::SaveProfile_visitedOptions)
                        != self.i32(original + field::SaveProfile_visitedOptions)
                    {
                        changed = 1;
                    }
                    i = 0;
                    'cycle6: while i < 8 {
                        if (self.i8((profile + field::SaveProfile_options) + i) as i32)
                            != (self.i8((original + field::SaveProfile_options) + i) as i32)
                        {
                            changed = 1;
                        }
                        i = i.wrapping_add(1);
                    }
                    if (self.i8(profile + field::SaveProfile_difficulty) as i32)
                        != (self.i8(original + field::SaveProfile_difficulty) as i32)
                    {
                        changed = 1;
                    } else if (self.i8(profile + field::SaveProfile_mode) as i32)
                        != (self.i8(original + field::SaveProfile_mode) as i32)
                    {
                        changed = 1;
                    } else if (self.i8(profile + field::SaveProfile_bloodEffects) as i32)
                        != (self.i8(original + field::SaveProfile_bloodEffects) as i32)
                    {
                        changed = 1;
                    } else if self.i32(profile + field::SaveProfile_musicVolume)
                        != self.i32(original + field::SaveProfile_musicVolume)
                    {
                        changed = 1;
                    } else if self.i32(profile + field::SaveProfile_soundVolume)
                        != self.i32(original + field::SaveProfile_soundVolume)
                    {
                        changed = 1;
                    }
                    i = 0;
                    'cycle7: while i < 12 {
                        if (self.u16((profile + field::SaveProfile_name) + i * 2) as i32)
                            != (self.u16((original + field::SaveProfile_name) + i * 2) as i32)
                        {
                            changed = 1;
                        }
                        i = i.wrapping_add(1);
                    }
                    if (self.u16(profile + field::SaveProfile_nameLength) as i32)
                        != (self.u16(original + field::SaveProfile_nameLength) as i32)
                    {
                        changed = 1;
                    } else if (self.i8(profile + field::SaveProfile_autoSave) as i32)
                        != (self.i8(original + field::SaveProfile_autoSave) as i32)
                    {
                        changed = 1;
                    }
                    if changed != 0 {
                        self.put_i32(menu + field::OptionsMenu_loaded, 0);
                        self.startSaveTask(2, 0, menu + field::OptionsMenu_loaded);
                        self.put_i32(
                            menu + field::OptionsMenu_step,
                            self.i32(menu + field::OptionsMenu_step).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(menu + field::OptionsMenu_step, 900);
                    }
                    break 'cases1;
                    choice1 = 801;
                    continue 'cases1;
                }
                801 => {
                    if self.i32(menu + field::OptionsMenu_loaded) != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 900);
                    }
                    break 'cases1;
                }
                900 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::OptionsMenu_step,
                        self.i32(menu + field::OptionsMenu_step).wrapping_add(1),
                    );
                    self.stopMusic(1);
                    break 'cases1;
                }
                901 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::OptionsMenu_step, 999);
                    }
                    break 'cases1;
                }
                999 => {
                    self.freeTextureGroup(data::optionsTextures);
                    self.put_i32(self.i32(menu + field::OptionsMenu_next), 2);
                    self.endTask(task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawOptions(menu);
    }
}
