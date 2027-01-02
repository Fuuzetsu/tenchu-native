use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startNetworkNotice(&self) {
        self.openNetworkPanel(19, 0, data::noticeLayout, 28);
    }
    pub(crate) fn showDisconnect(&self, menu: i32) {
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setFadeState(0x20000000);
                    self.removeNetworkPanels();
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 4);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 0,
                        self.openNetworkPanel(17, 0, data::disconnectLayout, 28),
                    );
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    choice1 = 1000;
                    continue 'cases1;
                }
                1000 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.closeWindow(
                        self.i32((data::networkPanels + 340) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1001;
                    continue 'cases1;
                }
                1001 => {
                    if !(self.i32((data::networkPanels + 340) + field::NetworkPanel_window) != 0) {
                        self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                        self.put_i32(menu + field::NetworkMenu_previousCount, -1);
                        self.put_i32(menu + field::NetworkMenu_playerCount, -1);
                        self.put_i32(menu + field::NetworkMenu_itemsChosen, 0);
                        self.resetGuestPeers();
                        self.setNetworkState(4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawNetworkMenu(menu);
    }
    pub(crate) fn enterNetworkGame(&self, menu: i32) {
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(menu + field::NetworkMenu_timer, 0);
                    self.broadcastCommand(8193);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i32(
                        menu + field::NetworkMenu_timer,
                        self.i32(menu + field::NetworkMenu_timer).wrapping_add(1),
                    );
                    if self.getNetworkState() == 0x20000027 {
                        self.advertiseSession(0);
                        self.stopMusic(1);
                        self.removeNetworkPanels();
                        self.freeTextureGroup(data::networkTextures);
                        if self.getTexture(262) != 0 {
                            self.freeTexture(262);
                        }
                        self.put_i32(self.i32(menu + field::NetworkMenu_next), 3);
                        self.endTask(menu + field::NetworkMenu_task);
                    } else if (self.i32(menu + field::NetworkMenu_timer) > 1800)
                        || (self.getNetworkState() == 4)
                    {
                        if self.isNetworkHost() != 0 {
                            self.closeNetworkHost();
                        } else {
                            self.leaveNetworkHost();
                        }
                        self.setFadeState(0x20000000);
                        self.resetAllPeers();
                        self.put_i32(menu + field::NetworkMenu_previousCount, -1);
                        self.put_i32(menu + field::NetworkMenu_playerCount, -1);
                        self.put_i32(menu + field::NetworkMenu_itemsChosen, 0);
                        self.resetGuestPeers();
                        self.setNetworkRole(2);
                        self.setNetworkState(4);
                        self.setNetworkState(-2147483606);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
