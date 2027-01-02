use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn selectNetworkCharacter(&self, menu: i32) {
        let mut offset: i32 = 0;
        let mut size: i32 = 0;
        let state: i32 = self.getNetworkState();
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(menu + field::NetworkMenu_timer, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (((state as u32) & 0xff000000) == 0x10000000)
                        || (((state as u32) & 0xff000000) == 0x20000000)
                    {
                        self.put_i32(menu + field::NetworkMenu_nextPage, 9);
                        break 'cases1;
                    }
                    if self.i32(menu + field::NetworkMenu_timer) > 15 {
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    self.stopMusic(1);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if (((state as u32) & 0xff000000) == 0x10000000)
                        || (((state as u32) & 0xff000000) == 0x20000000)
                    {
                        self.put_i32(menu + field::NetworkMenu_nextPage, 9);
                        break 'cases1;
                    }
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if (((state as u32) & 0xff000000) == 0x10000000)
                        || (((state as u32) & 0xff000000) == 0x20000000)
                    {
                        self.put_i32(menu + field::NetworkMenu_nextPage, 9);
                        break 'cases1;
                    }
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    self.startNetworkCharacterMenu(
                        menu + field::NetworkMenu_characterResult,
                        1,
                        2970,
                    );
                    choice1 = 1000;
                    continue 'cases1;
                }
                1000 => {
                    if self.i32(menu + field::NetworkMenu_characterResult) == 1 {
                        self.put_i32(menu + field::NetworkMenu_characterResult, -1);
                        self.put_i32(menu + field::NetworkMenu_step, 2000);
                    }
                    break 'cases1;
                }
                2000 => {
                    if self.publishNetworkCharacter() < 0 {
                        self.setNetworkState(-2147483606);
                    }
                    if self.getTexture(262) != 0 {
                        self.freeTexture(262);
                    }
                    offset = self.i32(
                        (data::networkPortraits + self.getPlayerCharacter(0) * 8)
                            + field::NetworkPortrait_offset,
                    );
                    size = self.i32(
                        (data::networkPortraits + self.getPlayerCharacter(0) * 8)
                            + field::NetworkPortrait_size,
                    );
                    self.loadTexture(
                        262,
                        data::networkPortraitFile,
                        offset,
                        size,
                        0,
                        menu + field::NetworkMenu_loaded,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2001;
                    continue 'cases1;
                }
                2001 => {
                    if self.i32(menu + field::NetworkMenu_loaded) != 0 {
                        self.put_i32(menu + field::NetworkMenu_nextPage, 7);
                    }
                    break 'cases1;
                }
                3000 => {
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 3001;
                    continue 'cases1;
                }
                3001 => {
                    self.put_i32(
                        menu + field::NetworkMenu_page,
                        self.i32(menu + field::NetworkMenu_previousPage),
                    );
                    self.put_i32(menu + field::NetworkMenu_step, 0);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawNetworkMenu(menu);
    }
    pub(crate) fn selectNetworkItems(&self, menu: i32) {
        let mut block_id = 31;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 23;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.startNetworkItemMenu(menu + field::NetworkMenu_itemResult, 1, 2970);
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    self.drawNetworkMenu(menu);
                    return;
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.put_i32(menu + field::NetworkMenu_nextPage, 6);
                    block_id = 3;
                    continue 'jump;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    self.put_i32(menu + field::NetworkMenu_nextPage, 4);
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    self.put_i32(menu + field::NetworkMenu_nextPage, 3);
                    block_id = 7;
                    continue 'jump;
                }
                10 => block_id = if self.isNetworkHost() != 0 { 8 } else { 9 },
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => block_id = if self.fadeFinished() != 0 { 11 } else { 6 },
                13 => {
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.put_i32(menu + field::NetworkMenu_itemsChosen, 1);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.requestFade(5, 0x20000000);
                    self.startMusic(data::networkTrack, 0);
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.setNetworkState(-2147483606);
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = if self.publishNetworkItems() < 0 {
                        16
                    } else {
                        15
                    }
                }
                18 => {
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    self.put_i32(menu + field::NetworkMenu_itemResult, -1);
                    self.put_i32(menu + field::NetworkMenu_step, 2000);
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    self.put_i32(menu + field::NetworkMenu_itemResult, -1);
                    self.put_i32(menu + field::NetworkMenu_step, 3000);
                    block_id = 19;
                    continue 'jump;
                }
                22 => {
                    block_id = if self.i32(menu + field::NetworkMenu_itemResult) == 2 {
                        21
                    } else {
                        19
                    };
                }
                23 => {
                    block_id = if self.i32(menu + field::NetworkMenu_itemResult) == 1 {
                        20
                    } else {
                        22
                    };
                }
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    self.startNetworkItemMenu(
                        menu + field::NetworkMenu_itemResult,
                        (self.i32(menu + field::NetworkMenu_itemsChosen) == 0) as i32,
                        2970,
                    );
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    block_id = if self.i32(menu + field::NetworkMenu_previousPage) == 6 {
                        26
                    } else {
                        25
                    };
                }
                28 => {
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = match self.i32(menu + field::NetworkMenu_step) {
                        3001 => 4,
                        3000 => 5,
                        2002 => 13,
                        2001 => 14,
                        2000 => 18,
                        1000 => 24,
                        1 => 28,
                        0 => 29,
                        _ => 3,
                    };
                }
                31 => {
                    block_id = 30;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn exitNetworkMenu(&self, menu: i32) {
        let mut i: i32 = 0;
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.resetGuestPeers();
                    i = 0;
                    'cycle2: while i < 27 {
                        if self.i32((data::networkPanels + i * 20) + field::NetworkPanel_window)
                            != 0
                        {
                            self.setWindowLock(
                                self.i32(
                                    (data::networkPanels + i * 20) + field::NetworkPanel_window,
                                ),
                                1,
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    self.pauseCharacterSelection();
                    self.pauseItemSelection();
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    self.setNetworkState(12);
                    choice1 = 1000;
                    continue 'cases1;
                }
                1000 => {
                    if (self.getNetworkState() == 0) && !(self.dialogOpen() != 0) {
                        if ((self.i32(menu + field::NetworkMenu_characterResult) == -1)
                            && (self.i32(menu + field::NetworkMenu_itemResult) == -1))
                            && (self.i32(menu + field::NetworkMenu_stageResult) == -1)
                        {
                            self.put_i32(menu + field::NetworkMenu_step, 2000);
                        } else {
                            self.put_i32(menu + field::NetworkMenu_step, 2002);
                        }
                    }
                    break 'cases1;
                }
                2000 => {
                    self.requestFade(5, 0x40000000);
                    self.stopMusic(1);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2001;
                    continue 'cases1;
                }
                2001 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2002;
                    continue 'cases1;
                }
                2002 => {
                    if self.i32(menu + field::NetworkMenu_characterResult) == -1 {
                        self.put_i32(menu + field::NetworkMenu_characterResult, 2);
                    } else {
                        self.cancelCharacterSelection();
                        self.put_i32(menu + field::NetworkMenu_characterResult, 2);
                    }
                    if self.i32(menu + field::NetworkMenu_itemResult) == -1 {
                        self.put_i32(menu + field::NetworkMenu_itemResult, 2);
                    } else {
                        self.cancelItemSelection();
                        self.put_i32(menu + field::NetworkMenu_itemResult, 2);
                    }
                    if self.i32(menu + field::NetworkMenu_stageResult) != -1 {
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(menu + field::NetworkMenu_stageResult, 2);
                        self.put_i32(menu + field::NetworkMenu_step, 2004);
                    }
                    break 'cases1;
                }
                2003 => {
                    if !(self.savingGame() != 0) {
                        self.cancelNetworkStageSelect();
                        self.put_i32(menu + field::NetworkMenu_stageResult, 2);
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2004 => {
                    if ((self.i32(menu + field::NetworkMenu_characterResult) == 2)
                        && (self.i32(menu + field::NetworkMenu_itemResult) == 2))
                        && (self.i32(menu + field::NetworkMenu_stageResult) == 2)
                    {
                        self.removeNetworkPanels();
                        self.freeTextureGroup(data::networkTextures);
                        if self.getTexture(262) != 0 {
                            self.freeTexture(262);
                        }
                        self.put_i32(self.i32(menu + field::NetworkMenu_next), 2);
                        self.endTask(menu + field::NetworkMenu_task);
                        self.restoreNetworkOptions();
                        return;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawNetworkMenu(menu);
    }
}
