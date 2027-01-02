use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkStartOption(&self, menu: i32) {
        self.put_u8((menu + field::NetworkMenu_disabled) + 1, 0);
        if self.occupiedPeerCount() > 1 {
            self.put_u8((menu + field::NetworkMenu_disabled) + 0, 0);
        } else {
            self.put_u8((menu + field::NetworkMenu_disabled) + 0, 1);
        }
        self.occupiedPeerCount();
    }
    pub(crate) fn guestLeft(&self, menu: i32) -> i32 {
        let mut lost: i32 = 0;
        let previous: i32 = self.i32(menu + field::NetworkMenu_playerCount);
        let count: i32 = self.acceptedPeerCount();
        if (self.i32(menu + field::NetworkMenu_previousCount) == 2)
            && (self.i32(menu + field::NetworkMenu_playerCount)
                < self.i32(menu + field::NetworkMenu_previousCount))
        {
            lost = 1;
        }
        self.put_i32(menu + field::NetworkMenu_previousCount, previous);
        self.put_i32(menu + field::NetworkMenu_playerCount, count);
        lost
    }
    pub(crate) fn missingGuest(&self, menu: i32) -> i32 {
        let mut missing: i32 = 0;
        let previous: i32 = self.i32(menu + field::NetworkMenu_playerCount);
        let count: i32 = self.acceptedPeerCount();
        if count != 2 {
            missing = 1;
        }
        self.put_i32(menu + field::NetworkMenu_previousCount, previous);
        self.put_i32(menu + field::NetworkMenu_playerCount, count);
        missing
    }
    pub(crate) fn updateHostMenu(&self, menu: i32) {
        let mut state: i32 = self.getNetworkState();
        match state {
            0x800001e => {
                if self.i32(menu + field::NetworkMenu_step) == 1001 {
                    self.put_i32(menu + field::NetworkMenu_step, 1100);
                } else if self.i32(menu + field::NetworkMenu_step) == 1031 {
                    self.put_i32(menu + field::NetworkMenu_step, 1032);
                }
            }
            _ => {}
        }
        let mut choice2 = self.i32(menu + field::NetworkMenu_step);
        'cases2: loop {
            match choice2 {
                0 => {
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.checkStartOption(menu);
                    self.put_i32(
                        menu + field::NetworkMenu_readyMenu,
                        self.put_i32(
                            (menu + field::NetworkMenu_panels) + 32,
                            self.openNetworkPanel(
                                5,
                                menu + field::NetworkMenu_disabled,
                                data::hostLayout,
                                28,
                            ),
                        ),
                    );
                    self.memcpy(
                        menu + field::NetworkMenu_listing,
                        data::session + field::NetworkSession_listing,
                        104,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 4,
                        self.openNetworkPanel(13, 0, menu + field::NetworkMenu_listing, 104),
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 8,
                        self.openNetworkPanel(15, 0, 0, 0),
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 28,
                        self.openNetworkPanel(25, 0, data::hostWaitLayout, 28),
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        1,
                    );
                    if self.i32((data::networkPanels + 100) + field::NetworkPanel_window) != 0 {
                        self.skipDisabledEntries(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                    }
                    self.requestFade(5, 0x20000000);
                    break 'cases2;
                }
                1 => {
                    if self.fadeFinished() != 0 {
                        self.guestLeft(menu);
                        if self.i32(menu + field::NetworkMenu_playerCount) < 2 {
                            self.put_i32(menu + field::NetworkMenu_step, 1000);
                        } else {
                            self.put_i32(menu + field::NetworkMenu_step, 1700);
                        }
                    }
                    break 'cases2;
                }
                1000 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_i32(menu + field::NetworkMenu_hint, 5);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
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
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        0,
                    );
                    self.put_i32((menu + field::NetworkMenu_choices) + 8, -1);
                    self.put_i32(
                        self.i32(menu + field::NetworkMenu_readyMenu) + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1001;
                    continue 'cases2;
                }
                1001 => {
                    self.checkStartOption(menu);
                    if self.guestLeft(menu) != 0 {
                        self.put_i32(menu + field::NetworkMenu_step, 1030);
                        break 'cases2;
                    }
                    if (self.u32(menu + field::NetworkMenu_pressed) & 4096) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32((menu + field::NetworkMenu_choices) + 8, 3);
                        self.put_i32(menu + field::NetworkMenu_resumeStep, 1000);
                    } else if (self.u32(menu + field::NetworkMenu_pressed) & 0x4000) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32((menu + field::NetworkMenu_choices) + 8, 1);
                    } else if (self.u32(menu + field::NetworkMenu_pressed) & 0x8000) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32((menu + field::NetworkMenu_choices) + 8, 2);
                    }
                    if self.i32((menu + field::NetworkMenu_choices) + 8) == -1 {
                        break 'cases2;
                    }
                    self.setWindowLock(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    match self.i32((menu + field::NetworkMenu_choices) + 8) {
                        3 => {
                            self.put_i32(menu + field::NetworkMenu_step, 1500);
                        }
                        _ => {
                            self.put_i32(menu + field::NetworkMenu_step, 2000);
                        }
                    }
                    break 'cases2;
                }
                1700 => {
                    self.put_i32(menu + field::NetworkMenu_timer, 0);
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_i32(menu + field::NetworkMenu_hint, 10);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowStyle(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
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
                    self.put_i32(
                        self.i32((menu + field::NetworkMenu_panels) + 32)
                            + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1701;
                    continue 'cases2;
                }
                1701 => {
                    self.put_i32(
                        menu + field::NetworkMenu_timer,
                        self.i32(menu + field::NetworkMenu_timer).wrapping_add(1),
                    );
                    if self.i32(menu + field::NetworkMenu_timer) > 450 {
                        self.put_i32(menu + field::NetworkMenu_step, 1030);
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                        self.setWindowLock(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                        self.hideWindow(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                        self.setWindowLock(
                            self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                            0,
                        );
                        self.hideWindow(
                            self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                            0,
                        );
                        break 'cases2;
                    }
                    self.guestLeft(menu);
                    if self.i32(menu + field::NetworkMenu_playerCount) == 2 {
                        self.setWindowStyle(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                        self.setWindowLock(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            0,
                        );
                        self.put_i32(menu + field::NetworkMenu_hint, 6);
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    }
                    break 'cases2;
                }
                1702 => {
                    self.checkStartOption(menu);
                    state = self.getNetworkState();
                    if self.missingGuest(menu) != 0 {
                        self.put_i32(menu + field::NetworkMenu_step, 1030);
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                        self.setWindowLock(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                        self.hideWindow(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                    } else if ((state as u32) & 0xff000000) == 0x10000000 {
                        self.put_i32((menu + field::NetworkMenu_choices) + 8, 0);
                        self.put_i32(menu + field::NetworkMenu_step, 1016);
                        self.setWindowLock(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                        self.hideWindow(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                    } else if (self.u32(menu + field::NetworkMenu_pressed) & 4096) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32((menu + field::NetworkMenu_choices) + 8, 3);
                        self.put_i32(menu + field::NetworkMenu_resumeStep, 1700);
                        self.put_i32(menu + field::NetworkMenu_step, 1500);
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                        self.setWindowLock(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                        self.hideWindow(
                            self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                            1,
                        );
                    } else {
                        match self.i32(
                            self.i32((menu + field::NetworkMenu_panels) + 32)
                                + field::NetworkPanel_result,
                        ) {
                            0 => {
                                self.put_i32((menu + field::NetworkMenu_choices) + 8, 0);
                                self.setWindowLock(
                                    self.i32(
                                        (data::networkPanels + 100) + field::NetworkPanel_window,
                                    ),
                                    1,
                                );
                                self.hideWindow(
                                    self.i32(
                                        (data::networkPanels + 100) + field::NetworkPanel_window,
                                    ),
                                    1,
                                );
                                self.put_i32(menu + field::NetworkMenu_step, 1010);
                                self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                            }
                            1 | -2 => {
                                self.put_i32((menu + field::NetworkMenu_choices) + 8, 1);
                                self.put_i32(menu + field::NetworkMenu_step, 2000);
                                self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                            }
                            _ => {}
                        }
                    }
                    break 'cases2;
                }
                1010 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(menu + field::NetworkMenu_hint, 7);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 12,
                        self.openNetworkPanel(16, 0, data::readyWaitLayout, 28),
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    if self.setNetworkReady(1) < 0 {
                        self.setNetworkState(-2147483606);
                    }
                    choice2 = 1011;
                    continue 'cases2;
                }
                1011 => {
                    if self.missingGuest(menu) != 0 {
                        self.put_i32(menu + field::NetworkMenu_step, 1014);
                        self.closeWindow(
                            self.i32((data::networkPanels + 320) + field::NetworkPanel_window),
                        );
                        break 'cases2;
                    }
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 12)
                            + field::NetworkPanel_result,
                    ) == -2
                    {
                        if self.setNetworkReady(0) < 0 {
                            self.setNetworkState(-2147483606);
                        }
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    } else if (self.allPeersReady() != 0)
                        || (((state as u32) & 0xff000000) == 0x10000000)
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1016);
                    }
                    if self.i32(menu + field::NetworkMenu_step) != 1011 {
                        self.closeWindow(
                            self.i32((data::networkPanels + 320) + field::NetworkPanel_window),
                        );
                    }
                    break 'cases2;
                }
                1012 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    if self.setNetworkReady(0) < 0 {
                        self.setNetworkState(-2147483606);
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1013;
                    continue 'cases2;
                }
                1013 => {
                    if self.i32((data::networkPanels + 320) + field::NetworkPanel_window) != 0 {
                        break 'cases2;
                    }
                    self.setWindowLock(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        0,
                    );
                    self.put_i32(menu + field::NetworkMenu_step, 1700);
                    break 'cases2;
                }
                1014 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1015;
                    continue 'cases2;
                }
                1015 => {
                    if self.i32((data::networkPanels + 320) + field::NetworkPanel_window) != 0 {
                        break 'cases2;
                    }
                    self.setNetworkReady(0);
                    self.put_i32(menu + field::NetworkMenu_step, 1030);
                    break 'cases2;
                }
                1016 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(menu + field::NetworkMenu_step, 2000);
                    break 'cases2;
                }
                1030 => {
                    self.put_i32(
                        menu + field::NetworkMenu_previousCount,
                        self.i32(menu + field::NetworkMenu_playerCount),
                    );
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(menu + field::NetworkMenu_hint, 4);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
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
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 16,
                        self.openNetworkPanel(23, 0, data::lostPeerLayout, 28),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1031;
                    continue 'cases2;
                }
                1031 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 16)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases2;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1032;
                    continue 'cases2;
                }
                1032 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 460) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1033;
                    continue 'cases2;
                }
                1033 => {
                    if !(self.i32((data::networkPanels + 460) + field::NetworkPanel_window) != 0) {
                        self.put_i32(menu + field::NetworkMenu_step, 1000);
                    }
                    break 'cases2;
                }
                1100 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.setLobbySelection(1);
                    self.put_i32(menu + field::NetworkMenu_hint, 2);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                        1,
                    );
                    if !(self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0) {
                        break 'cases2;
                    }
                    self.memcpy(
                        menu + field::NetworkMenu_nameBuffer,
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_profile)
                            + field::PeerProfile_name,
                        24,
                    );
                    self.put_i16((menu + field::NetworkMenu_name) + field::LobbyText_x, 24);
                    self.put_i16((menu + field::NetworkMenu_name) + field::LobbyText_y, 104);
                    self.put_u16(
                        (menu + field::NetworkMenu_name) + field::LobbyText_length,
                        self.u16(
                            (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_profile)
                                + field::PeerProfile_nameLength,
                        ),
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_name) + field::LobbyText_text,
                        menu + field::NetworkMenu_nameBuffer,
                    );
                    self.put_i32(
                        data::requestLayout + field::LobbyTextLayout_labels,
                        menu + field::NetworkMenu_name,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 20,
                        self.openNetworkPanel(7, 0, data::requestLayout, 40),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1101;
                    continue 'cases2;
                }
                1101 => {
                    if state == 0x800001f {
                        self.setLobbySelection(0);
                        self.closeWindow(
                            self.i32((data::networkPanels + 140) + field::NetworkPanel_window),
                        );
                        self.put_i32(menu + field::NetworkMenu_step, 1200);
                        break 'cases2;
                    }
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 20)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases2;
                    }
                    self.setLobbySelection(0);
                    self.setNetworkState(0x8000016);
                    match self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 20)
                            + field::NetworkPanel_result,
                    ) {
                        0 => {
                            self.put_i32(menu + field::NetworkMenu_step, 1700);
                            self.acceptSelectedPeer();
                        }
                        1 | -2 => {
                            self.closeNetworkHost();
                            self.setNetworkState(0x8000016);
                            self.put_i32(menu + field::NetworkMenu_step, 1000);
                        }
                        _ => {}
                    }
                    break 'cases2;
                }
                1200 => {
                    if self.i32((data::networkPanels + 140) + field::NetworkPanel_window) != 0 {
                        break 'cases2;
                    }
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.closeNetworkHost();
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    break 'cases2;
                }
                1201 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 40) + field::NetworkPanel_window),
                    );
                    self.setNetworkState(0x8000016);
                    self.put_i32(menu + field::NetworkMenu_step, 1030);
                    break 'cases2;
                }
                1500 => {
                    if self.setNetworkReady(0) < 0 {
                        self.setNetworkState(-2147483606);
                        break 'cases2;
                    }
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.hideWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(menu + field::NetworkMenu_hint, 9);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 24,
                        self.openNetworkPanel(21, 0, data::leaveRoomLayout, 28),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1501;
                    continue 'cases2;
                }
                1501 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 24)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases2;
                    }
                    self.closeWindow(
                        self.i32((data::networkPanels + 420) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 1502;
                    continue 'cases2;
                }
                1502 => {
                    if self.i32((data::networkPanels + 420) + field::NetworkPanel_window) != 0 {
                        break 'cases2;
                    }
                    match self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 24)
                            + field::NetworkPanel_result,
                    ) {
                        0 => {
                            self.put_i32(menu + field::NetworkMenu_step, 2000);
                        }
                        1 | -2 => {
                            self.put_i32(
                                menu + field::NetworkMenu_step,
                                self.i32(menu + field::NetworkMenu_resumeStep),
                            );
                        }
                        _ => {}
                    }
                    break 'cases2;
                }
                2000 => {
                    match self.i32((menu + field::NetworkMenu_choices) + 8) {
                        1 => {
                            self.put_i32(
                                menu + field::NetworkMenu_step,
                                self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                            );
                        }
                        2 => {
                            self.put_i32(menu + field::NetworkMenu_step, 2003);
                        }
                        0 => {
                            self.put_i32(
                                menu + field::NetworkMenu_step,
                                self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                            );
                        }
                        3 => {
                            self.leaveNetworkHost();
                            self.setNetworkState(4);
                            self.resetGuestPeers();
                            {
                                let place = menu + field::NetworkMenu_step;
                                self.put_i32(place, self.i32(place) + 2);
                            };
                        }
                        _ => {}
                    }
                    break 'cases2;
                }
                2001 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 2002;
                    continue 'cases2;
                }
                2002 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases2;
                    }
                    choice2 = 2003;
                    continue 'cases2;
                }
                2003 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 500) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 100) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 260) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 300) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice2 = 2004;
                    continue 'cases2;
                }
                2004 => {
                    if (((self.i32((data::networkPanels + 260) + field::NetworkPanel_window) != 0)
                        || (self.i32((data::networkPanels + 300) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 300) + field::NetworkPanel_window)
                            != 0))
                        || (self.i32((data::networkPanels + 500) + field::NetworkPanel_window) != 0)
                    {
                        break 'cases2;
                    }
                    match self.i32((menu + field::NetworkMenu_choices) + 8) {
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
                        2 => {
                            self.put_i32(menu + field::NetworkMenu_nextPage, 5);
                        }
                        0 => {
                            self.setNetworkState(0x10000023);
                            self.put_i32(menu + field::NetworkMenu_nextPage, 9);
                        }
                        3 => {
                            self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            break;
        }
        self.drawNetworkMenu(menu);
    }
}
