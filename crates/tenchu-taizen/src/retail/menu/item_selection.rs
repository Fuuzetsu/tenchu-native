use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initItemSelection(&self, menu: i32) {
        let mut i: i32 = 0;
        let profile: i32 = data::profileData;
        let stock: i32 = data::currentStage + field::MissionStage_itemCounts;
        self.put_i32(menu + field::ItemSelection_step, 0);
        self.put_i32(menu + field::ItemSelection_column, 3);
        self.put_i32(menu + field::ItemSelection_row, 1);
        i = 0;
        'cycle1: while i < 6 {
            self.put_i32((menu + field::ItemSelection_slots) + i * 4, -1);
            i = i.wrapping_add(1);
        }
        self.put_i32(
            menu + field::ItemSelection_character,
            self.getPlayerCharacter(0),
        );
        self.put_i32(
            menu + field::ItemSelection_variant,
            self.profileVariant(self.i32(menu + field::ItemSelection_character)) - 2,
        );
        self.put_i32(menu + field::ItemSelection_limit, 15);
        if (self.u32(data::missionRules) & ((1 | 2) as u32)) != 0 {
            i = 0;
            'cycle2: while i < 22 {
                self.put_i32(
                    (menu + field::ItemSelection_stock) + i * 4,
                    self.i8((((profile + field::SaveProfile_stock)
                        + self.i32(menu + field::ItemSelection_character) * 68)
                        + field::CharacterStock_count)
                        + i) as i32,
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle3: while i < 22 {
                self.put_i32(
                    (menu + field::ItemSelection_newItems) + i * 4,
                    if (self.i8((((profile + field::SaveProfile_stock)
                        + self.i32(menu + field::ItemSelection_character) * 68)
                        + field::CharacterStock_locked)
                        + i)
                        != 0)
                        && (self.i32((menu + field::ItemSelection_stock) + i * 4) != 0)
                    {
                        1
                    } else {
                        0
                    },
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle4: while i < 22 {
                self.put_i32(
                    (menu + field::ItemSelection_locked) + i * 4,
                    if (self.i8((((profile + field::SaveProfile_stock)
                        + self.i32(menu + field::ItemSelection_character) * 68)
                        + field::CharacterStock_locked)
                        + i)
                        != 0)
                        && (self.i32((menu + field::ItemSelection_stock) + i * 4) == 0)
                    {
                        1
                    } else {
                        0
                    },
                );
                i = i.wrapping_add(1);
            }
        } else if self.i32(menu + field::ItemSelection_variant) != 3 {
            i = 0;
            'cycle5: while i < 22 {
                self.put_i32(
                    (menu + field::ItemSelection_stock) + i * 4,
                    self.i8(stock + i) as i32,
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle6: while i < 22 {
                self.put_i32((menu + field::ItemSelection_newItems) + i * 4, 0);
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle7: while i < 22 {
                self.put_i32(
                    (menu + field::ItemSelection_locked) + i * 4,
                    if (self.i8(stock + i) as i32) == 0 {
                        1
                    } else {
                        0
                    },
                );
                i = i.wrapping_add(1);
            }
        } else {
            self.put_i32(
                (menu + field::ItemSelection_stock) + 0,
                self.i8(stock + 0) as i32,
            );
            self.put_i32(
                (menu + field::ItemSelection_stock) + 12,
                self.i8(stock + 3) as i32,
            );
            self.put_i32(
                (menu + field::ItemSelection_stock) + 68,
                self.i8(stock + 17) as i32,
            );
            i = 0;
            'cycle8: while i < 22 {
                self.put_i32((menu + field::ItemSelection_newItems) + i * 4, 0);
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle9: while i < 22 {
                self.put_i32(
                    (menu + field::ItemSelection_locked) + i * 4,
                    if self.i32((menu + field::ItemSelection_stock) + i * 4) == 0 {
                        1
                    } else {
                        0
                    },
                );
                i = i.wrapping_add(1);
            }
        }
        self.resetEffects();
        self.startEffects();
        self.createEffect(117, 0, 0, 0, 0);
    }
    pub(crate) fn createItemSelection(&self, next: i32) -> i32 {
        let menu: i32 = self.createTask(
            data::updateItemSelection,
            0x3a98,
            452,
            1,
            2,
            data::itemSelectionName,
            0,
            0,
            0,
        );
        self.initItemSelection(menu);
        self.put_i32(menu + field::ItemSelection_next, next);
        self.put_i32(self.i32(menu + field::ItemSelection_next), 0);
        menu
    }
    pub(crate) fn startItemSelection(&self, next: i32) {
        self.createItemSelection(next);
        self.put_i32(data::itemSelectionCommand, 0);
    }
    pub(crate) fn startNetworkItemMenu(&self, next: i32, reset: i32, priority: i32) {
        let mut i: i32 = 0;
        let menu: i32 = self.createItemSelection(next);
        self.put_i32(menu + field::ItemSelection_priority, priority);
        if reset != 0 {
            i = 0;
            'cycle1: while i < 22 {
                self.put_i32(
                    data::savedStock + i * 4,
                    self.i32((menu + field::ItemSelection_stock) + i * 4),
                );
                i = i.wrapping_add(1);
            }
            i = 1;
            'cycle2: while i < 6 {
                self.put_i32(data::savedSlots + i * 4, -1);
                i = i.wrapping_add(1);
            }
            i = 1;
            'cycle3: while i < 6 {
                self.put_i32(data::savedCounts + i * 4, 0);
                i = i.wrapping_add(1);
            }
        } else {
            i = 0;
            'cycle4: while i < 22 {
                self.put_i32(
                    (menu + field::ItemSelection_stock) + i * 4,
                    self.i32(data::savedStock + i * 4),
                );
                i = i.wrapping_add(1);
            }
            i = 1;
            'cycle5: while i < 6 {
                self.put_i32(
                    (menu + field::ItemSelection_slots) + i * 4,
                    self.i32(data::savedSlots + i * 4),
                );
                i = i.wrapping_add(1);
            }
            i = 1;
            'cycle6: while i < 6 {
                self.put_i32(
                    (menu + field::ItemSelection_counts) + i * 4,
                    self.i32(data::savedCounts + i * 4),
                );
                i = i.wrapping_add(1);
            }
        }
        self.put_i32(data::itemSelectionCommand, 0);
    }
    pub(crate) fn pauseItemSelection(&self) {
        self.put_i32(data::itemSelectionCommand, 1);
    }
    pub(crate) fn cancelItemSelection(&self) {
        self.put_i32(data::itemSelectionCommand, 2);
    }
    pub(crate) fn itemWarning(&self, menu: i32, message: i32) {
        self.put_i32(menu + field::ItemSelection_message, message);
        self.put_i32(menu + field::ItemSelection_messageTimer, 120);
        self.playSound(27, 4095, 4095);
    }
    pub(crate) fn packItem(&self, menu: i32, slot: i32, item: i32) {
        {
            let place = (menu + field::ItemSelection_counts) + slot * 4;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        self.put_i32(
            menu + field::ItemSelection_total,
            self.i32(menu + field::ItemSelection_total).wrapping_add(1),
        );
        {
            let place = (menu + field::ItemSelection_stock) + item * 4;
            self.put_i32(place, self.i32(place).wrapping_sub(1));
        };
        self.playSound(24, 4095, 4095);
    }
    pub(crate) fn updateItemSelection(&self, task: i32) {
        let locals = self.locals(32);
        let mut i: i32 = 0;
        let mut menu: i32 = 0;
        let mut dy: i32 = 0;
        let mut dx: i32 = 0;
        let mut scenes: i32 = 0;
        let mut item: i32 = 0;
        let mut item2: i32 = 0;
        let items = locals.at(0);
        let mut stage: i32 = 0;
        menu = task;
        dy = 0;
        dx = 0;
        scenes = data::currentStage + field::MissionStage_scenes;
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
        let mut choice1 = self.i32(menu + field::ItemSelection_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i32(menu + field::ItemSelection_loaded, 0);
                    self.loadTextureGroup(
                        data::itemSelectionTextures,
                        data::itemSelectionArchive,
                        menu + field::ItemSelection_loaded,
                    );
                    self.put_i32(
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.i32(menu + field::ItemSelection_loaded) != 0 {
                        self.put_i32(
                            menu + field::ItemSelection_step,
                            self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                        );
                    }
                    return;
                }
                2 => {
                    self.put_i32(menu + field::ItemSelection_loaded, 0);
                    i = self.i32(
                        data::itemPortraitIds + self.i32(menu + field::ItemSelection_character) * 4,
                    ) + 1;
                    self.loadTexture(
                        145,
                        data::itemPortraitArchive,
                        self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_offset),
                        self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_size),
                        0,
                        menu + field::ItemSelection_loaded,
                    );
                    self.put_i32(
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.i32(menu + field::ItemSelection_loaded) != 0 {
                        self.put_i32(
                            menu + field::ItemSelection_step,
                            self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                        );
                    }
                    return;
                }
                4 => {
                    i = 0;
                    'cycle2: while i <= 43 {
                        self.freeTexture(
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_id),
                        );
                        i = i.wrapping_add(1);
                    }
                    if (self.u32(data::missionRules) & ((1 | 16) as u32)) != 0 {
                        self.put_i32(
                            menu + field::ItemSelection_step,
                            self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(menu + field::ItemSelection_step, 9);
                    }
                    return;
                }
                5 => {
                    self.put_i32(menu + field::ItemSelection_loaded, 0);
                    self.loadTexture(
                        self.i32(data::cutsceneImages + field::TextureEntry_id),
                        data::itemPortraitArchive,
                        self.i32(data::cutsceneImages + field::TextureEntry_offset),
                        self.i32(data::cutsceneImages + field::TextureEntry_size),
                        0,
                        menu + field::ItemSelection_loaded,
                    );
                    self.put_i32(
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    if self.i32(menu + field::ItemSelection_loaded) != 0 {
                        self.put_i32(
                            menu + field::ItemSelection_step,
                            self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                        );
                    }
                    return;
                }
                7 => {
                    if self.i32(menu + field::ItemSelection_portraitIndex) >= 7 {
                        self.put_i32(menu + field::ItemSelection_step, 9);
                    }
                    self.put_i32(menu + field::ItemSelection_loaded, 0);
                    'cycle3: while self.i32(menu + field::ItemSelection_portraitIndex) < 7 {
                        i = (self.i8((scenes + field::MissionScenes_portrait) + {
                            let place = menu + field::ItemSelection_portraitIndex;
                            let prior_value = self.i32(place);
                            self.put_i32(place, prior_value.wrapping_add(1));
                            prior_value
                        } * 1) as i32)
                            + 1;
                        self.loadTexture(
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_id),
                            data::itemPortraitArchive,
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_offset),
                            self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_size),
                            0,
                            menu + field::ItemSelection_loaded,
                        );
                        if !(self.i32(menu + field::ItemSelection_loaded) != 0) {
                            self.put_i32(
                                menu + field::ItemSelection_step,
                                self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                            );
                            return;
                        }
                    }
                    return;
                }
                8 => {
                    if self.i32(menu + field::ItemSelection_loaded) != 0 {
                        self.put_i32(
                            menu + field::ItemSelection_step,
                            self.i32(menu + field::ItemSelection_step).wrapping_sub(1),
                        );
                    }
                    return;
                }
                9 => {
                    if (self.u32(data::missionRules) & ((1 | 2) as u32)) != 0 {
                        self.put_i32(
                            menu + field::ItemSelection_step,
                            self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(menu + field::ItemSelection_step, 12);
                    }
                    return;
                }
                10 => {
                    i = self.i8(data::currentStage + field::MissionStage_storyMission) as i32;
                    self.put_i32(menu + field::ItemSelection_loaded, 0);
                    self.freeTexture(4);
                    self.loadTexture(
                        4,
                        data::missionHelpArchive,
                        self.i32((data::missionHelpTextures + i * 16) + field::TextureEntry_offset),
                        self.i32((data::missionHelpTextures + i * 16) + field::TextureEntry_size),
                        0,
                        menu + field::ItemSelection_loaded,
                    );
                    self.put_i32(
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if self.i32(menu + field::ItemSelection_loaded) != 0 {
                        self.put_i32(menu + field::ItemSelection_step, 12);
                    }
                    return;
                }
                12 => {
                    if (self.u32(data::missionRules) & ((1 | 2) as u32)) != 0 {
                        self.put_i32(
                            menu + field::ItemSelection_step,
                            self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(menu + field::ItemSelection_step, 15);
                    }
                    return;
                }
                13 => {
                    self.put_i32(menu + field::ItemSelection_loaded, 0);
                    self.loadConstructionMap(menu + field::ItemSelection_loaded);
                    self.put_i32(
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    return;
                }
                14 => {
                    if self.i32(menu + field::ItemSelection_loaded) != 0 {
                        self.put_i32(menu + field::ItemSelection_step, 15);
                    }
                    return;
                }
                15 => {
                    self.put_i32(menu + field::ItemSelection_loaded, 0);
                    self.loadMapAssets(
                        self.i8(data::currentStage + field::MissionStage_mapMode) as i32,
                        menu + field::ItemSelection_loaded,
                    );
                    self.put_i32(
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    return;
                }
                16 => {
                    if self.i32(menu + field::ItemSelection_loaded) != 0 {
                        self.put_i32(menu + field::ItemSelection_step, 100);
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
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    self.startMusic(data::itemSelectionTrack, 0);
                    break 'cases1;
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::ItemSelection_step, 200);
                    }
                    break 'cases1;
                }
                200 => {
                    if self.i32(data::itemSelectionCommand) == 1 {
                        break 'cases1;
                    }
                    if self.i32(data::itemSelectionCommand) == 2 {
                        self.put_i32(menu + field::ItemSelection_result, 2);
                        self.put_i32(menu + field::ItemSelection_step, 900);
                        break 'cases1;
                    }
                    if (self.u32(data::buttonsRepeated) & 8192) != 0 {
                        item = self.i16(
                            ((data::itemGrid + self.i32(menu + field::ItemSelection_variant) * 36)
                                + self.i32(menu + field::ItemSelection_row) * 12)
                                + self.i32(menu + field::ItemSelection_column) * 2,
                        ) as i32;
                        if self.i32(menu + field::ItemSelection_total)
                            == self.i32(menu + field::ItemSelection_limit)
                        {
                            self.itemWarning(menu, 1);
                        } else if !(self.i32((menu + field::ItemSelection_locked) + item * 4) != 0)
                        {
                            if !(self.i32((menu + field::ItemSelection_stock) + item * 4) != 0) {
                                self.itemWarning(menu, 4);
                            } else {
                                i = 1;
                                'cycle4: while i < 6 {
                                    if self.i32((menu + field::ItemSelection_slots) + i * 4) == item
                                    {
                                        if self.i32((menu + field::ItemSelection_counts) + i * 4)
                                            == self.i32(data::stageItemLimits + item * 4)
                                        {
                                            self.itemWarning(menu, 3);
                                        } else {
                                            self.packItem(menu, i, item);
                                        }
                                        break 'cycle4;
                                    }
                                    if self.i32((menu + field::ItemSelection_slots) + i * 4) == -1 {
                                        self.put_i32(
                                            (menu + field::ItemSelection_slots) + i * 4,
                                            item,
                                        );
                                        self.packItem(menu, i, item);
                                        break 'cycle4;
                                    }
                                    i = i.wrapping_add(1);
                                }
                                if i == 6 {
                                    self.itemWarning(menu, 2);
                                }
                            }
                        }
                    } else if (self.u32(data::buttonsRepeated) & 0x4000) != 0 {
                        item2 = self.i16(
                            ((data::itemGrid + self.i32(menu + field::ItemSelection_variant) * 36)
                                + self.i32(menu + field::ItemSelection_row) * 12)
                                + self.i32(menu + field::ItemSelection_column) * 2,
                        ) as i32;
                        i = 1;
                        'cycle5: while i < 6 {
                            if self.i32((menu + field::ItemSelection_slots) + i * 4) == item2 {
                                {
                                    let place = (menu + field::ItemSelection_counts) + i * 4;
                                    self.put_i32(place, self.i32(place).wrapping_sub(1));
                                };
                                self.put_i32(
                                    menu + field::ItemSelection_total,
                                    self.i32(menu + field::ItemSelection_total).wrapping_sub(1),
                                );
                                {
                                    let place = (menu + field::ItemSelection_stock) + item2 * 4;
                                    self.put_i32(place, self.i32(place).wrapping_add(1));
                                };
                                if self.i32((menu + field::ItemSelection_counts) + i * 4) == 0 {
                                    'cycle6: while i < 5 {
                                        self.put_i32(
                                            (menu + field::ItemSelection_slots) + i * 4,
                                            self.i32(
                                                (menu + field::ItemSelection_slots) + (i + 1) * 4,
                                            ),
                                        );
                                        self.put_i32(
                                            (menu + field::ItemSelection_counts) + i * 4,
                                            self.i32(
                                                (menu + field::ItemSelection_counts) + (i + 1) * 4,
                                            ),
                                        );
                                        i = i.wrapping_add(1);
                                    }
                                    self.put_i32((menu + field::ItemSelection_slots) + i * 4, -1);
                                    self.put_i32((menu + field::ItemSelection_counts) + i * 4, 0);
                                }
                                self.put_i32(menu + field::ItemSelection_messageTimer, 0);
                                self.playSound(23, 4095, 4095);
                                break 'cycle5;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if (self.u32(data::buttonsPressed) & 4096) != 0 {
                        self.put_i32(menu + field::ItemSelection_result, 2);
                        self.put_i32(menu + field::ItemSelection_step, 900);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8) != 0 {
                        self.memset(items, 0, 18);
                        self.put_i16((items + field::SelectedItems_id) + 0, 10000);
                        self.put_u8((items + field::SelectedItems_count) + 0, 1);
                        i = 1;
                        'cycle7: while i < 6 {
                            if self.i32((menu + field::ItemSelection_counts) + i * 4) != 0 {
                                self.put_i16(
                                    (items + field::SelectedItems_id) + i * 2,
                                    self.i32(
                                        data::itemSelectionIds
                                            + self.i32((menu + field::ItemSelection_slots) + i * 4)
                                                * 4,
                                    ) as i16,
                                );
                                self.put_u8(
                                    (items + field::SelectedItems_count) + i,
                                    self.i32((menu + field::ItemSelection_counts) + i * 4) as u8,
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                        if self.i32(menu + field::ItemSelection_variant) == 3 {
                            i = 0;
                            'cycle8: while i < 5 {
                                self.put_i16(
                                    (items + field::SelectedItems_id) + i * 2,
                                    self.i16((items + field::SelectedItems_id) + (i + 1) * 2),
                                );
                                self.put_u8(
                                    (items + field::SelectedItems_count) + i,
                                    self.u8((items + field::SelectedItems_count) + (i + 1) * 1),
                                );
                                i = i.wrapping_add(1);
                            }
                        }
                        self.setSelectedItems(0, items);
                        if (self.u32(data::missionRules) & ((1 | 2) as u32)) != 0 {
                            i = 0;
                            'cycle9: while i < 22 {
                                self.put_i8(
                                    (((data::profileData + field::SaveProfile_stock)
                                        + self.i32(menu + field::ItemSelection_character) * 68)
                                        + field::CharacterStock_count)
                                        + i,
                                    self.i32((menu + field::ItemSelection_stock) + i * 4) as i8,
                                );
                                i = i.wrapping_add(1);
                            }
                            i = 0;
                            'cycle10: while i < 22 {
                                self.put_i8(
                                    (((data::profileData + field::SaveProfile_stock)
                                        + self.i32(menu + field::ItemSelection_character) * 68)
                                        + field::CharacterStock_locked)
                                        + i,
                                    self.i32((menu + field::ItemSelection_locked) + i * 4) as i8,
                                );
                                i = i.wrapping_add(1);
                            }
                        }
                        i = 0;
                        'cycle11: while i < 22 {
                            self.put_i32(
                                data::savedStock + i * 4,
                                self.i32((menu + field::ItemSelection_stock) + i * 4),
                            );
                            i = i.wrapping_add(1);
                        }
                        i = 1;
                        'cycle12: while i < 6 {
                            self.put_i32(
                                data::savedSlots + i * 4,
                                self.i32((menu + field::ItemSelection_slots) + i * 4),
                            );
                            i = i.wrapping_add(1);
                        }
                        i = 1;
                        'cycle13: while i < 6 {
                            self.put_i32(
                                data::savedCounts + i * 4,
                                self.i32((menu + field::ItemSelection_counts) + i * 4),
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::ItemSelection_result, 1);
                        self.put_i32(menu + field::ItemSelection_step, 900);
                        self.playSound(22, 4095, 4095);
                    } else if (dy != 0) || (dx != 0) {
                        self.put_i32(
                            menu + field::ItemSelection_column,
                            if (self.i32(menu + field::ItemSelection_column) + dx) < 0 {
                                5
                            } else if (self.i32(menu + field::ItemSelection_column) + dx) > 5 {
                                0
                            } else {
                                self.i32(menu + field::ItemSelection_column) + dx
                            },
                        );
                        self.put_i32(
                            menu + field::ItemSelection_row,
                            if (self.i32(menu + field::ItemSelection_row) + dy) < 0 {
                                0
                            } else if (self.i32(menu + field::ItemSelection_row) + dy) > 2 {
                                2
                            } else {
                                self.i32(menu + field::ItemSelection_row) + dy
                            },
                        );
                        if (self.i32(menu + field::ItemSelection_column) < 2)
                            && (self.i32(menu + field::ItemSelection_row) == 0)
                        {
                            self.put_i32(menu + field::ItemSelection_row, 1);
                        }
                        self.put_i32(menu + field::ItemSelection_messageTimer, 0);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                900 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::ItemSelection_step,
                        self.i32(menu + field::ItemSelection_step).wrapping_add(1),
                    );
                    self.stopMusic(1);
                    break 'cases1;
                }
                901 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::ItemSelection_step, 999);
                    }
                    break 'cases1;
                }
                999 => {
                    stage = data::currentStage;
                    self.stopEffects();
                    self.freeTextureGroup(data::itemSelectionTextures);
                    self.freeTexture(145);
                    if self.i32(menu + field::ItemSelection_result) == 2 {
                        self.freeMapAssets();
                    }
                    if ((self.u32(data::missionRules) & 16) != 0)
                        && (self.i8(stage + field::MissionStage_character) != 0)
                    {
                        if self.i32(menu + field::ItemSelection_result) == 1 {
                            self.put_i32(menu + field::ItemSelection_result, 3);
                        } else if self.i32(menu + field::ItemSelection_result) == 2 {
                            self.put_i32(menu + field::ItemSelection_result, 4);
                        }
                    } else if !((self.u32(data::missionRules) & 4) != 0) {
                        if self.i32(menu + field::ItemSelection_result) == 1 {
                            self.put_i32(menu + field::ItemSelection_result, 3);
                        } else if self.i32(menu + field::ItemSelection_result) == 2 {
                            self.put_i32(menu + field::ItemSelection_result, 9);
                        }
                    }
                    self.put_i32(
                        self.i32(menu + field::ItemSelection_next),
                        self.i32(menu + field::ItemSelection_result),
                    );
                    self.endTask(task);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawItemSelection(menu);
    }
}
