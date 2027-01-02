use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetLobbyCount(&self, menu: i32) {
        self.put_i32(menu + field::NetworkMenu_previousCount, -1);
        self.put_i32(menu + field::NetworkMenu_playerCount, -1);
        self.put_i32(menu + field::NetworkMenu_itemsChosen, 0);
        self.resetGuestPeers();
    }
    pub(crate) fn browseLobby(&self, menu: i32) {
        let mut state: i32 = 0;
        let mut length: u16 = 0;
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(menu + field::NetworkMenu_hint, 9);
                    self.setNetworkRole(2);
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    if self.i32((menu + field::NetworkMenu_choices) + 4) == -1 {
                        self.put_i32((menu + field::NetworkMenu_choices) + 4, 0);
                    }
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 0,
                        self.openNetworkPanel(3, 0, data::browseLayout, 28),
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 4,
                        self.openNetworkPanel(4, 0, 0, 0),
                    );
                    choice1 = 1000;
                    continue 'cases1;
                }
                1000 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 9);
                    self.hideWindow(
                        self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1001;
                    continue 'cases1;
                }
                1001 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.put_i32(
                        (menu + field::NetworkMenu_choices) + 4,
                        self.i32(
                            self.i32((menu + field::NetworkMenu_panels) + 0)
                                + field::NetworkPanel_result,
                        ),
                    );
                    match self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) {
                        0 => {
                            self.setNetworkRole(1);
                            self.advertiseSession(0);
                            self.put_i32(menu + field::NetworkMenu_step, 2000);
                        }
                        1 => {
                            self.setNetworkRole(2);
                            self.put_i32(menu + field::NetworkMenu_step, 1100);
                            self.put_i32((menu + field::NetworkMenu_choices) + 12, 0);
                            self.setWindowLock(
                                self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                                1,
                            );
                            self.setWindowLock(
                                self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                                0,
                            );
                        }
                        -2 => {
                            self.put_i32(menu + field::NetworkMenu_step, 3000);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                1100 => {
                    self.hideWindow(
                        self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        0,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        0,
                    );
                    self.put_i32(menu + field::NetworkMenu_hint, 1);
                    self.put_i32(
                        self.i32((menu + field::NetworkMenu_panels) + 4)
                            + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1101;
                    continue 'cases1;
                }
                1101 => {
                    if (self.u32(menu + field::NetworkMenu_pressed) & 0x8000) != 0 {
                        self.put_i32(
                            (menu + field::NetworkMenu_choices) + 12,
                            self.windowSelection(
                                self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                            ),
                        );
                        if !(self.hasLobbyPeer(self.i32((menu + field::NetworkMenu_choices) + 12))
                            != 0)
                        {
                            self.playSound(27, 4095, 4095);
                        } else {
                            self.playSound(22, 4095, 4095);
                            self.put_i32(menu + field::NetworkMenu_step, 1200);
                        }
                    } else if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 4)
                            + field::NetworkPanel_result,
                    ) != -1
                    {
                        self.put_i32(
                            (menu + field::NetworkMenu_choices) + 12,
                            self.i32(
                                self.i32((menu + field::NetworkMenu_panels) + 4)
                                    + field::NetworkPanel_result,
                            ),
                        );
                        if self.i32((menu + field::NetworkMenu_choices) + 12) == -2 {
                            self.put_i32(menu + field::NetworkMenu_step, 1000);
                        } else if self
                            .hasLobbyPeer(self.i32((menu + field::NetworkMenu_choices) + 12))
                            != 0
                        {
                            self.put_i32(menu + field::NetworkMenu_step, 1300);
                            self.setWindowLock(
                                self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                                1,
                            );
                        } else {
                            self.playSound(27, 4095, 4095);
                            self.put_i32(menu + field::NetworkMenu_step, 1100);
                        }
                    }
                    break 'cases1;
                }
                1200 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 9);
                    self.setWindowLock(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        1,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        1,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.memcpy(
                        menu + field::NetworkMenu_listing,
                        data::listings
                            + self.windowSelection(
                                self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                            ) * 104,
                        104,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 8,
                        self.openNetworkPanel(12, 0, menu + field::NetworkMenu_listing, 104),
                    );
                    break 'cases1;
                }
                1201 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 8)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1202;
                    continue 'cases1;
                }
                1202 => {
                    if self.i32((data::networkPanels + 240) + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    self.setWindowLock(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        0,
                    );
                    self.hideWindow(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                        0,
                    );
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 8)
                            + field::NetworkPanel_result,
                    ) == -2
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1100);
                        self.resetLobbyCount(menu);
                    } else if self.hasLobbyPeer(self.i32((menu + field::NetworkMenu_choices) + 12))
                        != 0
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1300);
                        self.setWindowLock(
                            self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                            1,
                        );
                    } else {
                        self.playSound(27, 4095, 4095);
                        self.put_i32(menu + field::NetworkMenu_step, 1100);
                        self.resetLobbyCount(menu);
                    }
                    break 'cases1;
                }
                1300 => {
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_i32(menu + field::NetworkMenu_hint, 10);
                    self.put_i32((menu + field::NetworkMenu_panels) + 16, 0);
                    self.hideWindow(
                        self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                        1,
                    );
                    self.setWindowLock(
                        self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                        1,
                    );
                    self.setNetworkOption(self.i32((menu + field::NetworkMenu_choices) + 12));
                    self.put_i32(
                        data::lobby + field::NetworkLobby_selectedPeer,
                        (data::session + field::NetworkSession_peers) + 0,
                    );
                    self.setNetworkState(0x400000d);
                    self.openNetworkPanel(1, 0, data::joiningLayout, 28);
                    self.put_i32(menu + field::NetworkMenu_timer, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1301;
                    continue 'cases1;
                }
                1301 => {
                    state = self.getNetworkState();
                    match state {
                        0x8000017 => {
                            self.closeWindow(
                                self.i32((data::networkPanels + 20) + field::NetworkPanel_window),
                            );
                            if !(self.i32((menu + field::NetworkMenu_panels) + 16) != 0) {
                                self.put_i32(
                                    (menu + field::NetworkMenu_panels) + 16,
                                    self.openNetworkPanel(18, 0, data::approvalLayout, 28),
                                );
                            }
                            self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                            self.put_i32(menu + field::NetworkMenu_step, 1600);
                            self.put_i32(menu + field::NetworkMenu_timer, 0);
                        }
                        0x4000015 => {
                            self.closeWindow(
                                self.i32((data::networkPanels + 20) + field::NetworkPanel_window),
                            );
                            self.put_i32(menu + field::NetworkMenu_step, 1400);
                            self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                        }
                        0x4000014 | 0x400000d | 0x400000e | 0x400000f | 0x4000011 | 0x4000010
                        | 0x4000012 | 0x4000013 => {}
                        _ => {}
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_timer,
                        self.i32(menu + field::NetworkMenu_timer).wrapping_add(1),
                    );
                    if (state != 0x8000017) && (self.i32(menu + field::NetworkMenu_timer) > 1800) {
                        self.closeWindow(
                            self.i32((data::networkPanels + 20) + field::NetworkPanel_window),
                        );
                        self.leaveNetworkHost();
                        self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                        self.put_i32(menu + field::NetworkMenu_step, 1400);
                    }
                    break 'cases1;
                }
                1400 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 4);
                    if self.i32(data::networkPanels + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 12,
                        self.openNetworkPanel(2, 0, data::joinErrorLayout, 28),
                    );
                    self.playSound(38, 4095, 4095);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1401;
                    continue 'cases1;
                }
                1401 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 12)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.closeWindow(
                        self.i32((data::networkPanels + 40) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1402;
                    continue 'cases1;
                }
                1402 => {
                    if !(self.i32((data::networkPanels + 40) + field::NetworkPanel_window) != 0) {
                        self.put_i32(menu + field::NetworkMenu_step, 1000);
                    }
                    break 'cases1;
                }
                1500 => {
                    if !(self.i32(data::networkPanels + field::NetworkPanel_window) != 0) {
                        self.put_i32(menu + field::NetworkMenu_step, 1000);
                    }
                    break 'cases1;
                }
                1600 => {
                    self.put_i32(
                        menu + field::NetworkMenu_timer,
                        self.i32(menu + field::NetworkMenu_timer).wrapping_add(1),
                    );
                    if self.i32(
                        ((data::session + field::NetworkSession_peers)
                            + self.findPeerSlot(data::lobby + field::NetworkLobby_address) * 24760)
                            + field::NetworkPeer_accepted,
                    ) != 0
                    {
                        self.closeWindow(
                            self.i32((data::networkPanels + 360) + field::NetworkPanel_window),
                        );
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    } else if (self.i32(
                        ((data::session + field::NetworkSession_peers) + 0)
                            + field::NetworkPeer_incomingStatus,
                    ) < 0)
                        || (self.i32(menu + field::NetworkMenu_timer) > 1800)
                    {
                        self.leaveNetworkHost();
                        self.closeWindow(
                            self.i32((data::networkPanels + 360) + field::NetworkPanel_window),
                        );
                        self.put_i32(menu + field::NetworkMenu_step, 1400);
                    }
                    break 'cases1;
                }
                1601 => {
                    if !(self.i32((data::networkPanels + 360) + field::NetworkPanel_window) != 0)
                        && !(self.i32(data::networkPanels + field::NetworkPanel_window) != 0)
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 2000);
                    }
                    break 'cases1;
                }
                1700 => {
                    if !(self.i32((data::networkPanels + 360) + field::NetworkPanel_window) != 0)
                        && !(self.i32(data::networkPanels + field::NetworkPanel_window) != 0)
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1100);
                    }
                    break 'cases1;
                }
                2000 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 60) + field::NetworkPanel_window),
                    );
                    self.closeWindow(
                        self.i32((data::networkPanels + 80) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2001;
                    continue 'cases1;
                }
                2001 => {
                    if (self.i32((data::networkPanels + 60) + field::NetworkPanel_window) != 0)
                        || (self.i32((data::networkPanels + 80) + field::NetworkPanel_window) != 0)
                    {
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
                    match self.i32((menu + field::NetworkMenu_choices) + 4) {
                        0 => {
                            self.resetLobbyCount(menu);
                            self.put_i32(menu + field::NetworkMenu_nextPage, 5);
                        }
                        1 => {
                            self.put_i32(menu + field::NetworkMenu_nextPage, 6);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                3000 => {
                    self.put_i32(menu + field::NetworkMenu_nextPage, 8);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawNetworkMenu(menu);
        self.drawSpriteList(data::lobbySprites, 5, 6, 0);
        length =
            self.u16((data::lobby + field::NetworkLobby_profile) + field::PeerProfile_nameLength);
        self.setFontColor(255, 8, 8, 8);
        self.drawText(
            25.0f32,
            65.0f32,
            (data::lobby + field::NetworkLobby_profile) + field::PeerProfile_name,
            length as i32,
            0,
            0,
        );
        self.setFontColor(255, 255, 255, 255);
        self.drawText(
            24.0f32,
            64.0f32,
            (data::lobby + field::NetworkLobby_profile) + field::PeerProfile_name,
            length as i32,
            0,
            0,
        );
        self.resetFont();
    }
}
