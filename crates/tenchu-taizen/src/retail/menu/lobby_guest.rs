use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn closeGuestWindows(&self) {
        self.closeWindow(self.i32((data::networkPanels + 300) + field::NetworkPanel_window));
        self.closeWindow(self.i32((data::networkPanels + 260) + field::NetworkPanel_window));
        self.closeWindow(self.i32((data::networkPanels + 120) + field::NetworkPanel_window));
        self.closeWindow(self.i32((data::networkPanels + 460) + field::NetworkPanel_window));
        self.closeWindow(self.i32((data::networkPanels + 420) + field::NetworkPanel_window));
    }
    pub(crate) fn updateGuestMenu(&self, menu: i32) {
        let mut state: i32 = 0;
        self.memcpy(
            menu + field::NetworkMenu_listing,
            data::session + field::NetworkSession_listing,
            104,
        );
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_readyMenu,
                        self.openNetworkPanel(6, 0, data::guestLayout, 28),
                    );
                    self.memcpy(
                        menu + field::NetworkMenu_listing,
                        data::session + field::NetworkSession_listing,
                        104,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 24,
                        self.openNetworkPanel(13, 0, menu + field::NetworkMenu_listing, 104),
                    );
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 4,
                        self.openNetworkPanel(15, 0, 0, 0),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::NetworkMenu_step, 1000);
                    }
                    break 'cases1;
                }
                1000 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_i32(menu + field::NetworkMenu_hint, 6);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        0,
                    );
                    self.put_i32(
                        self.i32(menu + field::NetworkMenu_readyMenu) + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1001 => {
                    state = self.getNetworkState();
                    if state == 4 {
                        self.put_i32(menu + field::NetworkMenu_step, 1030);
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    } else if ((state as u32) & 0xff000000) == 0x10000000 {
                        self.put_i32(menu + field::NetworkMenu_step, 4000);
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    } else if (self.u32(menu + field::NetworkMenu_pressed) & 4096) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32((menu + field::NetworkMenu_choices) + 12, -2);
                        self.put_i32(menu + field::NetworkMenu_step, 1100);
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    } else if self.i32(
                        self.i32(menu + field::NetworkMenu_readyMenu) + field::NetworkPanel_result,
                    ) != -1
                    {
                        if self.i32(
                            self.i32(menu + field::NetworkMenu_readyMenu)
                                + field::NetworkPanel_result,
                        ) == 0
                        {
                            self.put_i32(
                                (menu + field::NetworkMenu_choices) + 12,
                                self.i32(
                                    self.i32(menu + field::NetworkMenu_readyMenu)
                                        + field::NetworkPanel_result,
                                ),
                            );
                            self.put_i32(menu + field::NetworkMenu_step, 1010);
                            self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                        } else {
                            self.put_i32((menu + field::NetworkMenu_choices) + 12, 1);
                            self.put_i32(menu + field::NetworkMenu_step, 2000);
                            self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                        }
                    }
                    break 'cases1;
                }
                1002 => {
                    if self.i32((data::networkPanels + 120) + field::NetworkPanel_window) != 0 {
                        self.closeWindow(
                            self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        );
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1003;
                    continue 'cases1;
                }
                1003 => {
                    if self.i32((data::networkPanels + 120) + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1004;
                    continue 'cases1;
                }
                1004 => {
                    self.put_i32(menu + field::NetworkMenu_step, 2000);
                    break 'cases1;
                }
                1010 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 7);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 8,
                        self.openNetworkPanel(16, 0, data::readyWaitLayout, 28),
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    if self.setNetworkReady(1) < 0 {
                        self.setNetworkState(-2147483606);
                    }
                    choice1 = 1011;
                    continue 'cases1;
                }
                1011 => {
                    state = self.getNetworkState();
                    if state == 4 {
                        self.closeWindow(
                            self.i32((data::networkPanels + 320) + field::NetworkPanel_window),
                        );
                        self.put_i32(menu + field::NetworkMenu_step, 1030);
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    } else if (self.u32(menu + field::NetworkMenu_pressed) & 0x4000) != 0 {
                        if self.setNetworkReady(0) < 0 {
                            self.setNetworkState(-2147483606);
                        }
                        self.playSound(22, 4095, 4095);
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    } else if (self.allPeersReady() != 0)
                        || (((state as u32) & 0xff000000) == 0x10000000)
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1014);
                    }
                    break 'cases1;
                }
                1012 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 320) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1013;
                    continue 'cases1;
                }
                1013 => {
                    if self.i32((data::networkPanels + 320) + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        0,
                    );
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    if self.setNetworkReady(0) < 0 {
                        self.setNetworkState(-2147483606);
                    }
                    break 'cases1;
                }
                1014 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 320) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1015;
                    continue 'cases1;
                }
                1015 => {
                    if self.i32((data::networkPanels + 320) + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        0,
                    );
                    self.put_i32(menu + field::NetworkMenu_step, 4000);
                    break 'cases1;
                }
                1030 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(menu + field::NetworkMenu_hint, 4);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 12,
                        self.openNetworkPanel(23, 0, data::lostPeerLayout, 28),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1031;
                    continue 'cases1;
                }
                1031 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 12)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.closeGuestWindows();
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1032;
                    continue 'cases1;
                }
                1032 => {
                    if (((((self.i32((data::networkPanels + 300) + field::NetworkPanel_window)
                        != 0)
                        || (self.i32((data::networkPanels + 120) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 260) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 420) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 460) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 40) + field::NetworkPanel_window) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_step, 3000);
                    break 'cases1;
                }
                1100 => {
                    if self.setNetworkReady(0) < 0 {
                        self.setNetworkState(-2147483606);
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.hideWindow(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(menu + field::NetworkMenu_hint, 9);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 16,
                        self.openNetworkPanel(21, 0, data::quitLayout, 28),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1101;
                    continue 'cases1;
                }
                1101 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 16)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.closeWindow(
                        self.i32((data::networkPanels + 420) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1102;
                    continue 'cases1;
                }
                1102 => {
                    if self.i32((data::networkPanels + 420) + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    match self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 16)
                            + field::NetworkPanel_result,
                    ) {
                        0 => {
                            self.put_i32(
                                menu + field::NetworkMenu_step,
                                self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                            );
                        }
                        1 | -2 => {
                            self.put_i32(menu + field::NetworkMenu_step, 1000);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                1103 => {
                    self.closeGuestWindows();
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1104;
                    continue 'cases1;
                }
                1104 => {
                    if (((((self.i32((data::networkPanels + 300) + field::NetworkPanel_window)
                        != 0)
                        || (self.i32((data::networkPanels + 120) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 260) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 420) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 460) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 40) + field::NetworkPanel_window) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_step, 3000);
                    break 'cases1;
                }
                2000 => {
                    match self.i32((menu + field::NetworkMenu_choices) + 12) {
                        1 => {
                            self.put_i32(
                                menu + field::NetworkMenu_step,
                                self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                            );
                        }
                        -2 => {
                            {
                                let place = menu + field::NetworkMenu_step;
                                self.put_i32(place, self.i32(place) + 3);
                            };
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                2001 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2002;
                    continue 'cases1;
                }
                2002 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2003;
                    continue 'cases1;
                }
                2003 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2004;
                    continue 'cases1;
                }
                2004 => {
                    if (((self.i32((data::networkPanels + 300) + field::NetworkPanel_window) != 0)
                        || (self.i32((data::networkPanels + 120) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 40) + field::NetworkPanel_window) != 0))
                        || (self.i32((data::networkPanels + 260) + field::NetworkPanel_window) != 0)
                    {
                        break 'cases1;
                    }
                    match self.i32((menu + field::NetworkMenu_choices) + 12) {
                        1 => {
                            state = self.getNetworkState();
                            if (((state as u32) & 0xff000000) == 0x10000000)
                                || (((state as u32) & 0xff000000) == 0x20000000)
                            {
                                self.put_i32(menu + field::NetworkMenu_nextPage, 9);
                            } else {
                                self.put_i32(menu + field::NetworkMenu_nextPage, 6);
                            }
                        }
                        -2 => {
                            self.leaveNetworkHost();
                            self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                3000 => {
                    self.leaveNetworkHost();
                    self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                    break 'cases1;
                }
                4000 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 120) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 4001;
                    continue 'cases1;
                }
                4001 => {
                    if (((self.i32((data::networkPanels + 300) + field::NetworkPanel_window) != 0)
                        || (self.i32((data::networkPanels + 120) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 40) + field::NetworkPanel_window) != 0))
                        || (self.i32((data::networkPanels + 260) + field::NetworkPanel_window) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 4002;
                    continue 'cases1;
                }
                4002 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 4003;
                    continue 'cases1;
                }
                4003 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::NetworkMenu_nextPage, 9);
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
