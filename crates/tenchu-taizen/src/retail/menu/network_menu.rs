use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn createNetworkMenu(&self, next: i32) -> i32 {
        let mut menu: i32 = 0;
        let mut i: i32 = 0;
        self.clearNetworkPanels();
        self.setRepeatRate(0, 15, 3);
        menu = self.createTask(
            data::updateNetworkMenu,
            0,
            416,
            0,
            2,
            data::networkMenuName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::NetworkMenu_step, 0);
        self.put_i32(menu + field::NetworkMenu_quitting, 0);
        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
        self.put_i32(menu + field::NetworkMenu_next, next);
        self.put_u32(menu + field::NetworkMenu_pressed, 0);
        self.put_u32(menu + field::NetworkMenu_pressed, 0);
        self.put_i32(menu + field::NetworkMenu_nextPage, -1);
        self.put_i32(menu + field::NetworkMenu_previousPage, 0);
        self.put_i32(menu + field::NetworkMenu_itemResult, -1);
        self.put_i32(menu + field::NetworkMenu_characterResult, -1);
        self.put_i32(menu + field::NetworkMenu_stageResult, -1);
        self.put_i32(menu + field::NetworkMenu_readyMenu, 0);
        self.put_f32(menu + field::NetworkMenu_scrollLeft, 0.0f32);
        self.put_f32(menu + field::NetworkMenu_scrollRight, 0.0f32);
        self.put_i32(menu + field::NetworkMenu_hint, -1);
        self.put_i32(menu + field::NetworkMenu_previousCount, -1);
        self.put_i32(menu + field::NetworkMenu_playerCount, -1);
        self.put_i32(menu + field::NetworkMenu_previousStage, -1);
        i = 0;
        'cycle1: while i < 4 {
            self.put_i32((menu + field::NetworkMenu_choices) + i * 4, -1);
            i = i.wrapping_add(1);
        }
        menu
    }
    pub(crate) fn startNetworkMenu(&self, next: i32) {
        let menu: i32 = self.createNetworkMenu(next);
        self.rememberNetworkOptions();
        self.put_i32(menu + field::NetworkMenu_returning, 0);
        self.put_i32(menu + field::NetworkMenu_page, 0);
        self.setNetworkState(0);
        self.setNetworkInterrupt(0);
        self.resetAllPeers();
        self.setNetworkRole(2);
    }
    pub(crate) fn returnToNetworkMenu(&self, next: i32) {
        let mut menu: i32 = 0;
        if self.isNetworkHost() != 0 {
            self.closeNetworkHost();
        } else {
            self.leaveNetworkHost();
        }
        menu = self.createNetworkMenu(next);
        self.put_i32(menu + field::NetworkMenu_returning, 1);
        self.put_i32(menu + field::NetworkMenu_page, 0);
        self.cancelRemotePeers();
        self.setNetworkState(4);
        self.setNetworkInterrupt(0);
        self.resetAllPeers();
        self.setNetworkRole(2);
    }
    pub(crate) fn resumeNetworkMenu(&self, next: i32) {
        let menu: i32 = self.createNetworkMenu(next);
        if self.isNetworkHost() != 0 {
            self.closeNetworkHost();
        } else {
            self.leaveNetworkHost();
        }
        self.put_i32(menu + field::NetworkMenu_returning, 1);
        self.put_i32(menu + field::NetworkMenu_page, 0);
        self.cancelRemotePeers();
        self.setNetworkState(4);
        self.resetAllPeers();
        self.setNetworkRole(2);
        self.setNetworkInterrupt(0);
    }
    pub(crate) fn startNetworkLogout(&self, ready: i32) {
        let mut menu: i32 = 0;
        let mut i: i32 = 0;
        if self.isNetworkHost() != 0 {
            self.closeNetworkHost();
        } else {
            self.leaveNetworkHost();
        }
        self.clearNetworkPanels();
        menu = self.createTask(
            data::updateNetworkLogout,
            0,
            416,
            0,
            2,
            data::networkLogoutName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::NetworkMenu_step, 0);
        self.put_i32(menu + field::NetworkMenu_quitting, 0);
        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
        self.put_i32(menu + field::NetworkMenu_next, ready);
        self.put_i32(ready, 0);
        self.put_u32(menu + field::NetworkMenu_pressed, 0);
        self.put_i32(menu + field::NetworkMenu_nextPage, -1);
        self.put_i32(menu + field::NetworkMenu_previousPage, 0);
        self.put_i32(menu + field::NetworkMenu_itemResult, -1);
        self.put_i32(menu + field::NetworkMenu_characterResult, -1);
        self.put_i32(menu + field::NetworkMenu_stageResult, -1);
        self.put_i32(menu + field::NetworkMenu_readyMenu, 0);
        self.put_f32(menu + field::NetworkMenu_scrollLeft, 0.0f32);
        self.put_f32(menu + field::NetworkMenu_scrollRight, 0.0f32);
        self.put_i32(menu + field::NetworkMenu_hint, -1);
        i = 0;
        'cycle1: while i < 4 {
            self.put_i32((menu + field::NetworkMenu_choices) + i * 4, -1);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn releaseNetworkPanel(&self, window: i32) {
        self.put_i32(
            (data::networkPanels + (self.f32(window + field::Window_spacing) as i32) * 20)
                + field::NetworkPanel_window,
            0,
        );
    }
    pub(crate) fn clearNetworkPanels(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 27 {
            self.put_i32(
                (data::networkPanels + i * 20) + field::NetworkPanel_result,
                -1,
            );
            if self.i32((data::networkPanels + i * 20) + field::NetworkPanel_window) != 0 {
                self.endTask(
                    self.i32((data::networkPanels + i * 20) + field::NetworkPanel_window)
                        + field::Window_task,
                );
                self.put_i32(
                    (data::networkPanels + i * 20) + field::NetworkPanel_window,
                    0,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn applyPageChange(&self, menu: i32) {
        if self.i32(menu + field::NetworkMenu_nextPage) >= 0 {
            self.put_i32(
                menu + field::NetworkMenu_previousPage,
                self.i32(menu + field::NetworkMenu_page),
            );
            self.put_i32(
                menu + field::NetworkMenu_page,
                self.i32(menu + field::NetworkMenu_nextPage),
            );
            self.put_i32(menu + field::NetworkMenu_step, 0);
            self.put_i32(menu + field::NetworkMenu_nextPage, -1);
        }
    }
    pub(crate) fn updateNetworkMenu(&self, task: i32) {
        let mut state: i32 = 0;
        let menu: i32 = task;
        self.put_u32(
            menu + field::NetworkMenu_pressed,
            if self.dialogOpen() != 0 {
                0
            } else {
                self.u32(data::buttonsPressed)
            },
        );
        self.put_u32(
            menu + field::NetworkMenu_repeat,
            if self.dialogOpen() != 0 {
                0
            } else {
                self.u32(data::buttonsRepeated)
            },
        );
        state = self.getNetworkState();
        if (state as u32) == 0x80000029 {
            if self.i32(menu + field::NetworkMenu_page) != 8 {
                self.put_i32(menu + field::NetworkMenu_quitting, 0);
                self.put_i32(menu + field::NetworkMenu_nextPage, 8);
                self.applyPageChange(menu);
            }
        } else if (state as u32) == 0x8000002a {
            if self.i32(menu + field::NetworkMenu_page) != 10 {
                self.put_i32(menu + field::NetworkMenu_nextPage, 10);
                self.applyPageChange(menu);
            }
        } else {
            if self.i32(menu + field::NetworkMenu_quitting) != 0 {
                self.promptNetworkQuit(menu);
                return;
            }
            if (((((self.i32(menu + field::NetworkMenu_page) == 2)
                || (self.i32(menu + field::NetworkMenu_page) == 3))
                || (self.i32(menu + field::NetworkMenu_page) == 4))
                || (self.i32(menu + field::NetworkMenu_page) == 5))
                && (self.i32(menu + field::NetworkMenu_allowQuit) != 0))
                && ((self.u32(menu + field::NetworkMenu_pressed) & 8) != 0)
            {
                self.put_i32(menu + field::NetworkMenu_quitStep, 0);
                self.put_i32(menu + field::NetworkMenu_quitting, 1);
            }
        }
        self.dispatch(
            self.i32(data::networkPages + self.i32(menu + field::NetworkMenu_page) * 4),
            &[menu as i32],
        );
        self.applyPageChange(menu);
    }
    pub(crate) fn updateNetworkLogout(&self, task: i32) {
        let mut i: i32 = 0;
        let menu: i32 = task;
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setFadeState(0x20000000);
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
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    self.setNetworkState(12);
                    choice1 = 1000;
                    continue 'cases1;
                }
                1000 => {
                    if (self.getNetworkState() == 0) && !(self.dialogOpen() != 0) {
                        self.put_i32(menu + field::NetworkMenu_step, 2000);
                    }
                    break 'cases1;
                }
                2000 => {
                    self.put_i32(self.i32(menu + field::NetworkMenu_next), 1);
                    self.endTask(task);
                    self.restoreNetworkOptions();
                    return;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn promptNetworkQuit(&self, menu: i32) {
        let mut i: i32 = 0;
        let mut window: i32 = 0;
        let mut choice1 = self.i32(menu + field::NetworkMenu_quitStep);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.playSound(85, 4095, 4095);
                    i = 0;
                    'cycle2: while i < 27 {
                        if (i == 20)
                            || !(self
                                .i32((data::networkPanels + i * 20) + field::NetworkPanel_window)
                                != 0)
                        {
                            i = i.wrapping_add(1);
                            continue 'cycle2;
                        }
                        self.put_i32(
                            menu + field::NetworkMenu_previousHint,
                            self.i32(menu + field::NetworkMenu_hint),
                        );
                        self.put_i32(
                            (data::networkPanels + i * 20) + field::NetworkPanel_wasLocked,
                            self.windowLocked(
                                self.i32(
                                    (data::networkPanels + i * 20) + field::NetworkPanel_window,
                                ),
                            ),
                        );
                        self.put_i32(
                            (data::networkPanels + i * 20) + field::NetworkPanel_wasHidden,
                            self.windowHidden(
                                self.i32(
                                    (data::networkPanels + i * 20) + field::NetworkPanel_window,
                                ),
                            ),
                        );
                        self.setWindowLock(
                            self.i32((data::networkPanels + i * 20) + field::NetworkPanel_window),
                            1,
                        );
                        self.hideWindow(
                            self.i32((data::networkPanels + i * 20) + field::NetworkPanel_window),
                            1,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(menu + field::NetworkMenu_hint, 9);
                    self.put_i32(
                        menu + field::NetworkMenu_quit,
                        self.openNetworkPanel(20, 0, data::quitLayout, 28),
                    );
                    self.put_i32(
                        self.i32(menu + field::NetworkMenu_quit) + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_quitStep,
                        self.i32(menu + field::NetworkMenu_quitStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self
                        .i32(self.i32(menu + field::NetworkMenu_quit) + field::NetworkPanel_result)
                        == -1
                    {
                        break 'cases1;
                    }
                    match self
                        .i32(self.i32(menu + field::NetworkMenu_quit) + field::NetworkPanel_result)
                    {
                        0 => {
                            self.put_i32(menu + field::NetworkMenu_quitStep, 1000);
                        }
                        1 | -2 => {
                            self.put_i32(menu + field::NetworkMenu_quitStep, 2000);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                1000 => {
                    if self.isNetworkHost() != 0 {
                        self.closeNetworkHost();
                    } else {
                        self.leaveNetworkHost();
                    }
                    self.resetAllPeers();
                    self.put_i32(menu + field::NetworkMenu_previousCount, -1);
                    self.put_i32(menu + field::NetworkMenu_playerCount, -1);
                    self.put_i32(menu + field::NetworkMenu_itemsChosen, 0);
                    self.resetGuestPeers();
                    self.setNetworkRole(2);
                    self.setNetworkState(4);
                    self.put_i32(menu + field::NetworkMenu_hint, -1);
                    self.removeNetworkPanels();
                    self.closeWindow(
                        self.i32((data::networkPanels + 400) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_quitStep,
                        self.i32(menu + field::NetworkMenu_quitStep).wrapping_add(1),
                    );
                    choice1 = 1001;
                    continue 'cases1;
                }
                1001 => {
                    if !(self.i32((data::networkPanels + 400) + field::NetworkPanel_window) != 0) {
                        self.put_i32(menu + field::NetworkMenu_quitting, 0);
                        self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                        self.applyPageChange(menu);
                    }
                    break 'cases1;
                }
                2000 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 400) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_quitStep,
                        self.i32(menu + field::NetworkMenu_quitStep).wrapping_add(1),
                    );
                    choice1 = 2001;
                    continue 'cases1;
                }
                2001 => {
                    if !(self.i32((data::networkPanels + 400) + field::NetworkPanel_window) != 0) {
                        i = 0;
                        'cycle4: while i < 27 {
                            if (i == 20)
                                || !(self.i32(
                                    (data::networkPanels + i * 20) + field::NetworkPanel_window,
                                ) != 0)
                            {
                                i = i.wrapping_add(1);
                                continue 'cycle4;
                            }
                            window = self
                                .i32((data::networkPanels + i * 20) + field::NetworkPanel_window);
                            self.setWindowLock(
                                window,
                                self.i32(
                                    (data::networkPanels + i * 20) + field::NetworkPanel_wasLocked,
                                ),
                            );
                            window = self
                                .i32((data::networkPanels + i * 20) + field::NetworkPanel_window);
                            self.hideWindow(
                                window,
                                self.i32(
                                    (data::networkPanels + i * 20) + field::NetworkPanel_wasHidden,
                                ),
                            );
                            self.put_i32(
                                menu + field::NetworkMenu_hint,
                                self.i32(menu + field::NetworkMenu_previousHint),
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::NetworkMenu_quitting, 0);
                        self.applyPageChange(menu);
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
