use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startConstructionSetup(&self, next: i32) {
        let profile: i32 = data::profileData;
        let menu: i32 = self.createTask(
            data::updateConstructionSetup,
            0x7fbc,
            148,
            1,
            2,
            data::constructionSetupName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::ConstructionSetup_next, next);
        self.put_i32(self.i32(menu + field::ConstructionSetup_next), 0);
        self.put_i32(menu + field::ConstructionSetup_step, 0);
        self.put_i32(menu + field::ConstructionSetup_chapters, 4);
        if ((((self.i8((profile + field::SaveProfile_progress) + 0) as i32) == 8)
            && ((self.i8((profile + field::SaveProfile_progress) + 1) as i32) == 8))
            && ((self.i8((profile + field::SaveProfile_progress) + 2) as i32) == 8))
            && ((self.i8((profile + field::SaveProfile_progress) + 3) as i32) == 8)
        {
            self.put_i32(menu + field::ConstructionSetup_chapters, 5);
        }
        if self.i8((profile + field::SaveProfile_bonusClear) + 0) != 0 {
            self.put_i32(menu + field::ConstructionSetup_chapters, 6);
        }
        self.put_i32(data::networkStageSelection, 0);
    }
    pub(crate) fn startNetworkStageSelect(&self, next: i32, group: i32) {
        let menu: i32 = self.createTask(
            data::updateConstructionSetup,
            0x7fbc,
            148,
            1,
            2,
            data::constructionSetupName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::ConstructionSetup_next, next);
        self.put_i32(self.i32(menu + field::ConstructionSetup_next), 0);
        self.put_i32(menu + field::ConstructionSetup_step, 0);
        self.put_i32(menu + field::ConstructionSetup_group, group);
        self.put_i32(data::networkStageSelection, 0);
    }
    pub(crate) fn cancelNetworkStageSelect(&self) {
        self.put_i32(data::networkStageSelection, 2);
    }
    pub(crate) fn updateConstructionSetup(&self, task: i32) {
        let mut count: i32 = 0;
        let mut count2: i32 = 0;
        let menu: i32 = task;
        let stage: i32 = data::currentStage;
        let profile: i32 = data::profileData;
        let mut dy: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            dy = dy.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            dy = dy.wrapping_add(1);
        }
        let mut choice1 = self.i32(menu + field::ConstructionSetup_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(menu + field::ConstructionSetup_result, 0);
                    self.loadTextureGroup(
                        data::constructionSetupTextures,
                        data::constructionSetupArchive,
                        menu + field::ConstructionSetup_result,
                    );
                    self.put_i32(
                        menu + field::ConstructionSetup_step,
                        self.i32(menu + field::ConstructionSetup_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32(menu + field::ConstructionSetup_result) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 100);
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
                        menu + field::ConstructionSetup_step,
                        self.i32(menu + field::ConstructionSetup_step)
                            .wrapping_add(1),
                    );
                    self.startMusic(data::constructionSetupTrack, 0);
                    break 'cases1;
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        if (self.u32(data::missionRules) & 4) != 0 {
                            self.put_i32(menu + field::ConstructionSetup_step, 400);
                        } else {
                            self.put_i32(menu + field::ConstructionSetup_step, 300);
                        }
                    }
                    break 'cases1;
                }
                300 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_source, 0);
                        self.put_i32(menu + field::ConstructionSetup_step, 400);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_screen, 4);
                        self.put_i32(menu + field::ConstructionSetup_step, 900);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_group,
                            if (self.i32(menu + field::ConstructionSetup_group) + dy) < 0 {
                                (self.i32(menu + field::ConstructionSetup_group) + dy) + 3
                            } else if (self.i32(menu + field::ConstructionSetup_group) + dy)
                                > (3 - 1)
                            {
                                (self.i32(menu + field::ConstructionSetup_group) + dy) - 3
                            } else {
                                self.i32(menu + field::ConstructionSetup_group) + dy
                            },
                        );
                        self.put_i32(menu + field::ConstructionSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                400 => {
                    if self.i32(data::networkStageSelection) == 1 {
                        break 'cases1;
                    }
                    if self.i32(data::networkStageSelection) == 2 {
                        self.put_i32(menu + field::ConstructionSetup_screen, 2);
                        self.put_i32(menu + field::ConstructionSetup_step, 900);
                        break 'cases1;
                    }
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_chapter, 0);
                        if self.i32(menu + field::ConstructionSetup_source) == 0 {
                            if self.i32(menu + field::ConstructionSetup_group) == 0 {
                                self.put_i32(menu + field::ConstructionSetup_step, 500);
                            } else if self.i32(menu + field::ConstructionSetup_group) == 1 {
                                self.put_i32(menu + field::ConstructionSetup_step, 520);
                            } else if self.i32(menu + field::ConstructionSetup_group) == 2 {
                                self.put_i32(menu + field::ConstructionSetup_step, 530);
                            }
                        } else {
                            self.put_i32(menu + field::ConstructionSetup_step, 700);
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 300);
                        if (self.u32(data::missionRules) & 4) != 0 {
                            self.put_i32(menu + field::ConstructionSetup_screen, 2);
                            self.put_i32(menu + field::ConstructionSetup_step, 900);
                        }
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_source,
                            if (self.i32(menu + field::ConstructionSetup_source) + dy) < 0 {
                                (self.i32(menu + field::ConstructionSetup_source) + dy) + 2
                            } else if (self.i32(menu + field::ConstructionSetup_source) + dy)
                                > (2 - 1)
                            {
                                (self.i32(menu + field::ConstructionSetup_source) + dy) - 2
                            } else {
                                self.i32(menu + field::ConstructionSetup_source) + dy
                            },
                        );
                        self.put_i32(menu + field::ConstructionSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                500 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        count = 0;
                        match self.i32(menu + field::ConstructionSetup_chapter) {
                            0 => {
                                count = self.i8((profile + field::SaveProfile_progress) + 0) as i32;
                            }
                            1 => {
                                count = self.i8((profile + field::SaveProfile_progress) + 1) as i32;
                            }
                            2 => {
                                count = self.i8((profile + field::SaveProfile_progress) + 2) as i32;
                            }
                            3 => {
                                count = self.i8((profile + field::SaveProfile_progress) + 3) as i32;
                            }
                            4 => {
                                count = self.i8((profile + field::SaveProfile_progress) + 4) as i32;
                            }
                            5 => {
                                count = (self.i8((profile + field::SaveProfile_bonusClear) + 0)
                                    as i32)
                                    + (self.i8((profile + field::SaveProfile_bonusClear) + 1)
                                        as i32);
                            }
                            _ => {}
                        }
                        if count != 0 {
                            self.put_i32(menu + field::ConstructionSetup_selection, 0);
                            self.put_i32(menu + field::ConstructionSetup_first, 0);
                            self.put_i32(menu + field::ConstructionSetup_step, 510);
                            self.playSound(22, 4095, 4095);
                        } else {
                            self.playSound(27, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 400);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_chapter,
                            if (self.i32(menu + field::ConstructionSetup_chapter) + dy) < 0 {
                                (self.i32(menu + field::ConstructionSetup_chapter) + dy)
                                    + self.i32(menu + field::ConstructionSetup_chapters)
                            } else if (self.i32(menu + field::ConstructionSetup_chapter) + dy)
                                > (self.i32(menu + field::ConstructionSetup_chapters) - 1)
                            {
                                (self.i32(menu + field::ConstructionSetup_chapter) + dy)
                                    - self.i32(menu + field::ConstructionSetup_chapters)
                            } else {
                                self.i32(menu + field::ConstructionSetup_chapter) + dy
                            },
                        );
                        self.put_i32(menu + field::ConstructionSetup_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                510 => {
                    count2 = 0;
                    match self.i32(menu + field::ConstructionSetup_chapter) {
                        0 => {
                            self.put_i32(
                                menu + field::ConstructionSetup_mission,
                                self.i32(menu + field::ConstructionSetup_selection),
                            );
                            count2 = self.i8((profile + field::SaveProfile_progress) + 0) as i32;
                        }
                        1 => {
                            self.put_i32(
                                menu + field::ConstructionSetup_mission,
                                self.i32(menu + field::ConstructionSetup_selection) + 8,
                            );
                            count2 = self.i8((profile + field::SaveProfile_progress) + 1) as i32;
                        }
                        2 => {
                            self.put_i32(
                                menu + field::ConstructionSetup_mission,
                                self.i32(menu + field::ConstructionSetup_selection) + 16,
                            );
                            count2 = self.i8((profile + field::SaveProfile_progress) + 2) as i32;
                        }
                        3 => {
                            self.put_i32(
                                menu + field::ConstructionSetup_mission,
                                self.i32(menu + field::ConstructionSetup_selection) + 24,
                            );
                            count2 = self.i8((profile + field::SaveProfile_progress) + 3) as i32;
                        }
                        4 => {
                            self.put_i32(
                                menu + field::ConstructionSetup_mission,
                                self.i32(menu + field::ConstructionSetup_selection) + 32,
                            );
                            count2 = self.i8((profile + field::SaveProfile_progress) + 4) as i32;
                        }
                        5 => {
                            self.put_i32(
                                menu + field::ConstructionSetup_mission,
                                self.i32(menu + field::ConstructionSetup_selection) + 48,
                            );
                            count2 = (self.i8((profile + field::SaveProfile_bonusClear) + 0)
                                as i32)
                                + (self.i8((profile + field::SaveProfile_bonusClear) + 1) as i32);
                        }
                        _ => {}
                    }
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 600);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 500);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_selection,
                            if (self.i32(menu + field::ConstructionSetup_selection) + dy) < 0 {
                                0
                            } else if (self.i32(menu + field::ConstructionSetup_selection) + dy)
                                > (count2 - 1)
                            {
                                count2 - 1
                            } else {
                                self.i32(menu + field::ConstructionSetup_selection) + dy
                            },
                        );
                        if (self.u32(data::buttonsRepeated) & 16) != 0 {
                            self.put_i32(
                                menu + field::ConstructionSetup_first,
                                if self.i32(menu + field::ConstructionSetup_selection)
                                    < self.i32(menu + field::ConstructionSetup_first)
                                {
                                    self.i32(menu + field::ConstructionSetup_selection)
                                } else {
                                    self.i32(menu + field::ConstructionSetup_first)
                                },
                            );
                        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                            self.put_i32(
                                menu + field::ConstructionSetup_first,
                                if (self.i32(menu + field::ConstructionSetup_selection) - 3)
                                    > self.i32(menu + field::ConstructionSetup_first)
                                {
                                    self.i32(menu + field::ConstructionSetup_selection) - 3
                                } else {
                                    self.i32(menu + field::ConstructionSetup_first)
                                },
                            );
                        }
                        self.put_i32(menu + field::ConstructionSetup_subCursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                    choice1 = 520;
                    continue 'cases1;
                }
                520 => {
                    if self.i32(data::networkStageSelection) == 1 {
                        break 'cases1;
                    }
                    if self.i32(data::networkStageSelection) == 2 {
                        self.put_i32(menu + field::ConstructionSetup_screen, 2);
                        self.put_i32(menu + field::ConstructionSetup_step, 900);
                        break 'cases1;
                    }
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_mission,
                            self.i32(menu + field::ConstructionSetup_selection) + 40,
                        );
                        self.put_i32(menu + field::ConstructionSetup_step, 600);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 400);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_selection,
                            if (self.i32(menu + field::ConstructionSetup_selection) + dy) < 0 {
                                (self.i32(menu + field::ConstructionSetup_selection) + dy) + 4
                            } else if (self.i32(menu + field::ConstructionSetup_selection) + dy)
                                > (4 - 1)
                            {
                                (self.i32(menu + field::ConstructionSetup_selection) + dy) - 4
                            } else {
                                self.i32(menu + field::ConstructionSetup_selection) + dy
                            },
                        );
                        self.put_i32(menu + field::ConstructionSetup_subCursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                530 => {
                    if self.i32(data::networkStageSelection) == 1 {
                        break 'cases1;
                    }
                    if self.i32(data::networkStageSelection) == 2 {
                        self.put_i32(menu + field::ConstructionSetup_screen, 2);
                        self.put_i32(menu + field::ConstructionSetup_step, 900);
                        break 'cases1;
                    }
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_mission,
                            self.i32(menu + field::ConstructionSetup_selection) + 44,
                        );
                        self.put_i32(menu + field::ConstructionSetup_step, 600);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 400);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_selection,
                            if (self.i32(menu + field::ConstructionSetup_selection) + dy) < 0 {
                                (self.i32(menu + field::ConstructionSetup_selection) + dy) + 4
                            } else if (self.i32(menu + field::ConstructionSetup_selection) + dy)
                                > (4 - 1)
                            {
                                (self.i32(menu + field::ConstructionSetup_selection) + dy) - 4
                            } else {
                                self.i32(menu + field::ConstructionSetup_selection) + dy
                            },
                        );
                        self.put_i32(menu + field::ConstructionSetup_subCursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                600 => {
                    self.loadMissionStage(
                        menu + field::ConstructionSetup_result,
                        self.i32(menu + field::ConstructionSetup_mission),
                    );
                    self.put_i32(
                        menu + field::ConstructionSetup_step,
                        self.i32(menu + field::ConstructionSetup_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                601 => {
                    if self.i32(menu + field::ConstructionSetup_result) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_result, 0);
                        self.loadConstructionMap(menu + field::ConstructionSetup_result);
                        self.put_i32(
                            menu + field::ConstructionSetup_step,
                            self.i32(menu + field::ConstructionSetup_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                602 => {
                    if self.i32(menu + field::ConstructionSetup_result) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_screen, 7);
                        self.put_i32(menu + field::ConstructionSetup_step, 900);
                        if (self.u32(data::missionRules) & 4) != 0 {
                            self.put_i32(menu + field::ConstructionSetup_screen, 1);
                        }
                    }
                    break 'cases1;
                }
                700 => {
                    self.startSaveTask(
                        5,
                        self.i32(menu + field::ConstructionSetup_group),
                        menu + field::ConstructionSetup_result,
                    );
                    self.put_i32(
                        menu + field::ConstructionSetup_step,
                        self.i32(menu + field::ConstructionSetup_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                701 => {
                    if (self.i32(menu + field::ConstructionSetup_result) & 1) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_screen, 7);
                        self.put_i32(menu + field::ConstructionSetup_step, 900);
                        if (self.u32(data::missionRules) & 4) != 0 {
                            self.put_i32(menu + field::ConstructionSetup_screen, 1);
                        } else if self.u16(stage + field::MissionStage_editPasswordLength) != 0 {
                            self.put_i32(menu + field::ConstructionSetup_step, 800);
                        }
                    } else if (self.i32(menu + field::ConstructionSetup_result) & 6) != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 400);
                    }
                    break 'cases1;
                }
                800 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_step,
                            self.i32(menu + field::ConstructionSetup_step)
                                .wrapping_add(1),
                        );
                        self.playSound(22, 4095, 4095);
                    }
                    break 'cases1;
                }
                801 => {
                    self.memset(menu + field::ConstructionSetup_password, 0, 24);
                    self.put_u16(menu + field::ConstructionSetup_length, 0);
                    self.startKeyboard(
                        menu + field::ConstructionSetup_password,
                        menu + field::ConstructionSetup_length,
                        12,
                        5,
                    );
                    self.put_i32(
                        menu + field::ConstructionSetup_step,
                        self.i32(menu + field::ConstructionSetup_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                802 => {
                    if self.updateKeyboard() != 0 {
                        if self.memcmp(
                            menu + field::ConstructionSetup_password,
                            stage + field::MissionStage_editPassword,
                            12,
                        ) != 0
                        {
                            self.put_i32(menu + field::ConstructionSetup_retry, 0);
                            self.put_i32(menu + field::ConstructionSetup_step, 803);
                        } else {
                            self.put_i32(menu + field::ConstructionSetup_step, 900);
                        }
                    }
                    return;
                }
                803 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i32(menu + field::ConstructionSetup_retry) == 0 {
                            self.put_i32(menu + field::ConstructionSetup_step, 801);
                            self.playSound(22, 4095, 4095);
                        } else {
                            self.put_i32(menu + field::ConstructionSetup_step, 400);
                            self.playSound(84, 4095, 4095);
                        }
                    } else if dy != 0 {
                        self.put_i32(
                            menu + field::ConstructionSetup_retry,
                            if (self.i32(menu + field::ConstructionSetup_retry) + dy) < 0 {
                                (self.i32(menu + field::ConstructionSetup_retry) + dy) + 2
                            } else if (self.i32(menu + field::ConstructionSetup_retry) + dy)
                                > (2 - 1)
                            {
                                (self.i32(menu + field::ConstructionSetup_retry) + dy) - 2
                            } else {
                                self.i32(menu + field::ConstructionSetup_retry) + dy
                            },
                        );
                        self.put_i32(menu + field::ConstructionSetup_subCursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                900 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::ConstructionSetup_step,
                        self.i32(menu + field::ConstructionSetup_step)
                            .wrapping_add(1),
                    );
                    self.stopMusic(1);
                    break 'cases1;
                }
                901 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::ConstructionSetup_step, 999);
                    }
                    break 'cases1;
                }
                999 => {
                    self.freeTextureGroup(data::constructionSetupTextures);
                    self.put_i32(
                        self.i32(menu + field::ConstructionSetup_next),
                        self.i32(menu + field::ConstructionSetup_screen),
                    );
                    self.endTask(task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawConstructionSetup(menu);
    }
    pub(crate) fn drawConstructionSetup(&self, menu: i32) {
        let locals = self.locals(416);
        let mut profile: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut i: i32 = 0;
        let mut tint: u32 = 0;
        let info = locals.at(0);
        let detail = locals.at(208);
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut x2: i32 = 0;
        let mut y2: i32 = 0;
        let mut x3: i32 = 0;
        let mut y3: i32 = 0;
        let mut row: i32 = 0;
        let mut selected: i32 = 0;
        let mut id: i32 = 0;
        let mut count: i32 = 0;
        let mut x4: i32 = 0;
        let mut y4: i32 = 0;
        let mut x5: i32 = 0;
        let mut y5: i32 = 0;
        let mut row2: i32 = 0;
        let mut id2: i32 = 0;
        let mut x6: i32 = 0;
        let mut y6: i32 = 0;
        let mut row3: i32 = 0;
        let mut id3: i32 = 0;
        let mut x7: i32 = 0;
        let mut y7: i32 = 0;
        let mut x8: i32 = 0;
        let mut y8: i32 = 0;
        profile = data::profileData;
        self.memset(info, 0, 200);
        self.put_i32(info + 0, 5);
        self.put_i32(info + 4, 6);
        self.put_i32(info + 8, 2);
        self.put_i32(info + 12, 9);
        self.put_i32(info + 16, 1);
        self.put_i32(info + 20, 5);
        self.put_i32(info + 24, 8);
        self.put_i32(info + 28, 3);
        self.put_i32(info + 32, 9);
        self.put_i32(info + 36, 6);
        self.put_i32(info + 40, 4);
        self.put_i32(info + 44, 5);
        self.put_i32(info + 48, 7);
        self.put_i32(info + 52, 1);
        self.put_i32(info + 56, 3);
        self.put_i32(info + 60, 6);
        self.put_i32(info + 64, 12);
        self.put_i32(info + 68, 2);
        self.put_i32(info + 72, 6);
        self.put_i32(info + 76, 12);
        self.put_i32(info + 80, 7);
        self.put_i32(info + 84, 5);
        self.put_i32(info + 88, 9);
        self.put_i32(info + 92, 4);
        self.put_i32(info + 96, 3);
        self.put_i32(info + 100, 12);
        self.put_i32(info + 104, 8);
        self.put_i32(info + 108, 7);
        self.put_i32(info + 112, 5);
        self.put_i32(info + 116, 2);
        self.put_i32(info + 120, 6);
        self.put_i32(info + 124, 9);
        self.put_i32(info + 128, 4);
        self.put_i32(info + 132, 5);
        self.put_i32(info + 136, 9);
        self.put_i32(info + 140, 1);
        self.put_i32(info + 144, 4);
        self.put_i32(info + 148, 1);
        self.put_i32(info + 152, 6);
        self.put_i32(info + 156, 5);
        self.put_i32(info + 160, 6);
        self.put_i32(info + 164, 3);
        self.put_i32(info + 168, 5);
        self.put_i32(info + 172, 9);
        self.put_i32(info + 176, 2);
        self.put_i32(info + 180, 8);
        self.put_i32(info + 184, 1);
        self.put_i32(info + 188, 9);
        self.put_i32(info + 192, 10);
        self.put_i32(info + 196, 12);
        self.memset(detail, 0, 200);
        self.put_i32(detail + 0, 9);
        self.put_i32(detail + 4, 9);
        self.put_i32(detail + 8, 8);
        self.put_i32(detail + 12, 1);
        self.put_i32(detail + 16, 2);
        self.put_i32(detail + 20, 17);
        self.put_i32(detail + 24, 9);
        self.put_i32(detail + 28, 9);
        self.put_i32(detail + 32, 9);
        self.put_i32(detail + 36, 0);
        self.put_i32(detail + 40, 10);
        self.put_i32(detail + 44, 9);
        self.put_i32(detail + 48, 2);
        self.put_i32(detail + 52, 15);
        self.put_i32(detail + 56, 9);
        self.put_i32(detail + 60, 9);
        self.put_i32(detail + 64, 0);
        self.put_i32(detail + 68, 8);
        self.put_i32(detail + 72, 8);
        self.put_i32(detail + 76, 6);
        self.put_i32(detail + 80, 2);
        self.put_i32(detail + 84, 8);
        self.put_i32(detail + 88, 18);
        self.put_i32(detail + 92, 14);
        self.put_i32(detail + 96, 1);
        self.put_i32(detail + 100, 7);
        self.put_i32(detail + 104, 1);
        self.put_i32(detail + 108, 6);
        self.put_i32(detail + 112, 17);
        self.put_i32(detail + 116, 2);
        self.put_i32(detail + 120, 9);
        self.put_i32(detail + 124, 17);
        self.put_i32(detail + 128, 8);
        self.put_i32(detail + 132, 13);
        self.put_i32(detail + 136, 8);
        self.put_i32(detail + 140, 0);
        self.put_i32(detail + 144, 16);
        self.put_i32(detail + 148, 19);
        self.put_i32(detail + 152, 12);
        self.put_i32(detail + 156, 2);
        self.put_i32(detail + 160, 0);
        self.put_i32(detail + 164, 1);
        self.put_i32(detail + 168, 2);
        self.put_i32(detail + 172, 6);
        self.put_i32(detail + 176, 0);
        self.put_i32(detail + 180, 1);
        self.put_i32(detail + 184, 2);
        self.put_i32(detail + 188, 6);
        self.put_i32(detail + 192, 9);
        self.put_i32(detail + 196, 9);
        self.put_f32(
            data::stageSelectArrow,
            if (self.f32(data::stageSelectArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::stageSelectArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::stageSelectArrow) + 0.25f32
            },
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawRectangle(0, 256, 0, 480, 272, 0xff000000);
        self.bindTexture(25);
        self.drawSprite(0, 0, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        if (self.i32(menu + field::ConstructionSetup_step) == 800)
            || (self.i32(menu + field::ConstructionSetup_step) == 803)
        {
            self.bindTexture(30);
            self.drawSprite(192, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
            self.drawSprite(224, 248, 0, 64, 16, 64, 0, 64, 16, 0xffffffff);
        } else if self.i32(menu + field::ConstructionSetup_step) != 701 {
            self.bindTexture(24);
            self.drawSprite(112, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
            self.drawSprite(272, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
            self.drawSprite(144, 248, 0, 64, 16, 96, 0, 64, 16, 0xffffffff);
            self.drawSprite(304, 248, 0, 64, 16, 96, 16, 64, 16, 0xffffffff);
        }
        match self.i32(menu + field::ConstructionSetup_step) {
            300 => {
                self.bindTexture(24);
                self.drawSprite(160, 0, 0, 160, 48, 0, 160, 160, 48, 0xffffffff);
                self.drawSprite(
                    192,
                    ((self.i32(menu + field::ConstructionSetup_group) * 32) + 88) as i16,
                    0,
                    96,
                    24,
                    0,
                    64,
                    160,
                    32,
                    0xffffffff,
                );
                self.drawSprite(194, 90, 0, 96, 24, 160, 0, 96, 24, 0xff000000);
                self.drawSprite(192, 88, 0, 96, 24, 160, 0, 96, 24, 0xffffffff);
                self.drawSprite(194, 122, 0, 96, 24, 160, 24, 96, 24, 0xff000000);
                self.drawSprite(192, 120, 0, 96, 24, 160, 24, 96, 24, 0xffffffff);
                self.drawSprite(194, 154, 0, 96, 24, 160, 48, 96, 24, 0xff000000);
                self.drawSprite(192, 152, 0, 96, 24, 160, 48, 96, 24, 0xffffffff);
                self.drawSprite(
                    224,
                    (68.0f32 - self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    32,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (180.0f32 + self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    48,
                    32,
                    16,
                    0xffffffff,
                );
                y = (self.i32(menu + field::ConstructionSetup_group) * 32) + 64;
                x = 280;
                x = x + self.i32(
                    data::constructionCursorX
                        + self.i32(menu + field::ConstructionSetup_cursor) * 4,
                );
                y = y + self.i32(
                    data::constructionCursorY
                        + self.i32(menu + field::ConstructionSetup_cursor) * 4,
                );
                self.bindTexture(24);
                self.drawSprite(x as i16, y as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                if self.i32(menu + field::ConstructionSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::ConstructionSetup_cursor,
                        self.i32(menu + field::ConstructionSetup_cursor)
                            .wrapping_sub(1),
                    );
                }
            }
            400 => {
                self.bindTexture(24);
                self.drawSprite(160, 0, 0, 160, 48, 0, 208, 160, 48, 0xffffffff);
                self.drawSprite(
                    160,
                    ((self.i32(menu + field::ConstructionSetup_source) * 48) + 96) as i16,
                    0,
                    160,
                    32,
                    0,
                    64,
                    160,
                    32,
                    0xffffffff,
                );
                self.drawSprite(162, 98, 0, 160, 32, 0, 96, 160, 32, 0xff000000);
                self.drawSprite(160, 96, 0, 160, 32, 0, 96, 160, 32, 0xffffffff);
                self.drawSprite(162, 146, 0, 160, 32, 0, 128, 160, 32, 0xff000000);
                self.drawSprite(160, 144, 0, 160, 32, 0, 128, 160, 32, 0xffffffff);
                self.drawSprite(
                    224,
                    (72.0f32 - self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    32,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (184.0f32 + self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    48,
                    32,
                    16,
                    0xffffffff,
                );
                y2 = (self.i32(menu + field::ConstructionSetup_source) * 48) + 72;
                x2 = 312;
                x2 = x2
                    + self.i32(
                        data::constructionCursorX
                            + self.i32(menu + field::ConstructionSetup_cursor) * 4,
                    );
                y2 = y2
                    + self.i32(
                        data::constructionCursorY
                            + self.i32(menu + field::ConstructionSetup_cursor) * 4,
                    );
                self.bindTexture(24);
                self.drawSprite(x2 as i16, y2 as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                if self.i32(menu + field::ConstructionSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::ConstructionSetup_cursor,
                        self.i32(menu + field::ConstructionSetup_cursor)
                            .wrapping_sub(1),
                    );
                }
            }
            500 | 510 => {
                self.bindTexture(26);
                self.drawSprite(160, 0, 0, 160, 48, 0, 64, 160, 48, 0xffffffff);
                self.bindTexture(27);
                self.drawSprite(0, 0, 0, 96, 240, 216, 0, 16, 240, 0xffffffff);
                self.bindTexture(26);
                self.drawSprite(
                    4,
                    ((self.i32(menu + field::ConstructionSetup_chapter) * 32) + 8) as i16,
                    0,
                    96,
                    64,
                    160,
                    0,
                    96,
                    64,
                    0xffffffff,
                );
                self.bindTexture(27);
                i = 0;
                'cycle2: while i < self.i32(menu + field::ConstructionSetup_chapters) {
                    if self.i32(menu + field::ConstructionSetup_chapter) == i {
                        self.drawSprite(
                            0,
                            ((i * 32) + 32) as i16,
                            0,
                            96,
                            32,
                            96,
                            (i * 32) as u16,
                            96,
                            32,
                            0xffffffff,
                        );
                    } else {
                        self.drawSprite(
                            0,
                            ((i * 32) + 32) as i16,
                            0,
                            96,
                            32,
                            0,
                            (i * 32) as u16,
                            96,
                            32,
                            0xffffffff,
                        );
                    }
                    i = i.wrapping_add(1);
                }
                'cycle3: while i < 6 {
                    self.drawSprite(
                        0,
                        ((i * 32) + 32) as i16,
                        0,
                        96,
                        32,
                        0,
                        192,
                        96,
                        32,
                        0xffffffff,
                    );
                    i = i.wrapping_add(1);
                }
                if self.i32(menu + field::ConstructionSetup_step) == 500 {
                    self.bindTexture(26);
                    self.drawSprite(
                        32,
                        (12.0f32 - self.f32(data::stageSelectArrow)) as i16,
                        0,
                        32,
                        16,
                        0,
                        32,
                        32,
                        16,
                        0xffffffff,
                    );
                    self.drawSprite(
                        32,
                        (228.0f32 + self.f32(data::stageSelectArrow)) as i16,
                        0,
                        32,
                        16,
                        0,
                        48,
                        32,
                        16,
                        0xffffffff,
                    );
                }
                y3 = (self.i32(menu + field::ConstructionSetup_chapter) * 32) + 16;
                x3 = 76;
                x3 = x3
                    + self.i32(
                        data::constructionCursorX
                            + self.i32(menu + field::ConstructionSetup_cursor) * 4,
                    );
                y3 = y3
                    + self.i32(
                        data::constructionCursorY
                            + self.i32(menu + field::ConstructionSetup_cursor) * 4,
                    );
                self.bindTexture(24);
                self.drawSprite(x3 as i16, y3 as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                if self.i32(menu + field::ConstructionSetup_cursor) != 0 {
                    self.put_i32(
                        menu + field::ConstructionSetup_cursor,
                        self.i32(menu + field::ConstructionSetup_cursor)
                            .wrapping_sub(1),
                    );
                }
                if self.i32(menu + field::ConstructionSetup_step) == 510 {
                    row = 0;
                    selected = self.i32(menu + field::ConstructionSetup_selection)
                        - self.i32(menu + field::ConstructionSetup_first);
                    if self.i32(menu + field::ConstructionSetup_chapter) == 5 {
                        row = 48;
                    }
                    self.bindTexture(28);
                    self.drawSprite(
                        128,
                        ((row + 48) + (selected * 48)) as i16,
                        0,
                        224,
                        24,
                        0,
                        480,
                        224,
                        24,
                        0xffffffff,
                    );
                    if self.i32(menu + field::ConstructionSetup_chapter) != 5 {
                        self.drawSprite(
                            130,
                            ((row + 50) + (selected * 48)) as i16,
                            0,
                            64,
                            24,
                            320,
                            ((self.i32(menu + field::ConstructionSetup_selection) * 24) + 288)
                                as u16,
                            64,
                            24,
                            0xff000000,
                        );
                    } else {
                        self.drawSprite(
                            130,
                            ((row + 50) + (selected * 48)) as i16,
                            0,
                            64,
                            24,
                            416,
                            ((self.i32(menu + field::ConstructionSetup_selection) * 24) + 288)
                                as u16,
                            64,
                            24,
                            0xff000000,
                        );
                    }
                    i = self.i32(menu + field::ConstructionSetup_first);
                    'cycle4: while i < (self.i32(menu + field::ConstructionSetup_first) + 4) {
                        id = 0;
                        count = 0;
                        match self.i32(menu + field::ConstructionSetup_chapter) {
                            0 => {
                                id = i;
                                count = self.i8((profile + field::SaveProfile_progress) + 0) as i32;
                            }
                            1 => {
                                id = i + 8;
                                count = self.i8((profile + field::SaveProfile_progress) + 1) as i32;
                            }
                            2 => {
                                id = i + 16;
                                count = self.i8((profile + field::SaveProfile_progress) + 2) as i32;
                            }
                            3 => {
                                id = i + 24;
                                count = self.i8((profile + field::SaveProfile_progress) + 3) as i32;
                            }
                            4 => {
                                id = i + 32;
                                count = self.i8((profile + field::SaveProfile_progress) + 4) as i32;
                            }
                            5 => {
                                id = i + 48;
                                count = (self.i8((profile + field::SaveProfile_bonusClear) + 0)
                                    as i32)
                                    + (self.i8((profile + field::SaveProfile_bonusClear) + 1)
                                        as i32);
                            }
                            _ => {}
                        }
                        if i == count {
                            break 'cycle4;
                        }
                        if self.i32(menu + field::ConstructionSetup_chapter) != 5 {
                            u = (id / 16) * 160;
                            v = (id % 16) * 24;
                        } else {
                            u = ((id - 8) / 16) * 160;
                            v = ((id - 8) % 16) * 24;
                        }
                        tint = if i == self.i32(menu + field::ConstructionSetup_selection) {
                            0xffffffff
                        } else {
                            0xc0ffffff
                        };
                        self.bindTexture(28);
                        if self.i32(menu + field::ConstructionSetup_chapter) != 5 {
                            self.drawSprite(
                                128,
                                (row + 48) as i16,
                                0,
                                64,
                                24,
                                320,
                                ((i * 24) + 288) as u16,
                                64,
                                24,
                                tint,
                            );
                        } else {
                            self.drawSprite(
                                128,
                                (row + 48) as i16,
                                0,
                                64,
                                24,
                                416,
                                ((i * 24) + 288) as u16,
                                64,
                                24,
                                tint,
                            );
                        }
                        if i == self.i32(menu + field::ConstructionSetup_selection) {
                            if self.i32(menu + field::ConstructionSetup_chapter) != 5 {
                                self.drawSprite(
                                    194,
                                    ((selected * 48) + 50) as i16,
                                    0,
                                    160,
                                    24,
                                    u as u16,
                                    v as u16,
                                    160,
                                    24,
                                    0xff000000,
                                );
                            } else {
                                self.drawSprite(
                                    194,
                                    ((selected * 48) + 98) as i16,
                                    0,
                                    160,
                                    24,
                                    u as u16,
                                    v as u16,
                                    160,
                                    24,
                                    0xff000000,
                                );
                            }
                        }
                        self.drawSprite(
                            192,
                            (row + 48) as i16,
                            0,
                            160,
                            24,
                            u as u16,
                            v as u16,
                            160,
                            24,
                            tint,
                        );
                        self.bindTexture(26);
                        self.drawSprite(352, (row + 48) as i16, 0, 80, 40, 160, 64, 80, 40, tint);
                        self.bindTexture(29);
                        u = (self.i32(info + id * 4) / 10) * 64;
                        v = (self.i32(info + id * 4) % 10) * 24;
                        self.drawSprite(
                            352,
                            (row + 48) as i16,
                            0,
                            64,
                            24,
                            u as u16,
                            v as u16,
                            64,
                            24,
                            tint,
                        );
                        u = (self.i32(detail + id * 4) / 10) * 64;
                        v = (self.i32(detail + id * 4) % 10) * 24;
                        self.drawSprite(
                            368,
                            (row + 64) as i16,
                            0,
                            64,
                            24,
                            (u + 128) as u16,
                            v as u16,
                            64,
                            24,
                            tint,
                        );
                        row = row + 48;
                        i = i.wrapping_add(1);
                    }
                    self.bindTexture(26);
                    if self.i32(menu + field::ConstructionSetup_chapter) != 5 {
                        self.drawSprite(
                            144,
                            (24.0f32 - self.f32(data::stageSelectArrow)) as i16,
                            0,
                            32,
                            16,
                            0,
                            32,
                            32,
                            16,
                            0xffffffff,
                        );
                        self.drawSprite(
                            144,
                            (224.0f32 + self.f32(data::stageSelectArrow)) as i16,
                            0,
                            32,
                            16,
                            0,
                            48,
                            32,
                            16,
                            0xffffffff,
                        );
                        y4 = (selected * 48) + 24;
                        x4 = 180;
                        x4 = x4
                            + self.i32(
                                data::constructionCursorX
                                    + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                            );
                        y4 = y4
                            + self.i32(
                                data::constructionCursorY
                                    + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                            );
                        self.bindTexture(24);
                        self.drawSprite(x4 as i16, y4 as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                        if self.i32(menu + field::ConstructionSetup_subCursor) != 0 {
                            self.put_i32(
                                menu + field::ConstructionSetup_subCursor,
                                self.i32(menu + field::ConstructionSetup_subCursor)
                                    .wrapping_sub(1),
                            );
                        }
                    } else {
                        self.drawSprite(
                            144,
                            (72.0f32 - self.f32(data::stageSelectArrow)) as i16,
                            0,
                            32,
                            16,
                            0,
                            32,
                            32,
                            16,
                            0xffffffff,
                        );
                        self.drawSprite(
                            144,
                            (176.0f32 + self.f32(data::stageSelectArrow)) as i16,
                            0,
                            32,
                            16,
                            0,
                            48,
                            32,
                            16,
                            0xffffffff,
                        );
                        y5 = (selected * 48) + 72;
                        x5 = 180;
                        x5 = x5
                            + self.i32(
                                data::constructionCursorX
                                    + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                            );
                        y5 = y5
                            + self.i32(
                                data::constructionCursorY
                                    + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                            );
                        self.bindTexture(24);
                        self.drawSprite(x5 as i16, y5 as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                        if self.i32(menu + field::ConstructionSetup_subCursor) != 0 {
                            self.put_i32(
                                menu + field::ConstructionSetup_subCursor,
                                self.i32(menu + field::ConstructionSetup_subCursor)
                                    .wrapping_sub(1),
                            );
                        }
                    }
                }
            }
            520 => {
                row2 = 0;
                self.bindTexture(26);
                self.drawSprite(160, 0, 0, 160, 48, 0, 64, 160, 48, 0xffffffff);
                self.bindTexture(28);
                self.drawSprite(
                    128,
                    ((self.i32(menu + field::ConstructionSetup_selection) * 48) + 48) as i16,
                    0,
                    224,
                    24,
                    0,
                    480,
                    224,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    130,
                    ((self.i32(menu + field::ConstructionSetup_selection) * 48) + 50) as i16,
                    0,
                    64,
                    24,
                    320,
                    ((self.i32(menu + field::ConstructionSetup_selection) * 24) + 288) as u16,
                    64,
                    24,
                    0xff000000,
                );
                i = 0;
                'cycle6: while i < 4 {
                    id2 = i + 40;
                    tint = if i == self.i32(menu + field::ConstructionSetup_selection) {
                        0xffffffff
                    } else {
                        0xc0ffffff
                    };
                    self.bindTexture(28);
                    self.drawSprite(
                        128,
                        (row2 + 48) as i16,
                        0,
                        64,
                        24,
                        320,
                        ((i * 24) + 288) as u16,
                        64,
                        24,
                        tint,
                    );
                    if i == self.i32(menu + field::ConstructionSetup_selection) {
                        self.drawSprite(
                            194,
                            ((self.i32(menu + field::ConstructionSetup_selection) * 48) + 50)
                                as i16,
                            0,
                            160,
                            24,
                            0,
                            ((i * 24) + 384) as u16,
                            160,
                            24,
                            0xff000000,
                        );
                    }
                    self.drawSprite(
                        192,
                        (row2 + 48) as i16,
                        0,
                        160,
                        24,
                        0,
                        ((i * 24) + 384) as u16,
                        160,
                        24,
                        tint,
                    );
                    self.bindTexture(26);
                    self.drawSprite(352, (row2 + 48) as i16, 0, 80, 40, 160, 64, 80, 40, tint);
                    self.bindTexture(29);
                    u = (self.i32(info + id2 * 4) / 10) * 64;
                    v = (self.i32(info + id2 * 4) % 10) * 24;
                    self.drawSprite(
                        352,
                        (row2 + 48) as i16,
                        0,
                        64,
                        24,
                        u as u16,
                        v as u16,
                        64,
                        24,
                        tint,
                    );
                    u = (self.i32(detail + id2 * 4) / 10) * 64;
                    v = (self.i32(detail + id2 * 4) % 10) * 24;
                    self.drawSprite(
                        368,
                        (row2 + 64) as i16,
                        0,
                        64,
                        24,
                        (u + 128) as u16,
                        v as u16,
                        64,
                        24,
                        tint,
                    );
                    row2 = row2 + 48;
                    i = i.wrapping_add(1);
                }
                self.bindTexture(26);
                self.drawSprite(
                    144,
                    (24.0f32 - self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    32,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    144,
                    (224.0f32 + self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    48,
                    32,
                    16,
                    0xffffffff,
                );
                y6 = (self.i32(menu + field::ConstructionSetup_selection) * 48) + 24;
                x6 = 180;
                x6 = x6
                    + self.i32(
                        data::constructionCursorX
                            + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                    );
                y6 = y6
                    + self.i32(
                        data::constructionCursorY
                            + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                    );
                self.bindTexture(24);
                self.drawSprite(x6 as i16, y6 as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                if self.i32(menu + field::ConstructionSetup_subCursor) != 0 {
                    self.put_i32(
                        menu + field::ConstructionSetup_subCursor,
                        self.i32(menu + field::ConstructionSetup_subCursor)
                            .wrapping_sub(1),
                    );
                }
            }
            530 => {
                row3 = 0;
                self.bindTexture(26);
                self.drawSprite(160, 0, 0, 160, 48, 0, 64, 160, 48, 0xffffffff);
                self.bindTexture(28);
                self.drawSprite(
                    128,
                    ((self.i32(menu + field::ConstructionSetup_selection) * 48) + 48) as i16,
                    0,
                    224,
                    24,
                    0,
                    480,
                    224,
                    24,
                    0xffffffff,
                );
                self.drawSprite(
                    130,
                    ((self.i32(menu + field::ConstructionSetup_selection) * 48) + 50) as i16,
                    0,
                    64,
                    24,
                    320,
                    ((self.i32(menu + field::ConstructionSetup_selection) * 24) + 288) as u16,
                    64,
                    24,
                    0xff000000,
                );
                i = 0;
                'cycle7: while i < 4 {
                    id3 = i + 44;
                    tint = if i == self.i32(menu + field::ConstructionSetup_selection) {
                        0xffffffff
                    } else {
                        0xc0ffffff
                    };
                    self.bindTexture(28);
                    self.drawSprite(
                        128,
                        (row3 + 48) as i16,
                        0,
                        64,
                        24,
                        320,
                        ((i * 24) + 288) as u16,
                        64,
                        24,
                        tint,
                    );
                    if i == self.i32(menu + field::ConstructionSetup_selection) {
                        self.drawSprite(
                            194,
                            ((self.i32(menu + field::ConstructionSetup_selection) * 48) + 50)
                                as i16,
                            0,
                            160,
                            24,
                            160,
                            ((i * 24) + 384) as u16,
                            160,
                            24,
                            0xff000000,
                        );
                    }
                    self.drawSprite(
                        192,
                        (row3 + 48) as i16,
                        0,
                        160,
                        24,
                        160,
                        ((i * 24) + 384) as u16,
                        160,
                        24,
                        tint,
                    );
                    self.bindTexture(26);
                    self.drawSprite(352, (row3 + 48) as i16, 0, 80, 40, 160, 64, 80, 40, tint);
                    self.bindTexture(29);
                    u = (self.i32(info + id3 * 4) / 10) * 64;
                    v = (self.i32(info + id3 * 4) % 10) * 24;
                    self.drawSprite(
                        352,
                        (row3 + 48) as i16,
                        0,
                        64,
                        24,
                        u as u16,
                        v as u16,
                        64,
                        24,
                        tint,
                    );
                    u = (self.i32(detail + id3 * 4) / 10) * 64;
                    v = (self.i32(detail + id3 * 4) % 10) * 24;
                    self.drawSprite(
                        368,
                        (row3 + 64) as i16,
                        0,
                        64,
                        24,
                        (u + 128) as u16,
                        v as u16,
                        64,
                        24,
                        tint,
                    );
                    row3 = row3 + 48;
                    i = i.wrapping_add(1);
                }
                self.bindTexture(26);
                self.drawSprite(
                    144,
                    (24.0f32 - self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    32,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    144,
                    (224.0f32 + self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    48,
                    32,
                    16,
                    0xffffffff,
                );
                y7 = (self.i32(menu + field::ConstructionSetup_selection) * 48) + 24;
                x7 = 180;
                x7 = x7
                    + self.i32(
                        data::constructionCursorX
                            + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                    );
                y7 = y7
                    + self.i32(
                        data::constructionCursorY
                            + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                    );
                self.bindTexture(24);
                self.drawSprite(x7 as i16, y7 as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                if self.i32(menu + field::ConstructionSetup_subCursor) != 0 {
                    self.put_i32(
                        menu + field::ConstructionSetup_subCursor,
                        self.i32(menu + field::ConstructionSetup_subCursor)
                            .wrapping_sub(1),
                    );
                }
            }
            800 => {
                self.bindTexture(30);
                self.drawSprite(78, 91, 0, 32, 64, 0, 192, 32, 64, 0xffffffff);
                self.drawSprite(110, 91, 0, 256, 64, 32, 192, 192, 64, 0xffffffff);
                self.drawSprite(366, 91, 0, 32, 64, 224, 192, 32, 64, 0xffffffff);
                self.drawSprite(112, 104, 0, 256, 32, 0, 128, 256, 32, 0xff000000);
            }
            803 => {
                self.bindTexture(30);
                self.drawSprite(78, 63, 0, 32, 64, 0, 192, 32, 64, 0xffffffff);
                self.drawSprite(110, 63, 0, 256, 64, 32, 192, 192, 64, 0xffffffff);
                self.drawSprite(366, 63, 0, 32, 64, 224, 192, 32, 64, 0xffffffff);
                self.drawSprite(112, 76, 0, 256, 32, 0, 160, 256, 32, 0xff000000);
                self.drawSprite(192, 132, 0, 96, 96, 32, 80, 48, 48, 0xffffffff);
                self.drawSprite(
                    208,
                    ((self.i32(menu + field::ConstructionSetup_retry) * 32) + 152) as i16,
                    0,
                    64,
                    24,
                    64,
                    32,
                    64,
                    24,
                    0xffffffff,
                );
                self.drawSprite(208, 152, 0, 64, 24, 128, 0, 64, 24, 0xffffffff);
                self.drawSprite(208, 184, 0, 64, 24, 128, 24, 64, 24, 0xffffffff);
                self.drawSprite(
                    224,
                    (136.0f32 - self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    32,
                    32,
                    16,
                    0xffffffff,
                );
                self.drawSprite(
                    224,
                    (208.0f32 + self.f32(data::stageSelectArrow)) as i16,
                    0,
                    32,
                    16,
                    0,
                    48,
                    32,
                    16,
                    0xffffffff,
                );
                y8 = (self.i32(menu + field::ConstructionSetup_retry) * 32) + 128;
                x8 = 272;
                x8 = x8
                    + self.i32(
                        data::constructionCursorX
                            + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                    );
                y8 = y8
                    + self.i32(
                        data::constructionCursorY
                            + self.i32(menu + field::ConstructionSetup_subCursor) * 4,
                    );
                self.bindTexture(24);
                self.drawSprite(x8 as i16, y8 as i16, 0, 32, 48, 64, 0, 32, 48, 0xffffffff);
                if self.i32(menu + field::ConstructionSetup_subCursor) != 0 {
                    self.put_i32(
                        menu + field::ConstructionSetup_subCursor,
                        self.i32(menu + field::ConstructionSetup_subCursor)
                            .wrapping_sub(1),
                    );
                }
            }
            _ => {}
        }
    }
}
