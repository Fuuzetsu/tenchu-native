use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawLobbyIcon(&self, window: i32, code: i32, x: i16, y: i16) {
        let mut index: i32 = 0;
        let mut effect: i32 = 0;
        let mut shift: f32 = 0.0f32;
        let mut frame: i32 = 0;
        let mut drawX: i16 = 0;
        let mut drawY: i16 = 0;
        let mut alpha: u32 = 0;
        if code == -1 {
            return;
        }
        index = code & 0xffffff;
        effect = ((code as u32) & 0xff000000) as i32;
        if !(window != 0) {
            self.drawSpriteAt(data::lobbySprites + index * 48, x, y, 0);
            return;
        } else {
            match effect {
                0 => {
                    self.drawSpriteAt(data::lobbySprites + index * 48, x, y, 0);
                }
                0x1000000 => {
                    frame = if (self.i32(window + field::Window_cursorTime) as u32) < 2 {
                        self.i32(window + field::Window_cursorTime)
                    } else {
                        2
                    };
                    frame = 2 - frame;
                    drawX = ((x as i32) + self.i32(data::lobbyPointerX + frame * 4)) as i16;
                    drawY = ((y as i32) + self.i32(data::lobbyPointerY + frame * 4)) as i16;
                    self.drawSpriteAt(data::lobbySprites + index * 48, drawX, drawY, 0);
                }
                0x2000000 => {
                    shift = 0.25f32 * (((self.i32(window + field::Window_age) as u32) % 16) as f32);
                    drawX = (x as i32) as i16;
                    drawY = ((((y as i32) as f32) - shift) as i32) as i16;
                    self.drawSpriteAt(data::lobbySprites + index * 48, drawX, drawY, 0);
                }
                0x3000000 => {
                    shift = 0.25f32 * (((self.i32(window + field::Window_age) as u32) % 16) as f32);
                    drawX = (x as i32) as i16;
                    drawY = ((((y as i32) as f32) + shift) as i32) as i16;
                    self.drawSpriteAt(data::lobbySprites + index * 48, drawX, drawY, 0);
                }
                0x4000000 => {
                    shift = 0.25f32 * (((self.i32(window + field::Window_age) as u32) % 16) as f32);
                    drawX = ((((x as i32) as f32) - shift) as i32) as i16;
                    drawY = (y as i32) as i16;
                    self.drawSpriteAt(data::lobbySprites + index * 48, drawX, drawY, 0);
                }
                0x5000000 => {
                    shift = 0.25f32 * (((self.i32(window + field::Window_age) as u32) % 16) as f32);
                    drawX = ((((x as i32) as f32) + shift) as i32) as i16;
                    drawY = (y as i32) as i16;
                    self.drawSpriteAt(data::lobbySprites + index * 48, drawX, drawY, 0);
                }
                0x6000000 => {
                    frame = ((self.i32(window + field::Window_age) as u32) % 48) as i32;
                    shift = (3.1415927410125732f32 * (frame as f32)) / 48.0f32;
                    alpha = (128.0f32 + (127.0f32 * self.angleSin(shift))) as u32;
                    alpha = (alpha as u32).wrapping_shl(24);
                    alpha = alpha | 0xffffff;
                    self.drawTintedSprite(data::lobbySprites + index * 48, x, y, alpha, 0);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn drawLobbyLayout(&self, window: i32, layout: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut p: i32 = self.i32(layout + field::LobbyLayout_background);
        if p != 0 {
            'cycle1: while self.i32(p) != -1 {
                self.drawLayoutIcon(window, self.i32(p));
                {
                    let prior_value = p;
                    p = prior_value.wrapping_add(4);
                };
            }
        }
        if self.i32(layout + field::LobbyLayout_highlight) != 0 {
            p = self.i32(layout + field::LobbyLayout_highlight)
                + (self.i32(window + field::Window_selection)
                    * self.i32(layout + field::LobbyLayout_selectionSize))
                    * 4;
            i = 0;
            'cycle2: while i < self.i32(layout + field::LobbyLayout_selectionSize) {
                self.drawLayoutIcon(window, self.i32(p));
                {
                    {
                        let prior_value = p;
                        p = prior_value.wrapping_add(4);
                    };
                    {
                        let prior_value = i;
                        i = prior_value.wrapping_add(1);
                    }
                };
            }
        }
        if self.i32(layout + field::LobbyLayout_rows) != 0 {
            p = self.i32(layout + field::LobbyLayout_rows);
            i = 0;
            'cycle3: while i < self.i32(window + field::Window_count) {
                j = 0;
                'cycle4: while j < self.i32(layout + field::LobbyLayout_rowSize) {
                    self.drawLayoutIcon(window, self.i32(p));
                    {
                        {
                            let prior_value = p;
                            p = prior_value.wrapping_add(4);
                        };
                        {
                            let prior_value = j;
                            j = prior_value.wrapping_add(1);
                        }
                    };
                }
                i = i.wrapping_add(1);
            }
        }
        if ((self.i32(window + field::Window_style) != 0)
            && !(self.i32(window + field::Window_inputLocked) != 0))
            && (self.i32(layout + field::LobbyLayout_cursor) != 0)
        {
            self.drawLayoutIcon(
                window,
                self.i32(
                    self.i32(layout + field::LobbyLayout_cursor)
                        + self.i32(window + field::Window_selection) * 4,
                ),
            );
        }
    }
    pub(crate) fn drawLobbyPanel(&self, window: i32) {
        let layout: i32 = self.i32(window + field::Window_items);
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
                    self.drawLobbyLayout(window, layout);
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
    pub(crate) fn drawLobbyText(&self, label: i32) {
        let length: u16 = self.u16(label + field::LobbyText_length);
        let text: i32 = self.i32(label + field::LobbyText_text);
        let y: f32 = self.i16(label + field::LobbyText_y) as f32;
        let x: f32 = self.i16(label + field::LobbyText_x) as f32;
        self.setFontColor(255, 255, 255, 255);
        self.drawText(1.0f32 + x, 1.0f32 + y, text, length as i32, 0, 0);
        self.setFontColor(255, 8, 8, 8);
        self.drawText(x, y, text, length as i32, 0, 0);
        self.resetFont();
    }
    pub(crate) fn drawLobbyTextPanel(&self, window: i32) {
        let mut i: i32 = 0;
        let layout: i32 = self.i32(window + field::Window_items);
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
                    self.drawLobbyLayout(window, layout + field::LobbyTextLayout_icons);
                    if self.i32(layout + field::LobbyTextLayout_labels) != 0 {
                        i = 0;
                        'cycle2: while i < self.i32(layout + field::LobbyTextLayout_count) {
                            self.drawLobbyText(
                                self.i32(layout + field::LobbyTextLayout_labels) + i * 12,
                            );
                            i = i.wrapping_add(1);
                        }
                    }
                    if self.i32(layout + field::LobbyTextLayout_selections) != 0 {
                        self.drawLobbyText(
                            self.i32(layout + field::LobbyTextLayout_selections)
                                + self.i32(window + field::Window_selection) * 12,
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
    pub(crate) fn drawNetworkMenu(&self, menu: i32) {
        let mut p: i32 = 0;
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.put_f32(
            menu + field::NetworkMenu_scrollLeft,
            if (self.f32(menu + field::NetworkMenu_scrollLeft) - 0.4000000059604645f32) < 0.0f32 {
                ((self.f32(menu + field::NetworkMenu_scrollLeft) - 0.4000000059604645f32)
                    + 256.0f32)
                    + 1.0f32
            } else if (self.f32(menu + field::NetworkMenu_scrollLeft) - 0.4000000059604645f32)
                > 256.0f32
            {
                ((self.f32(menu + field::NetworkMenu_scrollLeft) - 0.4000000059604645f32)
                    - 256.0f32)
                    - 1.0f32
            } else {
                self.f32(menu + field::NetworkMenu_scrollLeft) - 0.4000000059604645f32
            },
        );
        self.put_f32(
            menu + field::NetworkMenu_scrollRight,
            if (self.f32(menu + field::NetworkMenu_scrollRight) - 0.4000000059604645f32) < 0.0f32 {
                ((self.f32(menu + field::NetworkMenu_scrollRight) - 0.4000000059604645f32)
                    + 256.0f32)
                    + 1.0f32
            } else if (self.f32(menu + field::NetworkMenu_scrollRight) - 0.4000000059604645f32)
                > 256.0f32
            {
                ((self.f32(menu + field::NetworkMenu_scrollRight) - 0.4000000059604645f32)
                    - 256.0f32)
                    - 1.0f32
            } else {
                self.f32(menu + field::NetworkMenu_scrollRight) - 0.4000000059604645f32
            },
        );
        self.sceGuTexWrap(0, 0);
        self.drawSpriteUV(
            data::lobbySprites,
            self.f32(menu + field::NetworkMenu_scrollLeft) as u32,
            0,
            0,
        );
        self.drawSpriteUV(
            data::lobbySprites + 48,
            self.f32(menu + field::NetworkMenu_scrollRight) as u32,
            0,
            0,
        );
        self.sceGuTexWrap(1, 1);
        self.drawSpriteAt(data::lobbySprites + 96, 0, 0, 0);
        if self.i32(menu + field::NetworkMenu_page) == 5 {
            self.drawSpriteList(data::lobbySprites, 4, 4, 0);
        } else {
            self.drawSpriteList(data::lobbySprites, 3, 4, 0);
        }
        if self.i32(menu + field::NetworkMenu_hint) != -1 {
            p = data::commonHint;
            'cycle1: while self.i32(p) != -1 {
                self.drawLayoutIcon(0, self.i32(p));
                {
                    let prior_value = p;
                    p = prior_value.wrapping_add(4);
                };
            }
            p = self.i32(data::lobbyHints + self.i32(menu + field::NetworkMenu_hint) * 4);
            'cycle2: while self.i32(p) != -1 {
                self.drawLayoutIcon(0, self.i32(p));
                {
                    let prior_value = p;
                    p = prior_value.wrapping_add(4);
                };
            }
        }
    }
}
