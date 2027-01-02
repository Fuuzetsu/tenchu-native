use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn loadNetworkMenu(&self, menu: i32) {
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.loadTextureGroup(
                        data::networkTextures,
                        data::networkArchive,
                        menu + field::NetworkMenu_loaded,
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !(self.i32(menu + field::NetworkMenu_loaded) != 0) {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.requestFade(5, 0x20000000);
                    self.startMusic(data::networkTrack, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    if self.fadeFinished() != 0 {
                        if !(self.i32(menu + field::NetworkMenu_returning) != 0) {
                            self.put_i32(menu + field::NetworkMenu_nextPage, 1);
                        } else {
                            self.setNetworkRole(2);
                            self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if self.i32(menu + field::NetworkMenu_step) > 3 {
            self.drawNetworkMenu(menu);
        }
    }
    pub(crate) fn connectLobby(&self, menu: i32) {
        let mut phase: i32 = 0;
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i32(menu + field::NetworkMenu_step, 500);
                    break 'cases1;
                }
                500 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 9);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 0,
                        self.openNetworkPanel(26, 0, data::connectLayout, 28),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 501;
                    continue 'cases1;
                }
                501 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) != -1
                    {
                        break 'cases1;
                    }
                    self.closeWindow(
                        self.i32((data::networkPanels + 480) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 502;
                    continue 'cases1;
                }
                502 => {
                    if self.i32((data::networkPanels + 480) + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_hint, -1);
                    match self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) {
                        0 => {
                            self.put_i32(menu + field::NetworkMenu_step, 1000);
                        }
                        1 | -2 => {
                            self.put_i32(menu + field::NetworkMenu_nextPage, 8);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                1000 => {
                    self.setNetworkState(6);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1001 => {
                    if !(self.networkBusy() != 0) {
                        phase = self.networkPhase();
                        if phase == 1 {
                            self.setNetworkRole(2);
                            self.put_i32(
                                menu + field::NetworkMenu_step,
                                self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                            );
                        } else if phase < 0 {
                            self.put_i32(menu + field::NetworkMenu_nextPage, 8);
                        }
                    }
                    break 'cases1;
                }
                1002 => {
                    if self.i32(data::lobby + field::NetworkLobby_step) >= 0 {
                        if self.lobbyStarting() != 0 {
                            self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                        } else {
                            self.put_i32(menu + field::NetworkMenu_step, 1100);
                        }
                    }
                    break 'cases1;
                }
                1100 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 4);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 0,
                        self.openNetworkPanel(24, 0, data::connectionErrorLayout, 28),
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
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) != -1
                    {
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                1102 => {
                    self.put_i32(menu + field::NetworkMenu_hint, -1);
                    self.closeWindow(
                        self.i32((data::networkPanels + 480) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1103;
                    continue 'cases1;
                }
                1103 => {
                    if !(self.i32((data::networkPanels + 480) + field::NetworkPanel_window) != 0) {
                        self.put_i32(menu + field::NetworkMenu_nextPage, 8);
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
