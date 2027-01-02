use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawStagePanel(&self, window: i32) {
        let mut p: i32 = 0;
        let mut i: i32 = 0;
        let choices: i32 = self.i32(window + field::Window_items);
        let mut choice1 = self.i32(window + field::Window_state);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.openWindow(window);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.activateWindow(window);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    p = data::stageBackdrop;
                    'cycle2: while self.i32(p) != -1 {
                        self.drawLayoutIcon(window, self.i32(p));
                        {
                            let prior_value = p;
                            p = prior_value.wrapping_add(4);
                        };
                    }
                    i = 0;
                    'cycle3: while i < 4 {
                        if self.i32(choices + field::StageChoices_current) == i {
                            self.drawLayoutIcon(window, self.i32(data::currentStageIcons + i * 4));
                        } else if self.i32((choices + field::StageChoices_value) + i * 4) < 0 {
                            self.drawLayoutIcon(window, self.i32(data::unsetStageIcons + i * 4));
                        } else {
                            match i {
                                0 => {
                                    self.drawLayoutIcon(
                                        window,
                                        self.i32(
                                            data::stageSourceIcons
                                                + self.i32(
                                                    (choices + field::StageChoices_value) + i * 4,
                                                ) * 4,
                                        ),
                                    );
                                }
                                1 => {
                                    self.drawLayoutIcon(
                                        window,
                                        self.i32(
                                            data::stageMissionIcons
                                                + (self.i8(data::currentStage
                                                    + field::MissionStage_missionType)
                                                    as i32)
                                                    * 4,
                                        ),
                                    );
                                }
                                2 => {
                                    self.drawLayoutIcon(
                                        window,
                                        self.i32(
                                            data::stageDifficultyIcons
                                                + self.i32(
                                                    (choices + field::StageChoices_value) + i * 4,
                                                ) * 4,
                                        ),
                                    );
                                }
                                3 => {
                                    self.drawLayoutIcon(
                                        window,
                                        self.i32(data::unsetStageIcons + 12),
                                    );
                                }
                                _ => {}
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                3 => {
                    self.finishWindow(window);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn drawLobbyList(&self, task: i32) {
        let locals = self.locals(32);
        let mut i: i32 = 0;
        let mut window: i32 = 0;
        let mut frame: i32 = 0;
        let empty = locals.at(0);
        let mut p: i32 = 0;
        let mut x: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut peer: i32 = 0;
        let mut color: u32 = 0;
        let address = locals.at(16);
        let mut color2: u32 = 0;
        let mut length: u16 = 0;
        window = task;
        frame = window + field::Window_work;
        self.memset(empty, 0, 6);
        let mut choice1 = self.i32(window + field::Window_state);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_f32(
                        frame + field::LobbyFrame_fullWidth,
                        self.f32(window + field::Window_width),
                    );
                    self.put_f32(
                        frame + field::LobbyFrame_fullHeight,
                        self.f32(window + field::Window_height),
                    );
                    self.put_f32(frame + field::LobbyFrame_width, 0.0f32);
                    self.put_f32(frame + field::LobbyFrame_height, 0.0f32);
                    self.put_f32(
                        frame + field::LobbyFrame_centerX,
                        self.f32(window + field::Window_x)
                            + (self.f32(frame + field::LobbyFrame_fullWidth) / 2.0f32),
                    );
                    self.put_f32(
                        frame + field::LobbyFrame_centerY,
                        self.f32(window + field::Window_y)
                            + (self.f32(frame + field::LobbyFrame_fullHeight) / 2.0f32),
                    );
                    self.put_u32(frame + field::LobbyFrame_color, 0x80802020);
                    self.openWindow(window);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.activateWindow(window);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    p = data::listBackdrop;
                    'cycle2: while self.i32(p) != -1 {
                        self.drawLayoutIcon(window, self.i32(p));
                        {
                            let prior_value = p;
                            p = prior_value.wrapping_add(4);
                        };
                    }
                    x = 256.0f32;
                    y = 56.0f32;
                    if (self.i32(window + field::Window_style) != 0)
                        && !(self.i32(window + field::Window_inputLocked) != 0)
                    {
                        self.drawLayoutIcon(
                            window,
                            self.i32(
                                data::listHighlight
                                    + self.i32(window + field::Window_selection) * 4,
                            ),
                        );
                    }
                    i = 0;
                    'cycle3: while i < 3 {
                        peer = data::lobbyPeers + i * 24760;
                        if !(self.memcmp(peer + field::NetworkPeer_address, empty, 6) != 0) {
                            color = if self.i32(window + field::Window_selection) == i {
                                0xff00ffff
                            } else {
                                0xffffffff
                            };
                            self.setFontColor(
                                (color as u32).wrapping_shr(24) & 255,
                                (color as u32).wrapping_shr(16) & 255,
                                (color as u32).wrapping_shr(8) & 255,
                                color & 255,
                            );
                        } else {
                            color2 = if self.i32(window + field::Window_selection) == i {
                                0xff00ffff
                            } else {
                                0xffffffff
                            };
                            self.setFontColor(
                                (color2 as u32).wrapping_shr(24) & 255,
                                (color2 as u32).wrapping_shr(16) & 255,
                                (color2 as u32).wrapping_shr(8) & 255,
                                color2 & 255,
                            );
                            if (peer != 0)
                                && (self.memcmp(peer + field::NetworkPeer_address, address, 6) != 0)
                            {
                                length = self.u16(
                                    (peer + field::NetworkPeer_profile)
                                        + field::PeerProfile_nameLength,
                                );
                                self.setFontColor(255, 255, 255, 255);
                                self.drawText(
                                    1.0f32 + x,
                                    1.0f32 + y,
                                    (peer + field::NetworkPeer_profile) + field::PeerProfile_name,
                                    length as i32,
                                    0,
                                    0,
                                );
                                self.setFontColor(255, 8, 8, 8);
                                self.drawText(
                                    x,
                                    y,
                                    (peer + field::NetworkPeer_profile) + field::PeerProfile_name,
                                    length as i32,
                                    0,
                                    0,
                                );
                                self.resetFont();
                                self.drawLobbyIcon(
                                    window,
                                    self.i32(
                                        data::listGameIcons
                                            + (self.i8((data::listings + i * 104)
                                                + field::SessionListing_gameMode)
                                                as i32)
                                                * 4,
                                    ),
                                    x as i16,
                                    (16.0f32 + y) as i16,
                                );
                                self.drawLobbyIcon(
                                    window,
                                    self.i32(
                                        data::listMissionIcons
                                            + (self.i8((data::listings + i * 104)
                                                + field::SessionListing_missionType)
                                                as i32)
                                                * 4,
                                    ),
                                    (64.0f32 + x) as i16,
                                    (16.0f32 + y) as i16,
                                );
                                self.drawLobbyIcon(
                                    window,
                                    self.i32(
                                        data::sessionMapIcons
                                            + (self.i8((data::listings + i * 104)
                                                + field::SessionListing_mapMode)
                                                as i32)
                                                * 4,
                                    ),
                                    (128.0f32 + x) as i16,
                                    (16.0f32 + y) as i16,
                                );
                            }
                        }
                        y = y + 56.0f32;
                        i = i.wrapping_add(1);
                    }
                    if (self.i32(window + field::Window_style) != 0)
                        && !(self.i32(window + field::Window_inputLocked) != 0)
                    {
                        self.drawLayoutIcon(
                            window,
                            self.i32(
                                data::listPointers + self.i32(window + field::Window_selection) * 4,
                            ),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    self.finishWindow(window);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn drawSessionListing(&self, window: i32, listing: i32, x: f32, y: f32) {
        let mut value: u32 = 0;
        let mut digit: u32 = 0;
        let mut length: u16 = 0;
        let mut length2: u16 = 0;
        let mut p: i32 = data::sessionBackdrop;
        'cycle1: while self.i32(p) != -1 {
            self.drawLayoutIcon(window, self.i32(p));
            {
                let prior_value = p;
                p = prior_value.wrapping_add(4);
            };
        }
        length =
            self.u16((listing + field::SessionListing_profile) + field::PeerProfile_nameLength);
        self.setFontColor(255, 255, 255, 255);
        self.drawText(
            1.0f32 + 256.0f32,
            1.0f32 + 56.0f32,
            (listing + field::SessionListing_profile) + field::PeerProfile_name,
            length as i32,
            0,
            0,
        );
        self.setFontColor(255, 8, 8, 8);
        self.drawText(
            256.0f32,
            56.0f32,
            (listing + field::SessionListing_profile) + field::PeerProfile_name,
            length as i32,
            0,
            0,
        );
        self.resetFont();
        value = self.i32(listing + field::SessionListing_score) as u32;
        digit = value / 1000;
        value = value % 1000;
        if ((self.i32(listing + field::SessionListing_score) as u32) / 1000) != 0 {
            self.drawLobbyIcon(window, (digit as u32).wrapping_add(118) as i32, 392, 80);
        }
        digit = value / 100;
        value = value % 100;
        if (((self.i32(listing + field::SessionListing_score) as u32) / 1000) != 0)
            || ((self.i32(listing + field::SessionListing_score) as u32) >= 100)
        {
            self.drawLobbyIcon(window, (digit as u32).wrapping_add(118) as i32, 400, 80);
        }
        digit = value / 10;
        digit = value % 10;
        self.drawLobbyIcon(window, (digit as u32).wrapping_add(118) as i32, 408, 80);
        self.drawLobbyIcon(
            window,
            ((value % 10) as u32).wrapping_add(118) as i32,
            420,
            80,
        );
        length2 = self.u16(listing + field::SessionListing_titleLength);
        self.setFontColor(255, 255, 255, 255);
        self.drawText(
            1.0f32 + 256.0f32,
            1.0f32 + 128.0f32,
            listing + field::SessionListing_title,
            length2 as i32,
            0,
            0,
        );
        self.setFontColor(255, 8, 8, 8);
        self.drawText(
            256.0f32,
            128.0f32,
            listing + field::SessionListing_title,
            length2 as i32,
            0,
            0,
        );
        self.resetFont();
        p = data::sessionModeIcons
            + (self.i8(listing + field::SessionListing_gameMode) as i32) * 12;
        'cycle2: while self.i32(p) != -1 {
            self.drawLayoutIcon(window, self.i32(p));
            {
                let prior_value = p;
                p = prior_value.wrapping_add(4);
            };
        }
        self.drawLayoutIcon(
            window,
            self.i32(
                data::sessionMapIcons
                    + (self.i8(listing + field::SessionListing_mapMode) as i32) * 4,
            ),
        );
        self.drawLayoutIcon(
            window,
            self.i32(
                data::sessionMissionIcons
                    + (self.i8(listing + field::SessionListing_missionType) as i32) * 4,
            ),
        );
        self.drawLayoutIcon(
            window,
            self.i32(
                data::sessionDifficultyIcons
                    + (self.i8(listing + field::SessionListing_difficulty) as i32) * 4,
            ),
        );
        if self.i8(listing + field::SessionListing_avoidDetection) != 0 {
            self.drawLayoutIcon(window, 117);
        }
        value = self.i32(listing + field::SessionListing_timeLimit) as u32;
        digit = value / 0x4650;
        value = value % 0x4650;
        if ((self.i32(listing + field::SessionListing_timeLimit) as u32) / 0x4650) != 0 {
            self.drawLobbyIcon(window, (digit as u32).wrapping_add(118) as i32, 400, 176);
        }
        digit = value / 1800;
        value = value % 1800;
        self.drawLobbyIcon(window, (digit as u32).wrapping_add(118) as i32, 408, 176);
        digit = value / 300;
        value = value % 300;
        self.drawLobbyIcon(window, (digit as u32).wrapping_add(118) as i32, 424, 176);
        self.drawLobbyIcon(
            window,
            ((value % 30) as u32).wrapping_add(118) as i32,
            432,
            176,
        );
    }
    pub(crate) fn drawSessionInfo(&self, window: i32) {
        let locals = self.locals(16);
        let empty = locals.at(0);
        let mut listing: i32 = 0;
        self.memset(empty, 0, 6);
        let mut choice1 = self.i32(window + field::Window_state);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.openWindow(window);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.activateWindow(window);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    listing = self.i32(window + field::Window_items);
                    self.drawSessionListing(
                        window,
                        listing,
                        5.0f32 + self.f32(window + field::Window_x),
                        10.0f32 + self.f32(window + field::Window_y),
                    );
                    break 'cases1;
                }
                3 => {
                    self.finishWindow(window);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn drawSelectedLoadout(&self, task: i32) {
        let mut i: i32 = 0;
        let mut icon: i32 = 0;
        let mut slot: i32 = 0;
        let window: i32 = task;
        let mut p: i32 = data::loadoutBackdrop;
        'cycle1: while self.i32(p) != -1 {
            self.drawLayoutIcon(window, self.i32(p));
            {
                let prior_value = p;
                p = prior_value.wrapping_add(4);
            };
        }
        p = data::loadoutLabels;
        'cycle2: while self.i32(p) != -1 {
            self.drawLayoutIcon(window, self.i32(p));
            {
                let prior_value = p;
                p = prior_value.wrapping_add(4);
            };
        }
        slot = 0;
        i = 0;
        'cycle3: while i < 6 {
            if ((self.u8((data::selectedItems + field::SelectedItems_count) + i) as i32) > 0)
                && ((self.i16((data::selectedItems + field::SelectedItems_id) + i * 2) as i32)
                    != 10000)
            {
                match self.i16((data::selectedItems + field::SelectedItems_id) + i * 2) as i32 {
                    0x2711 => icon = 174,
                    0x2713 => icon = 175,
                    0x2718 => icon = 176,
                    0x2724 => icon = 177,
                    0x2719 => icon = 178,
                    0x2742 => icon = 179,
                    0x2730 => icon = 180,
                    0x2739 => icon = 181,
                    0x2748 => icon = 182,
                    0x2749 => icon = 183,
                    0x2746 => icon = 184,
                    0x274d => icon = 185,
                    0x2745 => icon = 186,
                    0x2744 => icon = 187,
                    0x2723 => icon = 188,
                    0x2715 => icon = 189,
                    0x2714 => icon = 190,
                    0x2734 => icon = 191,
                    0x2722 => icon = 192,
                    0x272f => icon = 193,
                    0x2716 => icon = 194,
                    0x2743 => icon = 195,
                    _ => {}
                }
                self.drawLobbyIcon(window, icon, ((slot * 32) + 72) as i16, 120);
                if (self.u8((data::selectedItems + field::SelectedItems_count) + i) as i32) >= 10 {
                    self.drawLobbyIcon(
                        window,
                        ((self.u8((data::selectedItems + field::SelectedItems_count) + i) as i32)
                            / 10)
                            + 118,
                        ((slot * 32) + 84) as i16,
                        136,
                    );
                }
                self.drawLobbyIcon(
                    window,
                    ((self.u8((data::selectedItems + field::SelectedItems_count) + i) as i32) % 10)
                        + 118,
                    ((slot * 32) + 92) as i16,
                    136,
                );
                slot = slot.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn drawLobbyLoadout(&self, window: i32) {
        let mut choice1 = self.i32(window + field::Window_state);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.openWindow(window);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.activateWindow(window);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.drawSelectedLoadout(window);
                    break 'cases1;
                }
                3 => {
                    self.finishWindow(window);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
