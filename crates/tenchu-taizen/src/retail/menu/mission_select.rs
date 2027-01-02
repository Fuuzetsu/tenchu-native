use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startMissionMenu(&self, next: i32) {
        let menu: i32 = self.createTask(
            data::updateMissionMenu,
            0x3a98,
            164,
            1,
            2,
            data::missionMenuName,
            0,
            0,
            0,
        );
        let profile: i32 = data::profileData;
        self.put_i32(menu + field::MissionMenu_step, 0);
        self.put_i32(menu + field::MissionMenu_next, next);
        self.put_i32(self.i32(menu + field::MissionMenu_next), 0);
        if (self.i8(data::currentStage + field::MissionStage_storyMission) as i32) > 47 {
            self.put_i32(
                menu + field::MissionMenu_lastCharacterIndex,
                self.i8(profile + field::SaveProfile_rosterLimit) as i32,
            );
        } else if (self.u32(data::missionRules) & 1) != 0 {
            self.put_i32(menu + field::MissionMenu_lastCharacterIndex, 4);
        } else if ((self.u32(data::missionRules) & 16) != 0)
            || ((self.u32(data::missionRules) & 2) != 0)
        {
            self.put_i32(
                menu + field::MissionMenu_lastCharacterIndex,
                self.i8(profile + field::SaveProfile_rosterLimit) as i32,
            );
        } else {
            self.put_i32(menu + field::MissionMenu_lastCharacterIndex, 4);
        }
        self.put_i32(data::characterSelectionCommand, 0);
    }
    pub(crate) fn startNetworkCharacterMenu(&self, next: i32, network: i32, priority: i32) {
        let menu: i32 = self.createTask(
            data::updateMissionMenu,
            0x3a98,
            164,
            1,
            2,
            data::missionMenuName,
            0,
            0,
            0,
        );
        let profile: i32 = data::profileData;
        self.put_i32(menu + field::MissionMenu_step, 0);
        self.put_i32(menu + field::MissionMenu_next, next);
        self.put_i32(self.i32(menu + field::MissionMenu_next), 0);
        self.put_i32(menu + field::MissionMenu_network, network);
        self.put_i32(menu + field::MissionMenu_priority, priority);
        self.put_i32(
            menu + field::MissionMenu_lastCharacterIndex,
            self.i8(profile + field::SaveProfile_rosterLimit) as i32,
        );
        self.put_i32(data::characterSelectionCommand, 0);
    }
    pub(crate) fn pauseCharacterSelection(&self) {
        self.put_i32(data::characterSelectionCommand, 1);
    }
    pub(crate) fn cancelCharacterSelection(&self) {
        self.put_i32(data::characterSelectionCommand, 2);
    }
    pub(crate) fn availableMissions(&self, story: i32) -> i32 {
        let profile: i32 = data::profileData;
        let mut count: i32 = 0;
        match story {
            0 => count = self.i8((profile + field::SaveProfile_progress) + 0) as i32,
            1 => count = self.i8((profile + field::SaveProfile_progress) + 1) as i32,
            2 => count = self.i8((profile + field::SaveProfile_progress) + 2) as i32,
            3 => count = self.i8((profile + field::SaveProfile_progress) + 3) as i32,
            4 => count = self.i8((profile + field::SaveProfile_progress) + 4) as i32,
            _ => {}
        }
        if (self.u32(data::missionRules) & 2) != 0 {
            count = if (count - 1) < 0 {
                0
            } else if (count - 1) > 8 {
                8
            } else {
                count - 1
            };
        }
        count
    }
    pub(crate) fn updateMissionMenu(&self, task: i32) {
        let mut last: i32 = 0;
        let mut id: i32 = 0;
        let mut id2: i32 = 0;
        let mut id3: i32 = 0;
        let menu: i32 = task;
        let stage: i32 = data::currentStage;
        let profile: i32 = data::profileData;
        let mut vertical: i32 = 0;
        let mut horizontal: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            vertical = vertical.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            vertical = vertical.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & ((128 | 256) as u32)) != 0 {
            horizontal = horizontal.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & ((32 | 512) as u32)) != 0 {
            horizontal = horizontal.wrapping_add(1);
        }
        let mut choice1 = self.i32(menu + field::MissionMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    if ((self.u32(data::missionRules) & 16) != 0)
                        && (self.i8(stage + field::MissionStage_character) != 0)
                    {
                        self.put_i32(menu + field::MissionMenu_result, 1);
                        self.put_i32(menu + field::MissionMenu_step, 900);
                        break 'cases1;
                    }
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i32(menu + field::MissionMenu_loaded, 0);
                    self.loadTextureGroup(
                        data::missionMenuTextures,
                        data::missionMenuArchive,
                        menu + field::MissionMenu_loaded,
                    );
                    self.put_i32(
                        menu + field::MissionMenu_step,
                        self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.i32(menu + field::MissionMenu_loaded) != 0 {
                        self.put_i32(
                            menu + field::MissionMenu_step,
                            self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    self.freeTexture(138);
                    self.put_i32(menu + field::MissionMenu_portraitLoaded, 0);
                    self.loadTexture(
                        138,
                        data::portraitArchive,
                        self.i32((data::portraitTextures + 32) + field::TextureEntry_offset),
                        self.i32((data::portraitTextures + 32) + field::TextureEntry_size),
                        0,
                        menu + field::MissionMenu_portraitLoaded,
                    );
                    self.put_i32(
                        menu + field::MissionMenu_step,
                        self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.i32(menu + field::MissionMenu_portraitLoaded) != 0 {
                        self.put_i32(menu + field::MissionMenu_step, 100);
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
                        menu + field::MissionMenu_step,
                        self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                    );
                    self.startMusic(data::missionMenuMusic, 0);
                    break 'cases1;
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::MissionMenu_step, 200);
                    }
                    break 'cases1;
                }
                200 => {
                    if self.i32(data::characterSelectionCommand) == 1 {
                        break 'cases1;
                    }
                    if self.i32(data::characterSelectionCommand) == 2 {
                        self.put_i32(menu + field::MissionMenu_result, 2);
                        self.put_i32(menu + field::MissionMenu_step, 800);
                        break 'cases1;
                    }
                    self.freeTexture(139);
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i8((profile + field::SaveProfile_locked)
                            + self.i32(
                                data::menuCharacters
                                    + self.i32(menu + field::MissionMenu_character) * 4,
                            ) * 1)
                            != 0
                        {
                            self.playSound(27, 4095, 4095);
                        } else {
                            self.put_i32(
                                menu + field::MissionMenu_story,
                                self.i32(
                                    data::menuStories
                                        + (if self.i32(menu + field::MissionMenu_character) < 0 {
                                            4
                                        } else if self.i32(menu + field::MissionMenu_character) > 4
                                        {
                                            0
                                        } else {
                                            self.i32(menu + field::MissionMenu_character)
                                        }) * 4,
                                ),
                            );
                            self.put_i32(menu + field::MissionMenu_step, 204);
                            if !((self.u32(data::missionRules) & ((1 | 2) as u32)) != 0)
                                || ((self.i8(data::currentStage + field::MissionStage_storyMission)
                                    as i32)
                                    > 47)
                            {
                                self.put_i32(menu + field::MissionMenu_result, 1);
                                self.put_i32(menu + field::MissionMenu_step, 800);
                            }
                            self.playSound(22, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        if !(self.i32(menu + field::MissionMenu_network) != 0) {
                            self.put_i32(menu + field::MissionMenu_result, 2);
                            self.put_i32(menu + field::MissionMenu_step, 800);
                            self.playSound(84, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        id = self.i32(
                            data::menuCharacters
                                + self.i32(menu + field::MissionMenu_character) * 4,
                        );
                        if !(self.i8((profile + field::SaveProfile_locked) + id) != 0) {
                            self.put_i32(menu + field::MissionMenu_nameLoaded, 0);
                            self.loadTexture(
                                139,
                                data::characterInfoArchive,
                                self.i32(
                                    (data::characterInfoTextures + id * 16)
                                        + field::TextureEntry_offset,
                                ),
                                self.i32(
                                    (data::characterInfoTextures + id * 16)
                                        + field::TextureEntry_size,
                                ),
                                0,
                                menu + field::MissionMenu_nameLoaded,
                            );
                            self.put_i32(
                                menu + field::MissionMenu_step,
                                self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                            );
                            self.playSound(51, 4095, 4095);
                        }
                    } else if vertical != 0 {
                        self.put_i32(
                            menu + field::MissionMenu_character,
                            if (self.i32(menu + field::MissionMenu_character) + vertical) < 0 {
                                (self.i32(menu + field::MissionMenu_lastCharacterIndex)
                                    + (self.i32(menu + field::MissionMenu_character) + vertical))
                                    + 1
                            } else if (self.i32(menu + field::MissionMenu_character) + vertical)
                                > self.i32(menu + field::MissionMenu_lastCharacterIndex)
                            {
                                ((self.i32(menu + field::MissionMenu_character) + vertical)
                                    - self.i32(menu + field::MissionMenu_lastCharacterIndex))
                                    - 1
                            } else {
                                self.i32(menu + field::MissionMenu_character) + vertical
                            },
                        );
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                201 => {
                    self.put_i32(
                        menu + field::MissionMenu_characterFrame,
                        self.i32(menu + field::MissionMenu_characterFrame)
                            .wrapping_add(1),
                    );
                    if self.i32(menu + field::MissionMenu_characterFrame) >= 6 {
                        self.put_i32(menu + field::MissionMenu_step, 202);
                    }
                    break 'cases1;
                }
                202 => {
                    if self.i32(data::characterSelectionCommand) == 1 {
                        break 'cases1;
                    }
                    if self.i32(data::characterSelectionCommand) == 2 {
                        self.put_i32(menu + field::MissionMenu_result, 2);
                        self.put_i32(menu + field::MissionMenu_step, 800);
                        break 'cases1;
                    }
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            menu + field::MissionMenu_story,
                            self.i32(
                                data::menuStories
                                    + (if self.i32(menu + field::MissionMenu_character) < 0 {
                                        4
                                    } else if self.i32(menu + field::MissionMenu_character) > 4 {
                                        0
                                    } else {
                                        self.i32(menu + field::MissionMenu_character)
                                    }) * 4,
                            ),
                        );
                        self.put_i32(menu + field::MissionMenu_step, 300);
                        if !((self.u32(data::missionRules) & ((1 | 2) as u32)) != 0)
                            || ((self.i8(data::currentStage + field::MissionStage_storyMission)
                                as i32)
                                > 47)
                        {
                            self.put_i32(menu + field::MissionMenu_result, 1);
                            self.put_i32(menu + field::MissionMenu_step, 800);
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(
                            menu + field::MissionMenu_step,
                            self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                        );
                        self.playSound(14, 4095, 4095);
                    }
                    break 'cases1;
                }
                203 => {
                    self.put_i32(
                        menu + field::MissionMenu_characterFrame,
                        self.i32(menu + field::MissionMenu_characterFrame)
                            .wrapping_sub(1),
                    );
                    if self.i32(menu + field::MissionMenu_characterFrame) <= 0 {
                        self.put_i32(menu + field::MissionMenu_step, 200);
                    }
                    break 'cases1;
                }
                204 => {
                    self.put_i32(
                        menu + field::MissionMenu_characterFrame,
                        self.i32(menu + field::MissionMenu_characterFrame)
                            .wrapping_add(1),
                    );
                    if self.i32(menu + field::MissionMenu_characterFrame) >= 6 {
                        self.put_i32(menu + field::MissionMenu_step, 300);
                    }
                    break 'cases1;
                }
                300 => {
                    self.put_i32(menu + field::MissionMenu_selection, 0);
                    self.put_i32(
                        menu + field::MissionMenu_listFrame,
                        self.i32(menu + field::MissionMenu_listFrame)
                            .wrapping_add(1),
                    );
                    if self.i32(menu + field::MissionMenu_listFrame) >= 6 {
                        self.put_i32(
                            menu + field::MissionMenu_step,
                            self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                301 => {
                    self.freeTexture(140);
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::MissionMenu_result, 1);
                        self.put_i32(menu + field::MissionMenu_step, 700);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(menu + field::MissionMenu_step, 305);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        id2 = self.i32(menu + field::MissionMenu_selection)
                            + (self.i32(menu + field::MissionMenu_story) * 8);
                        id2 = self.i32(data::missionInfoIndices + id2 * 4);
                        self.put_i32(menu + field::MissionMenu_detailsLoaded, 0);
                        self.loadTexture(
                            140,
                            data::missionInfoArchive,
                            self.i32(
                                (data::missionInfoTextures + id2 * 16) + field::TextureEntry_offset,
                            ),
                            self.i32(
                                (data::missionInfoTextures + id2 * 16) + field::TextureEntry_size,
                            ),
                            0,
                            menu + field::MissionMenu_detailsLoaded,
                        );
                        self.put_i32(menu + field::MissionMenu_step, 302);
                        self.playSound(51, 4095, 4095);
                    } else if (horizontal != 0) && ((self.u32(data::missionRules) & 2) != 0) {
                        if self.i8((profile + field::SaveProfile_locked) + 5) != 0 {
                            self.put_i32(
                                menu + field::MissionMenu_story,
                                if (self.i32(menu + field::MissionMenu_story) + horizontal) < 0 {
                                    3
                                } else if (self.i32(menu + field::MissionMenu_story) + horizontal)
                                    > 3
                                {
                                    0
                                } else {
                                    self.i32(menu + field::MissionMenu_story) + horizontal
                                },
                            );
                        } else {
                            self.put_i32(
                                menu + field::MissionMenu_story,
                                if (self.i32(menu + field::MissionMenu_story) + horizontal) < 0 {
                                    4
                                } else if (self.i32(menu + field::MissionMenu_story) + horizontal)
                                    > 4
                                {
                                    0
                                } else {
                                    self.i32(menu + field::MissionMenu_story) + horizontal
                                },
                            );
                        }
                        self.playSound(76, 4095, 4095);
                        last = if self.availableMissions(self.i32(menu + field::MissionMenu_story))
                            < 0
                        {
                            0
                        } else if self.availableMissions(self.i32(menu + field::MissionMenu_story))
                            > 7
                        {
                            7
                        } else {
                            self.availableMissions(self.i32(menu + field::MissionMenu_story))
                        };
                        self.put_i32(
                            menu + field::MissionMenu_selection,
                            if (self.i32(menu + field::MissionMenu_selection) + vertical) < 0 {
                                0
                            } else if (self.i32(menu + field::MissionMenu_selection) + vertical)
                                > last
                            {
                                last
                            } else {
                                self.i32(menu + field::MissionMenu_selection) + vertical
                            },
                        );
                    } else if vertical != 0 {
                        last = if self.availableMissions(self.i32(menu + field::MissionMenu_story))
                            < 0
                        {
                            0
                        } else if self.availableMissions(self.i32(menu + field::MissionMenu_story))
                            > 7
                        {
                            7
                        } else {
                            self.availableMissions(self.i32(menu + field::MissionMenu_story))
                        };
                        self.put_i32(menu + field::MissionMenu_cursorFrame, 2);
                        self.put_i32(
                            menu + field::MissionMenu_selection,
                            if (self.i32(menu + field::MissionMenu_selection) + vertical) < 0 {
                                last
                            } else if (self.i32(menu + field::MissionMenu_selection) + vertical)
                                > last
                            {
                                0
                            } else {
                                self.i32(menu + field::MissionMenu_selection) + vertical
                            },
                        );
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                302 => {
                    self.put_i32(
                        menu + field::MissionMenu_detailFrame,
                        self.i32(menu + field::MissionMenu_detailFrame)
                            .wrapping_add(1),
                    );
                    if self.i32(menu + field::MissionMenu_detailFrame) >= 10 {
                        self.put_i32(
                            menu + field::MissionMenu_step,
                            self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                303 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(menu + field::MissionMenu_result, 1);
                        self.put_i32(menu + field::MissionMenu_step, 700);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(
                            menu + field::MissionMenu_step,
                            self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                        );
                        self.playSound(14, 4095, 4095);
                    }
                    break 'cases1;
                }
                304 => {
                    self.put_i32(
                        menu + field::MissionMenu_detailFrame,
                        self.i32(menu + field::MissionMenu_detailFrame)
                            .wrapping_sub(1),
                    );
                    if self.i32(menu + field::MissionMenu_detailFrame) <= 0 {
                        self.put_i32(menu + field::MissionMenu_step, 301);
                    }
                    break 'cases1;
                }
                305 => {
                    self.put_i32(
                        menu + field::MissionMenu_listFrame,
                        self.i32(menu + field::MissionMenu_listFrame)
                            .wrapping_sub(1),
                    );
                    if self.i32(menu + field::MissionMenu_listFrame) <= 0 {
                        self.put_i32(menu + field::MissionMenu_listFrame, 0);
                        self.put_i32(menu + field::MissionMenu_step, 203);
                    }
                    break 'cases1;
                }
                700 => {
                    self.loadMissionStage(
                        menu + field::MissionMenu_loaded,
                        self.i32(menu + field::MissionMenu_selection)
                            + (self.i32(menu + field::MissionMenu_story) * 8),
                    );
                    self.put_i32(
                        menu + field::MissionMenu_step,
                        self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                701 => {
                    if self.i32(menu + field::MissionMenu_loaded) != 0 {
                        self.put_i32(menu + field::MissionMenu_step, 800);
                    }
                    break 'cases1;
                }
                800 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::MissionMenu_step,
                        self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                    );
                    self.stopMusic(1);
                    break 'cases1;
                }
                801 => {
                    if self.fadeFinished() != 0 {
                        if self.i32(menu + field::MissionMenu_result) == 1 {
                            self.put_i32(menu + field::MissionMenu_step, 900);
                        } else if self.i32(menu + field::MissionMenu_result) == 2 {
                            self.put_i32(menu + field::MissionMenu_step, 999);
                        }
                    }
                    break 'cases1;
                }
                900 => {
                    if self.fadeFinished() != 0 {
                        if (self.u32(data::missionRules) & ((1 | 16) as u32)) != 0 {
                            self.startNarration(menu + field::MissionMenu_loaded);
                            self.put_i32(
                                menu + field::MissionMenu_step,
                                self.i32(menu + field::MissionMenu_step).wrapping_add(1),
                            );
                        } else {
                            self.put_i32(menu + field::MissionMenu_step, 999);
                        }
                    }
                    break 'cases1;
                }
                901 => {
                    if self.i32(menu + field::MissionMenu_loaded) == 1 {
                        self.put_i32(menu + field::MissionMenu_step, 999);
                    }
                    return;
                }
                999 => {
                    self.freeTexture(138);
                    self.freeTexture(139);
                    self.freeTexture(140);
                    self.freeTextureGroup(data::missionMenuTextures);
                    if ((self.u32(data::missionRules) & 16) != 0)
                        && (self.i8(stage + field::MissionStage_character) != 0)
                    {
                        self.setPlayerCharacter(
                            0,
                            (self.i8(stage + field::MissionStage_character) as i32) - 1,
                        );
                    } else if self.i32(menu + field::MissionMenu_result) == 1 {
                        self.put_i8(
                            (profile + field::SaveProfile_newlyUnlocked)
                                + self.i32(
                                    data::menuCharacters
                                        + self.i32(menu + field::MissionMenu_character) * 4,
                                ) * 1,
                            0,
                        );
                        self.setPlayerCharacter(
                            0,
                            self.i32(
                                data::menuCharacters
                                    + self.i32(menu + field::MissionMenu_character) * 4,
                            ),
                        );
                    }
                    if (self.i8(data::currentStage + field::MissionStage_storyMission) as i32) >= 48
                    {
                        if self.i32(menu + field::MissionMenu_result) == 1 {
                            self.put_i32(menu + field::MissionMenu_result, 10);
                        } else if self.i32(menu + field::MissionMenu_result) == 2 {
                            self.put_i32(menu + field::MissionMenu_result, 17);
                        }
                    } else if (self.u32(data::missionRules) & ((1 | 2) as u32)) != 0 {
                        if self.i32(menu + field::MissionMenu_result) == 1 {
                            self.put_i32(menu + field::MissionMenu_result, 10);
                        } else if self.i32(menu + field::MissionMenu_result) == 2 {
                            self.put_i32(menu + field::MissionMenu_result, 2);
                        }
                    } else if (self.u32(data::missionRules) & 16) != 0 {
                        if self.i32(menu + field::MissionMenu_result) == 1 {
                            self.put_i32(menu + field::MissionMenu_result, 10);
                        } else if self.i32(menu + field::MissionMenu_result) == 2 {
                            self.put_i32(menu + field::MissionMenu_result, 4);
                        }
                    }
                    self.put_i32(
                        self.i32(menu + field::MissionMenu_next),
                        self.i32(menu + field::MissionMenu_result),
                    );
                    self.endTask(task);
                    return;
                }
                _ => {}
            }
            break;
        }
        match self.i32(menu + field::MissionMenu_step) {
            200 | 201 | 202 | 203 | 204 | 300 | 301 | 302 | 303 | 304 | 305 => {
                if (self.i32(menu + field::MissionMenu_character)
                    != self.i32(menu + field::MissionMenu_lastCharacter))
                    && (self.i32(menu + field::MissionMenu_portraitLoaded) != 0)
                {
                    id3 = self.i32(
                        data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4,
                    );
                    self.put_i32(
                        menu + field::MissionMenu_lastCharacter,
                        self.i32(menu + field::MissionMenu_character),
                    );
                    self.freeTexture(138);
                    self.put_i32(menu + field::MissionMenu_portraitLoaded, 0);
                    self.loadTexture(
                        138,
                        data::portraitArchive,
                        self.i32((data::portraitTextures + id3 * 16) + field::TextureEntry_offset),
                        self.i32((data::portraitTextures + id3 * 16) + field::TextureEntry_size),
                        0,
                        menu + field::MissionMenu_portraitLoaded,
                    );
                }
            }
            _ => {}
        }
        self.drawMissionMenu(menu);
    }
    pub(crate) fn drawMissionMenu(&self, menu: i32) {
        let mut i: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut alpha: i32 = 0;
        let mut offset: i32 = 0;
        let mut details: i32 = 0;
        let mut nameShift: i32 = 0;
        let mut glow: i32 = 0;
        let mut last: i32 = 0;
        let mut id: i32 = 0;
        let mut save: i32 = 0;
        let mut left: i32 = 0;
        let mut top: i32 = 0;
        let mut glow2: i32 = 0;
        let mut last2: i32 = 0;
        let mut id2: i32 = 0;
        let mut save2: i32 = 0;
        let mut left2: i32 = 0;
        let mut top2: i32 = 0;
        let mut glow3: i32 = 0;
        let mut last3: i32 = 0;
        let mut id3: i32 = 0;
        let mut save3: i32 = 0;
        let mut left3: i32 = 0;
        let mut top3: i32 = 0;
        let mut glow4: i32 = 0;
        let mut last4: i32 = 0;
        let mut id4: i32 = 0;
        let mut save4: i32 = 0;
        let mut left4: i32 = 0;
        let mut top4: i32 = 0;
        let mut completed: i32 = 0;
        let mut x: i32 = 0;
        let mut count: i32 = 0;
        let mut record: i32 = 0;
        let mut mission: i32 = 0;
        let mut record2: i32 = 0;
        let mut time: i32 = 0;
        let mut variant: i32 = 0;
        let profile: i32 = data::profileData;
        self.put_f32(
            data::missionArrow,
            if (0.25f32 + self.f32(data::missionArrow)) < 0.0f32 {
                4.0f32
            } else if (0.25f32 + self.f32(data::missionArrow)) > 4.0f32 {
                0.0f32
            } else {
                0.25f32 + self.f32(data::missionArrow)
            },
        );
        self.put_i32(
            menu + field::MissionMenu_alpha,
            (255.0f32 * ((1.0f32 + self.f32(menu + field::MissionMenu_phase).sin()) / 2.0f32))
                as i32,
        );
        self.put_f32(
            menu + field::MissionMenu_phase,
            self.wrapAngle(
                (8.0f32 * 0.01745329238474369f32) + self.f32(menu + field::MissionMenu_phase),
            ),
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.put_f32(
            menu + field::MissionMenu_scroll,
            if (self.f32(menu + field::MissionMenu_scroll) - 1.0f32) < 0.0f32 {
                (512.0f32 + (self.f32(menu + field::MissionMenu_scroll) - 1.0f32)) + 1.0f32
            } else if (self.f32(menu + field::MissionMenu_scroll) - 1.0f32) > 512.0f32 {
                ((self.f32(menu + field::MissionMenu_scroll) - 1.0f32) - 512.0f32) - 1.0f32
            } else {
                self.f32(menu + field::MissionMenu_scroll) - 1.0f32
            },
        );
        self.put_f32(
            menu + field::MissionMenu_drift,
            if (0.20000000298023224f32 + self.f32(menu + field::MissionMenu_drift)) < 0.0f32 {
                (512.0f32 + (0.20000000298023224f32 + self.f32(menu + field::MissionMenu_drift)))
                    + 1.0f32
            } else if (0.20000000298023224f32 + self.f32(menu + field::MissionMenu_drift))
                > 512.0f32
            {
                ((0.20000000298023224f32 + self.f32(menu + field::MissionMenu_drift)) - 512.0f32)
                    - 1.0f32
            } else {
                0.20000000298023224f32 + self.f32(menu + field::MissionMenu_drift)
            },
        );
        self.sceGuTexWrap(0, 0);
        self.drawSpriteUV(
            data::missionMenuSprites,
            self.f32(menu + field::MissionMenu_scroll) as u32,
            8,
            0,
        );
        self.drawSpriteUV(
            data::missionMenuSprites + 48,
            self.f32(menu + field::MissionMenu_drift) as u32,
            8,
            0,
        );
        self.sceGuTexWrap(1, 1);
        self.drawSpriteList(data::missionMenuSprites, 2, 3, 0);
        offset = ((128.0f32 / 6.0f32) * (self.i32(menu + field::MissionMenu_characterFrame) as f32))
            as i32;
        self.bindTexture(132);
        self.drawSprite(
            (-offset) as i16,
            0,
            0,
            128,
            240,
            502,
            288,
            4,
            224,
            0xffffffff,
        );
        self.drawSprite(
            (48 - offset) as i16,
            (-self.f32(data::missionArrow)) as i16,
            0,
            32,
            16,
            192,
            288,
            32,
            16,
            0xffffffff,
        );
        self.drawSprite(
            (48 - offset) as i16,
            (224.0f32 + self.f32(data::missionArrow)) as i16,
            0,
            32,
            16,
            192,
            304,
            32,
            16,
            0xffffffff,
        );
        self.bindTexture(136);
        glow = (0.25f32 * (self.i32(menu + field::MissionMenu_alpha) as f32)) as i32;
        last = self.i32(menu + field::MissionMenu_lastCharacterIndex);
        id = self.i32(menu + field::MissionMenu_character) + -2;
        save = data::profileData;
        id = if id < 0 {
            (id + last) + 1
        } else if id > last {
            (id - last) - 1
        } else {
            id
        };
        id = self.i32(data::menuCharacters + id * 4);
        if self.i8((save + field::SaveProfile_locked) + id) != 0 {
            left = 256;
            top = 64;
        } else {
            left = (id / 16) * 128;
            top = (id % 16) * 32;
        }
        self.drawSprite(
            (-offset) as i16,
            16,
            0,
            128,
            32,
            left as u16,
            top as u16,
            128,
            32,
            0x40ffffff,
        );
        if self.i8((save + field::SaveProfile_newlyUnlocked) + id) != 0 {
            self.setBlendMode(2);
            self.drawSprite(
                (-offset) as i16,
                16,
                0,
                128,
                32,
                left as u16,
                top as u16,
                128,
                32,
                (glow as u32).wrapping_shl(24) | 0xffffff,
            );
            self.setBlendMode(1);
        }
        glow2 = (0.75f32 * (self.i32(menu + field::MissionMenu_alpha) as f32)) as i32;
        last2 = self.i32(menu + field::MissionMenu_lastCharacterIndex);
        id2 = self.i32(menu + field::MissionMenu_character) + -1;
        save2 = data::profileData;
        id2 = if id2 < 0 {
            (id2 + last2) + 1
        } else if id2 > last2 {
            (id2 - last2) - 1
        } else {
            id2
        };
        id2 = self.i32(data::menuCharacters + id2 * 4);
        if self.i8((save2 + field::SaveProfile_locked) + id2) != 0 {
            left2 = 256;
            top2 = 64;
        } else {
            left2 = (id2 / 16) * 128;
            top2 = (id2 % 16) * 32;
        }
        self.drawSprite(
            (-offset) as i16,
            56,
            0,
            128,
            32,
            left2 as u16,
            top2 as u16,
            128,
            32,
            0xc0ffffff,
        );
        if self.i8((save2 + field::SaveProfile_newlyUnlocked) + id2) != 0 {
            self.setBlendMode(2);
            self.drawSprite(
                (-offset) as i16,
                56,
                0,
                128,
                32,
                left2 as u16,
                top2 as u16,
                128,
                32,
                (glow2 as u32).wrapping_shl(24) | 0xffffff,
            );
            self.setBlendMode(1);
        }
        glow3 = (0.75f32 * (self.i32(menu + field::MissionMenu_alpha) as f32)) as i32;
        last3 = self.i32(menu + field::MissionMenu_lastCharacterIndex);
        id3 = self.i32(menu + field::MissionMenu_character) + 1;
        save3 = data::profileData;
        id3 = if id3 < 0 {
            (id3 + last3) + 1
        } else if id3 > last3 {
            (id3 - last3) - 1
        } else {
            id3
        };
        id3 = self.i32(data::menuCharacters + id3 * 4);
        if self.i8((save3 + field::SaveProfile_locked) + id3) != 0 {
            left3 = 256;
            top3 = 64;
        } else {
            left3 = (id3 / 16) * 128;
            top3 = (id3 % 16) * 32;
        }
        self.drawSprite(
            (-offset) as i16,
            152,
            0,
            128,
            32,
            left3 as u16,
            top3 as u16,
            128,
            32,
            0xc0ffffff,
        );
        if self.i8((save3 + field::SaveProfile_newlyUnlocked) + id3) != 0 {
            self.setBlendMode(2);
            self.drawSprite(
                (-offset) as i16,
                152,
                0,
                128,
                32,
                left3 as u16,
                top3 as u16,
                128,
                32,
                (glow3 as u32).wrapping_shl(24) | 0xffffff,
            );
            self.setBlendMode(1);
        }
        glow4 = (0.25f32 * (self.i32(menu + field::MissionMenu_alpha) as f32)) as i32;
        last4 = self.i32(menu + field::MissionMenu_lastCharacterIndex);
        id4 = self.i32(menu + field::MissionMenu_character) + 2;
        save4 = data::profileData;
        id4 = if id4 < 0 {
            (id4 + last4) + 1
        } else if id4 > last4 {
            (id4 - last4) - 1
        } else {
            id4
        };
        id4 = self.i32(data::menuCharacters + id4 * 4);
        if self.i8((save4 + field::SaveProfile_locked) + id4) != 0 {
            left4 = 256;
            top4 = 64;
        } else {
            left4 = (id4 / 16) * 128;
            top4 = (id4 % 16) * 32;
        }
        self.drawSprite(
            (-offset) as i16,
            192,
            0,
            128,
            32,
            left4 as u16,
            top4 as u16,
            128,
            32,
            0x40ffffff,
        );
        if self.i8((save4 + field::SaveProfile_newlyUnlocked) + id4) != 0 {
            self.setBlendMode(2);
            self.drawSprite(
                (-offset) as i16,
                192,
                0,
                128,
                32,
                left4 as u16,
                top4 as u16,
                128,
                32,
                (glow4 as u32).wrapping_shl(24) | 0xffffff,
            );
            self.setBlendMode(1);
        }
        offset = ((88.0f32 / 6.0f32) * (self.i32(menu + field::MissionMenu_characterFrame) as f32))
            as i32;
        nameShift = 0;
        if (self.u32(data::missionRules) & 2) != 0 {
            nameShift = ((112.0f32 / 6.0f32)
                * (self.i32(menu + field::MissionMenu_listFrame) as f32))
                as i32;
        }
        self.bindTexture(133);
        self.drawSprite(
            0,
            (96 - offset) as i16,
            0,
            448,
            64,
            0,
            192,
            448,
            64,
            0xffffffff,
        );
        self.bindTexture(132);
        self.drawSprite(
            nameShift as i16,
            (56 - offset) as i16,
            0,
            128,
            96,
            0,
            288,
            128,
            96,
            0xffffffff,
        );
        if self.i8((profile + field::SaveProfile_locked)
            + self.i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
                * 1)
            != 0
        {
            self.bindTexture(135);
            u = 256;
            v = 192;
        } else if self.i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
            < 20
        {
            self.bindTexture(134);
            u = (self
                .i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
                / 10)
                * 256;
            v = (self
                .i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
                % 10)
                * 48;
        } else {
            self.bindTexture(135);
            u = ((self
                .i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
                - 20)
                / 10)
                * 256;
            v = ((self
                .i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
                - 20)
                % 10)
                * 48;
        }
        self.drawSprite(
            nameShift as i16,
            (96 - offset) as i16,
            0,
            256,
            48,
            u as u16,
            v as u16,
            256,
            48,
            0xffffffff,
        );
        if self.i8((profile + field::SaveProfile_newlyUnlocked)
            + self.i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
                * 1)
            != 0
        {
            self.setBlendMode(2);
            self.drawSprite(
                nameShift as i16,
                (96 - offset) as i16,
                0,
                256,
                48,
                u as u16,
                v as u16,
                256,
                48,
                (self.i32(menu + field::MissionMenu_alpha) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.setBlendMode(1);
        }
        offset = (42.5f32 * (self.i32(menu + field::MissionMenu_characterFrame) as f32)) as i32;
        self.bindTexture(132);
        self.drawSprite(
            149,
            5,
            0,
            192,
            64,
            0,
            384,
            192,
            64,
            ((255 - offset) as u32).wrapping_shl(24) | 0x1a0d0d,
        );
        self.drawSprite(
            144,
            0,
            0,
            192,
            64,
            0,
            384,
            192,
            64,
            ((255 - offset) as u32).wrapping_shl(24) | 0xffffff,
        );
        if (self.i32(menu + field::MissionMenu_character)
            == self.i32(menu + field::MissionMenu_lastCharacter))
            && (self.i32(menu + field::MissionMenu_portraitLoaded) != 0)
        {
            self.put_i32(
                menu + field::MissionMenu_portraitAlpha,
                if (self.i32(menu + field::MissionMenu_portraitAlpha) + 32) < 0 {
                    0
                } else if (self.i32(menu + field::MissionMenu_portraitAlpha) + 32) > 255 {
                    255
                } else {
                    self.i32(menu + field::MissionMenu_portraitAlpha) + 32
                },
            );
            self.bindTexture(138);
            if self.i8((profile + field::SaveProfile_locked)
                + self
                    .i32(data::menuCharacters + self.i32(menu + field::MissionMenu_character) * 4)
                    * 1)
                != 0
            {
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
                    (self.i32(menu + field::MissionMenu_portraitAlpha) as u32).wrapping_shl(24),
                );
            } else {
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
                    (self.i32(menu + field::MissionMenu_portraitAlpha) as u32).wrapping_shl(24)
                        | 0xffffff,
                );
            }
        } else {
            self.put_i32(menu + field::MissionMenu_portraitAlpha, 0);
        }
        if (self.i32(menu + field::MissionMenu_step) == 202)
            && (self.i32(menu + field::MissionMenu_nameLoaded) != 0)
        {
            self.bindTexture(133);
            self.drawSprite(
                13,
                65,
                0,
                272,
                184,
                0,
                0,
                272,
                184,
                ((offset / 2) as u32).wrapping_shl(24) | 0x1a0d0d,
            );
            self.drawSprite(
                8,
                60,
                0,
                272,
                184,
                0,
                0,
                272,
                184,
                (offset as u32).wrapping_shl(24) | 0xffffff,
            );
            self.bindTexture(139);
            self.drawSprite(
                23,
                72,
                0,
                240,
                160,
                0,
                0,
                240,
                160,
                (offset as u32).wrapping_shl(24),
            );
        }
        if ((self.u32(data::missionRules) & 1) != 0)
            && ((self.i8(data::currentStage + field::MissionStage_storyMission) as i32) < 48)
        {
            completed = self.availableMissions(
                self.i32(data::menuStories + self.i32(menu + field::MissionMenu_character) * 4),
            );
            self.bindTexture(132);
            if completed == 8 {
                self.drawSprite(436, 200, 0, 40, 40, 64, 472, 40, 40, 0xffffffff);
            } else {
                i = 0;
                'cycle1: while i < completed {
                    self.drawSprite(
                        444,
                        (208 - (16 * i)) as i16,
                        0,
                        32,
                        32,
                        32,
                        480,
                        32,
                        32,
                        0xffffffff,
                    );
                    i = i.wrapping_add(1);
                }
            }
        }
        alpha = (42.5f32 * (self.i32(menu + field::MissionMenu_listFrame) as f32)) as i32;
        details = (25.5f32 * (self.i32(menu + field::MissionMenu_detailFrame) as f32)) as i32;
        self.bindTexture(133);
        self.drawSprite(
            13,
            65,
            0,
            272,
            184,
            0,
            0,
            272,
            184,
            ((alpha / 2) as u32).wrapping_shl(24) | 0x1a0d0d,
        );
        self.drawSprite(
            8,
            60,
            0,
            272,
            184,
            0,
            0,
            272,
            184,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        if !(details != 0) {
            count = if (self.availableMissions(self.i32(menu + field::MissionMenu_story)) + 1) <= 0
            {
                1
            } else if (self.availableMissions(self.i32(menu + field::MissionMenu_story)) + 1) > 8 {
                8
            } else {
                self.availableMissions(self.i32(menu + field::MissionMenu_story)) + 1
            };
            self.bindTexture(132);
            self.drawSprite(
                20,
                (56.0f32 - self.f32(data::missionArrow)) as i16,
                0,
                32,
                16,
                192,
                288,
                32,
                16,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                20,
                (232.0f32 + self.f32(data::missionArrow)) as i16,
                0,
                32,
                16,
                192,
                304,
                32,
                16,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            self.bindTexture(137);
            u = (self.i32(menu + field::MissionMenu_story) / 3) * 160;
            v = ((self.i32(menu + field::MissionMenu_story) * 8) % 24) * 20;
            i = self.i32(menu + field::MissionMenu_selection);
            self.drawSprite(
                8,
                ((i * 21) + 66) as i16,
                0,
                208,
                24,
                0,
                488,
                208,
                24,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                (1 + 16) as i16,
                (((i * 21) + 1) + 70) as i16,
                0,
                48,
                16,
                160,
                (352 + (i * 16)) as u16,
                48,
                16,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                (1 + 64) as i16,
                (((i * 21) + 1) + 68) as i16,
                0,
                160,
                20,
                u as u16,
                (v + (i * 20)) as u16,
                160,
                20,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            i = 0;
            'cycle2: while i < count {
                record = (((profile + field::SaveProfile_records)
                    + (i + (self.i32(menu + field::MissionMenu_story) * 8)) * 360)
                    + field::MissionRecords_scores)
                    + 0;
                offset = self
                    .profileVariant(self.i8(record + field::MissionRecord_character) as i32)
                    - 2;
                if offset == 3 {
                    offset = 0;
                }
                self.drawSprite(
                    (0 + 16) as i16,
                    ((i * 21) + 70) as i16,
                    0,
                    48,
                    16,
                    160,
                    (352 + (i * 16)) as u16,
                    48,
                    16,
                    (alpha as u32).wrapping_shl(24),
                );
                self.drawSprite(
                    (0 + 64) as i16,
                    ((i * 21) + 68) as i16,
                    0,
                    160,
                    20,
                    u as u16,
                    (v + (i * 20)) as u16,
                    160,
                    20,
                    (alpha as u32).wrapping_shl(24),
                );
                self.drawSprite(
                    220,
                    (66 + (i * 21)) as i16,
                    0,
                    56,
                    24,
                    (320 + (offset * 56)) as u16,
                    (self.i32(record + field::MissionRecord_rank) * 24) as u16,
                    56,
                    24,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
                i = i.wrapping_add(1);
            }
            x = 52
                + self.i32(
                    data::missionCursorX + self.i32(menu + field::MissionMenu_cursorFrame) * 4,
                );
            offset = (42 + (self.i32(menu + field::MissionMenu_selection) * 21))
                + self.i32(
                    data::missionCursorY + self.i32(menu + field::MissionMenu_cursorFrame) * 4,
                );
            self.drawSprite(
                x as i16,
                offset as i16,
                0,
                32,
                48,
                480,
                144,
                32,
                48,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            if self.i32(menu + field::MissionMenu_cursorFrame) != 0 {
                self.put_i32(
                    menu + field::MissionMenu_cursorFrame,
                    self.i32(menu + field::MissionMenu_cursorFrame)
                        .wrapping_sub(1),
                );
            }
        }
        if details != 0 {
            mission = self.i32(menu + field::MissionMenu_selection)
                + (self.i32(menu + field::MissionMenu_story) * 8);
            record2 = (((profile + field::SaveProfile_records) + mission * 360)
                + field::MissionRecords_scores)
                + 0;
            time = self.i32(
                ((((profile + field::SaveProfile_records) + mission * 360)
                    + field::MissionRecords_times)
                    + 0)
                    + field::MissionRecord_value,
            );
            variant =
                self.profileVariant(self.i8(record2 + field::MissionRecord_character) as i32) - 2;
            if variant == 3 {
                variant = 0;
            }
            self.bindTexture(140);
            self.drawSprite(
                24,
                83,
                0,
                240,
                136,
                0,
                0,
                240,
                128,
                (details as u32).wrapping_shl(24) | 0xffffff,
            );
            self.bindTexture(137);
            u = (self.i32(menu + field::MissionMenu_story) / 3) * 160;
            v = ((self.i32(menu + field::MissionMenu_story) * 8) % 24) * 20;
            i = self.i32(menu + field::MissionMenu_selection);
            offset = ((1.0f32
                - ((self.i32(menu + field::MissionMenu_detailFrame) as f32) / 10.0f32))
                * ((i * 21) as f32)) as i32;
            self.drawSprite(
                8,
                (offset + 66) as i16,
                0,
                208,
                24,
                0,
                488,
                208,
                24,
                (details as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                (1 + 16) as i16,
                ((offset + 1) + 70) as i16,
                0,
                48,
                16,
                160,
                (352 + (i * 16)) as u16,
                48,
                16,
                (details as u32).wrapping_shl(24),
            );
            self.drawSprite(
                (1 + 64) as i16,
                ((offset + 1) + 68) as i16,
                0,
                160,
                20,
                u as u16,
                (v + (i * 20)) as u16,
                160,
                20,
                (details as u32).wrapping_shl(24),
            );
            self.drawSprite(
                (0 + 16) as i16,
                (offset + 70) as i16,
                0,
                48,
                16,
                160,
                (352 + (i * 16)) as u16,
                48,
                16,
                (details as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                (0 + 64) as i16,
                (offset + 68) as i16,
                0,
                160,
                20,
                u as u16,
                (v + (i * 20)) as u16,
                160,
                20,
                (details as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                220,
                192,
                0,
                56,
                24,
                (320 + (variant * 56)) as u16,
                (self.i32(record2 + field::MissionRecord_rank) * 24) as u16,
                56,
                24,
                (details as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                128,
                205,
                0,
                160,
                32,
                320,
                144,
                160,
                32,
                (details as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSelectionTime(212, 213, time, details);
        }
        if (self.u32(data::missionRules) & 2) != 0 {
            self.bindTexture(137);
            self.drawSprite(
                16,
                16,
                0,
                96,
                32,
                224,
                (352 + (self.i32(menu + field::MissionMenu_story) * 32)) as u16,
                96,
                32,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
            if ((self.i32(menu + field::MissionMenu_step) != 302)
                && (self.i32(menu + field::MissionMenu_step) != 303))
                && (self.i32(menu + field::MissionMenu_step) != 304)
            {
                self.bindTexture(132);
                self.drawSprite(
                    (4.0f32 - self.f32(data::missionArrow)) as i16,
                    16,
                    0,
                    16,
                    32,
                    224,
                    288,
                    16,
                    32,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    (108.0f32 + self.f32(data::missionArrow)) as i16,
                    16,
                    0,
                    16,
                    32,
                    240,
                    288,
                    16,
                    32,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            }
        }
        self.drawSpriteList(data::missionMenuSprites, 3, 5, 0);
        if !(self.i32(menu + field::MissionMenu_network) != 0)
            || (self.i32(menu + field::MissionMenu_step) == 202)
        {
            self.drawSpriteList(data::missionMenuSprites, 5, 7, 0);
        }
        match self.i32(menu + field::MissionMenu_step) {
            200 | 301 => {
                self.drawSpriteList(data::missionMenuSprites, 7, 9, 0);
            }
            _ => {}
        }
    }
    pub(crate) fn drawSelectionTime(&self, x: i32, y: i32, mut frames: i32, alpha: i32) {
        let locals = self.locals(32);
        let digits = locals.at(0);
        self.memset(digits, 0, 24);
        self.put_i32(digits + 0, 9);
        self.put_i32(digits + 4, 9);
        self.put_i32(digits + 8, 9);
        self.put_i32(digits + 12, 9);
        self.put_i32(digits + 16, 9);
        self.put_i32(digits + 20, 9);
        if frames < 0x1a5e0 {
            self.put_i32(digits + 0, frames / 0x4650);
            frames = frames % 0x4650;
            self.put_i32(digits + 4, frames / 1800);
            frames = frames % 1800;
            self.put_i32(digits + 8, frames / 300);
            frames = frames % 300;
            self.put_i32(digits + 12, frames / 30);
            frames = frames % 30;
            self.put_i32(digits + 16, frames / 3);
        }
        self.setDepthMode(0, 0);
        self.bindTexture(137);
        self.setBlendMode(1);
        self.drawSprite(
            (x + 0) as i16,
            y as i16,
            0,
            16,
            16,
            (320 + ((self.i32(digits + 0) % 10) * 16)) as u16,
            184,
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
            (320 + ((self.i32(digits + 4) % 10) * 16)) as u16,
            184,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            (x + 24) as i16,
            y as i16,
            0,
            16,
            16,
            (320 + ((self.i32(digits + 8) % 10) * 16)) as u16,
            184,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            (x + 32) as i16,
            y as i16,
            0,
            16,
            16,
            (320 + ((self.i32(digits + 12) % 10) * 16)) as u16,
            184,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            (x + 48) as i16,
            y as i16,
            0,
            16,
            16,
            (320 + ((self.i32(digits + 16) % 10) * 16)) as u16,
            184,
            16,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
    }
}
