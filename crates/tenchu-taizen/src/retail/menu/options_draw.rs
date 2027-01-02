use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawOptionBanner(&self) {
        self.drawSprite(78, 63, 0, 32, 64, 0, 320, 32, 64, 0xffffffff);
        self.drawSprite(110, 63, 0, 256, 64, 32, 320, 192, 64, 0xffffffff);
        self.drawSprite(366, 63, 0, 32, 64, 224, 320, 32, 64, 0xffffffff);
    }
    pub(crate) fn drawOptions(&self, menu: i32) {
        let locals = self.locals(32);
        let mut profile: i32 = 0;
        let categoryY = locals.at(0);
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut i: i32 = 0;
        let mut offset: i32 = 0;
        let mut row: i32 = 0;
        let mut x2: i32 = 0;
        let mut y2: i32 = 0;
        let mut x3: i32 = 0;
        let mut y3: i32 = 0;
        let mut x4: i32 = 0;
        let mut y4: i32 = 0;
        let mut x5: i32 = 0;
        let mut y5: i32 = 0;
        let mut x6: i32 = 0;
        let mut y6: i32 = 0;
        let mut x7: i32 = 0;
        let mut y7: i32 = 0;
        let mut x8: i32 = 0;
        let mut y8: i32 = 0;
        let mut x9: i32 = 0;
        let mut y9: i32 = 0;
        let mut x10: i32 = 0;
        let mut y10: i32 = 0;
        let mut x11: i32 = 0;
        let mut y11: i32 = 0;
        let mut x12: i32 = 0;
        let mut y12: i32 = 0;
        let mut x13: i32 = 0;
        let mut y13: i32 = 0;
        profile = data::profileData;
        self.put_f32(
            data::optionArrow,
            if (self.f32(data::optionArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::optionArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::optionArrow) + 0.25f32
            },
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(147);
        self.drawSprite(0, 0, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        self.drawRectangle(0, 256, 0, 480, 272, 0xff000000);
        self.bindTexture(146);
        match self.i32(menu + field::OptionsMenu_step) {
            205 => {
                self.drawOptionControls(1, 2, 1, 1, 1, 1, 0, 0);
            }
            209 => {
                self.drawOptionControls(0, 0, 0, 0, 0, 0, 1, 1);
            }
            201 => {
                self.drawOptionControls(0, 0, 0, 0, 0, 0, 1, 1);
            }
            700 | 801 => {}
            _ => {
                self.drawOptionControls(1, 1, 1, 1, 1, 1, 0, 0);
            }
        }
        self.bindTexture(146);
        self.drawSprite(0, 0, 0, 128, 48, 128, 0, 128, 48, 0xffffffff);
        let mut choice2 = self.i32(menu + field::OptionsMenu_step);
        'cases2: loop {
            match choice2 {
                202 | 203 => {
                    offset = 0;
                    row = self.i32(menu + field::OptionsMenu_selection)
                        - self.i32(menu + field::OptionsMenu_top);
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 0, 128, 32, 0xffffffff);
                    self.drawSprite(
                        144,
                        ((row * 32) + 36) as i16,
                        0,
                        96,
                        24,
                        0,
                        96,
                        96,
                        24,
                        0xffffffff,
                    );
                    i = self.i32(menu + field::OptionsMenu_top);
                    'cycle3: while i < (self.i32(menu + field::OptionsMenu_top) + 6) {
                        match i {
                            0 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    (0 * 24) as u16,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    276,
                                    (offset + 36) as i16,
                                    0,
                                    24,
                                    24,
                                    ((self.i8((profile + field::SaveProfile_options) + 0) as i32)
                                        * 24) as u16,
                                    256,
                                    24,
                                    24,
                                    0xffffffff,
                                );
                            }
                            1 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    (1 * 24) as u16,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    276,
                                    (offset + 36) as i16,
                                    0,
                                    24,
                                    24,
                                    ((self.i8((profile + field::SaveProfile_options) + 1) as i32)
                                        * 24) as u16,
                                    256,
                                    24,
                                    24,
                                    0xffffffff,
                                );
                            }
                            2 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    (2 * 24) as u16,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    276,
                                    (offset + 36) as i16,
                                    0,
                                    24,
                                    24,
                                    ((self.i8((profile + field::SaveProfile_options) + 2) as i32)
                                        * 24) as u16,
                                    256,
                                    24,
                                    24,
                                    0xffffffff,
                                );
                            }
                            3 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    (3 * 24) as u16,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    276,
                                    (offset + 36) as i16,
                                    0,
                                    24,
                                    24,
                                    ((self.i8((profile + field::SaveProfile_options) + 3) as i32)
                                        * 24) as u16,
                                    256,
                                    24,
                                    24,
                                    0xffffffff,
                                );
                            }
                            4 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    (4 * 24) as u16,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    276,
                                    (offset + 36) as i16,
                                    0,
                                    24,
                                    24,
                                    ((self.i8((profile + field::SaveProfile_options) + 4) as i32)
                                        * 24) as u16,
                                    256,
                                    24,
                                    24,
                                    0xffffffff,
                                );
                            }
                            5 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    (5 * 24) as u16,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    276,
                                    (offset + 36) as i16,
                                    0,
                                    24,
                                    24,
                                    ((self.i8((profile + field::SaveProfile_options) + 5) as i32)
                                        * 24) as u16,
                                    256,
                                    24,
                                    24,
                                    0xffffffff,
                                );
                            }
                            6 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    144,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    (((self.i8((profile + field::SaveProfile_options) + 6) as i32)
                                        * 80)
                                        + 256) as i16,
                                    (offset + 36) as i16,
                                    0,
                                    64,
                                    24,
                                    64,
                                    64,
                                    64,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    256,
                                    (offset + 36) as i16,
                                    0,
                                    64,
                                    24,
                                    256,
                                    344,
                                    64,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    336,
                                    (offset + 36) as i16,
                                    0,
                                    64,
                                    24,
                                    256,
                                    320,
                                    64,
                                    24,
                                    0xffffffff,
                                );
                            }
                            7 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    168,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    (((self.i8((profile + field::SaveProfile_options) + 7) as i32)
                                        * 80)
                                        + 256) as i16,
                                    (offset + 36) as i16,
                                    0,
                                    64,
                                    24,
                                    64,
                                    64,
                                    64,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    256,
                                    (offset + 36) as i16,
                                    0,
                                    64,
                                    24,
                                    256,
                                    368,
                                    64,
                                    24,
                                    0xffffffff,
                                );
                                self.drawSprite(
                                    336,
                                    (offset + 36) as i16,
                                    0,
                                    64,
                                    24,
                                    256,
                                    392,
                                    64,
                                    24,
                                    0xffffffff,
                                );
                            }
                            8 => {
                                self.drawSprite(
                                    144,
                                    (offset + 36) as i16,
                                    0,
                                    96,
                                    24,
                                    384,
                                    216,
                                    96,
                                    24,
                                    0xffffffff,
                                );
                            }
                            _ => {}
                        }
                        offset = offset + 32;
                        i = i.wrapping_add(1);
                    }
                    if self.i32(menu + field::OptionsMenu_step) == 203 {
                        if self.i32(menu + field::OptionsMenu_selection) < 6 {
                            self.drawSprite(
                                (256.0f32 - self.f32(data::optionArrow)) as i16,
                                ((row * 32) + 32) as i16,
                                0,
                                16,
                                32,
                                96,
                                32,
                                16,
                                32,
                                0xffffffff,
                            );
                            self.drawSprite(
                                (304.0f32 + self.f32(data::optionArrow)) as i16,
                                ((row * 32) + 32) as i16,
                                0,
                                16,
                                32,
                                112,
                                32,
                                16,
                                32,
                                0xffffffff,
                            );
                        } else {
                            self.drawSprite(
                                (232.0f32 - self.f32(data::optionArrow)) as i16,
                                ((row * 32) + 32) as i16,
                                0,
                                16,
                                32,
                                96,
                                32,
                                16,
                                32,
                                0xffffffff,
                            );
                            self.drawSprite(
                                (408.0f32 + self.f32(data::optionArrow)) as i16,
                                ((row * 32) + 32) as i16,
                                0,
                                16,
                                32,
                                112,
                                32,
                                16,
                                32,
                                0xffffffff,
                            );
                            y2 = (row * 32) + 12;
                            x2 = ((self.i8((profile + field::SaveProfile_options)
                                + self.i32(menu + field::OptionsMenu_selection) * 1)
                                as i32)
                                * 80)
                                + 316;
                            x2 = x2
                                + self.i32(
                                    data::optionCursorX
                                        + self.i32(menu + field::OptionsMenu_pulse) * 4,
                                );
                            y2 = y2
                                + self.i32(
                                    data::optionCursorY
                                        + self.i32(menu + field::OptionsMenu_pulse) * 4,
                                );
                            self.bindTexture(146);
                            self.drawSprite(
                                x2 as i16, y2 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                            );
                            if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                                self.put_i32(
                                    menu + field::OptionsMenu_pulse,
                                    self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                                );
                            }
                        }
                    } else {
                        self.drawSprite(
                            156,
                            (16.0f32 - self.f32(data::optionArrow)) as i16,
                            0,
                            32,
                            16,
                            64,
                            32,
                            32,
                            16,
                            0xffffffff,
                        );
                        self.drawSprite(
                            156,
                            (224.0f32 + self.f32(data::optionArrow)) as i16,
                            0,
                            32,
                            16,
                            64,
                            48,
                            32,
                            16,
                            0xffffffff,
                        );
                        y3 = (row * 32) + 12;
                        x3 = 216;
                        x3 = x3
                            + self.i32(
                                data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse) * 4,
                            );
                        y3 = y3
                            + self.i32(
                                data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse) * 4,
                            );
                        self.bindTexture(146);
                        self.drawSprite(
                            x3 as i16, y3 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                        );
                        if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                            self.put_i32(
                                menu + field::OptionsMenu_pulse,
                                self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                            );
                        }
                    }
                    break 'cases2;
                    choice2 = 204;
                    continue 'cases2;
                }
                204 => {
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 32, 128, 32, 0xffffffff);
                    self.drawSprite(
                        128,
                        ((self.i32(menu + field::OptionsMenu_selection) * 48) + 100) as i16,
                        0,
                        96,
                        24,
                        0,
                        96,
                        96,
                        24,
                        0xffffffff,
                    );
                    self.drawSprite(128, 100, 0, 96, 24, 384, 240, 96, 24, 0xffffffff);
                    self.drawSprite(128, 148, 0, 96, 24, 384, 264, 96, 24, 0xffffffff);
                    self.drawSprite(
                        152,
                        (76.0f32 - self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        32,
                        32,
                        16,
                        0xffffffff,
                    );
                    self.drawSprite(
                        152,
                        (180.0f32 + self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        48,
                        32,
                        16,
                        0xffffffff,
                    );
                    y4 = (self.i32(menu + field::OptionsMenu_selection) * 48) + 76;
                    x4 = 200;
                    x4 = x4
                        + self.i32(
                            data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    y4 = y4
                        + self.i32(
                            data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    self.bindTexture(146);
                    self.drawSprite(x4 as i16, y4 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff);
                    if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_pulse,
                            self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                        );
                    }
                    self.drawSprite(
                        (312 - ((self.i8(profile + field::SaveProfile_mode) as i32) * 48)) as i16,
                        96,
                        0,
                        32,
                        32,
                        96,
                        96,
                        32,
                        32,
                        0xffffffff,
                    );
                    self.drawSprite(
                        (312 - ((self.i8(profile + field::SaveProfile_bloodEffects) as i32) * 48))
                            as i16,
                        144,
                        0,
                        32,
                        32,
                        96,
                        96,
                        32,
                        32,
                        0xffffffff,
                    );
                    self.drawSprite(248, 100, 0, 64, 24, 256, 464, 64, 24, 0xffffffff);
                    self.drawSprite(296, 100, 0, 64, 24, 256, 488, 64, 24, 0xffffffff);
                    self.drawSprite(248, 148, 0, 64, 24, 256, 464, 64, 24, 0xffffffff);
                    self.drawSprite(296, 148, 0, 64, 24, 256, 488, 64, 24, 0xffffffff);
                    if self.i32(menu + field::OptionsMenu_selection) == 0 {
                        self.drawSprite(
                            (240.0f32 - self.f32(data::optionArrow)) as i16,
                            96,
                            0,
                            16,
                            32,
                            96,
                            32,
                            16,
                            32,
                            0xffffffff,
                        );
                        self.drawSprite(
                            (352.0f32 + self.f32(data::optionArrow)) as i16,
                            96,
                            0,
                            16,
                            32,
                            112,
                            32,
                            16,
                            32,
                            0xffffffff,
                        );
                        y5 = 76;
                        x5 = 336 - ((self.i8(profile + field::SaveProfile_mode) as i32) * 48);
                        x5 = x5
                            + self.i32(
                                data::optionCursorX
                                    + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                            );
                        y5 = y5
                            + self.i32(
                                data::optionCursorY
                                    + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                            );
                        self.bindTexture(146);
                        self.drawSprite(
                            x5 as i16, y5 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                        );
                        if self.i32(menu + field::OptionsMenu_pulse2) != 0 {
                            self.put_i32(
                                menu + field::OptionsMenu_pulse2,
                                self.i32(menu + field::OptionsMenu_pulse2).wrapping_sub(1),
                            );
                        }
                    } else {
                        self.drawSprite(
                            (240.0f32 - self.f32(data::optionArrow)) as i16,
                            144,
                            0,
                            16,
                            32,
                            96,
                            32,
                            16,
                            32,
                            0xffffffff,
                        );
                        self.drawSprite(
                            (352.0f32 + self.f32(data::optionArrow)) as i16,
                            144,
                            0,
                            16,
                            32,
                            112,
                            32,
                            16,
                            32,
                            0xffffffff,
                        );
                        y6 = 124;
                        x6 = 336
                            - ((self.i8(profile + field::SaveProfile_bloodEffects) as i32) * 48);
                        x6 = x6
                            + self.i32(
                                data::optionCursorX
                                    + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                            );
                        y6 = y6
                            + self.i32(
                                data::optionCursorY
                                    + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                            );
                        self.bindTexture(146);
                        self.drawSprite(
                            x6 as i16, y6 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                        );
                        if self.i32(menu + field::OptionsMenu_pulse2) != 0 {
                            self.put_i32(
                                menu + field::OptionsMenu_pulse2,
                                self.i32(menu + field::OptionsMenu_pulse2).wrapping_sub(1),
                            );
                        }
                    }
                    break 'cases2;
                }
                205 => {
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 64, 128, 32, 0xffffffff);
                    self.drawSprite(
                        112,
                        ((self.i32(menu + field::OptionsMenu_selection) * 40) + 84) as i16,
                        0,
                        96,
                        24,
                        0,
                        96,
                        96,
                        24,
                        0xffffffff,
                    );
                    self.drawSprite(112, 84, 0, 96, 24, 384, 288, 96, 24, 0xffffffff);
                    self.drawSprite(112, 124, 0, 96, 24, 384, 312, 96, 24, 0xffffffff);
                    self.drawSprite(112, 164, 0, 96, 24, 384, 216, 96, 24, 0xffffffff);
                    self.drawSprite(224, 92, 0, 240, 16, 0, 296, 240, 16, 0xffffffff);
                    self.drawSprite(224, 132, 0, 240, 16, 0, 296, 240, 16, 0xffffffff);
                    self.drawSprite(
                        124,
                        (64.0f32 - self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        32,
                        32,
                        16,
                        0xffffffff,
                    );
                    self.drawSprite(
                        124,
                        (192.0f32 + self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        48,
                        32,
                        16,
                        0xffffffff,
                    );
                    if self.i32(menu + field::OptionsMenu_selection) != 2 {
                        self.drawSprite(
                            (216.0f32 - self.f32(data::optionArrow)) as i16,
                            ((self.i32(menu + field::OptionsMenu_selection) * 40) + 80) as i16,
                            0,
                            16,
                            32,
                            96,
                            32,
                            16,
                            32,
                            0xffffffff,
                        );
                        self.drawSprite(
                            (456.0f32 + self.f32(data::optionArrow)) as i16,
                            ((self.i32(menu + field::OptionsMenu_selection) * 40) + 80) as i16,
                            0,
                            16,
                            32,
                            112,
                            32,
                            16,
                            32,
                            0xffffffff,
                        );
                    }
                    y7 = (self.i32(menu + field::OptionsMenu_selection) * 40) + 60;
                    x7 = 192;
                    x7 = x7
                        + self.i32(
                            data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    y7 = y7
                        + self.i32(
                            data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    self.bindTexture(146);
                    self.drawSprite(x7 as i16, y7 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff);
                    if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_pulse,
                            self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                        );
                    }
                    y8 = 60;
                    x8 = (self.i32(profile + field::SaveProfile_musicVolume) * 10) + 236;
                    x8 = x8
                        + self.i32(
                            data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                        );
                    y8 = y8
                        + self.i32(
                            data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                        );
                    self.bindTexture(146);
                    self.drawSprite(x8 as i16, y8 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff);
                    if self.i32(menu + field::OptionsMenu_pulse2) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_pulse2,
                            self.i32(menu + field::OptionsMenu_pulse2).wrapping_sub(1),
                        );
                    }
                    y9 = 100;
                    x9 = (self.i32(profile + field::SaveProfile_soundVolume) * 10) + 236;
                    x9 = x9
                        + self.i32(
                            data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse3) * 4,
                        );
                    y9 = y9
                        + self.i32(
                            data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse3) * 4,
                        );
                    self.bindTexture(146);
                    self.drawSprite(x9 as i16, y9 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff);
                    if self.i32(menu + field::OptionsMenu_pulse3) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_pulse3,
                            self.i32(menu + field::OptionsMenu_pulse3).wrapping_sub(1),
                        );
                    }
                    break 'cases2;
                }
                206 => {
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 96, 128, 32, 0xffffffff);
                    self.drawOptionBanner();
                    self.drawSprite(
                        112,
                        80,
                        0,
                        256,
                        24,
                        0,
                        (((self.i8(profile + field::SaveProfile_difficulty) as i32) * 24) + 384)
                            as u16,
                        256,
                        24,
                        0xff000000,
                    );
                    self.bindTexture(156);
                    if (self.i8(profile + field::SaveProfile_difficulty) as i32) == 0 {
                        self.drawSprite(176, 108, 0, 128, 128, 0, 0, 128, 128, 0xffffffff);
                        self.drawSprite(256, 188, 0, 64, 48, 128, 128, 64, 48, 0xffffffff);
                    } else if (self.i8(profile + field::SaveProfile_difficulty) as i32) == 1 {
                        self.drawSprite(176, 108, 0, 128, 128, 128, 0, 128, 128, 0xffffffff);
                        self.drawSprite(256, 188, 0, 64, 48, 192, 128, 64, 48, 0xffffffff);
                    } else {
                        self.drawSprite(176, 108, 0, 128, 128, 0, 128, 128, 128, 0xffffffff);
                        self.drawSprite(256, 188, 0, 64, 48, 128, 176, 64, 48, 0xffffffff);
                    }
                    self.bindTexture(146);
                    self.drawSprite(
                        (152.0f32 - self.f32(data::optionArrow)) as i16,
                        156,
                        0,
                        16,
                        32,
                        96,
                        32,
                        16,
                        32,
                        0xffffffff,
                    );
                    self.drawSprite(
                        (312.0f32 + self.f32(data::optionArrow)) as i16,
                        156,
                        0,
                        16,
                        32,
                        112,
                        32,
                        16,
                        32,
                        0xffffffff,
                    );
                    break 'cases2;
                }
                207 => {
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 128, 128, 32, 0xffffffff);
                    self.drawOptionBanner();
                    self.setFontSize(16, 16);
                    self.setFontColor(255, 0, 0, 0);
                    self.drawCenteredText(
                        240.0f32,
                        92.0f32,
                        profile + field::SaveProfile_name,
                        self.u16(profile + field::SaveProfile_nameLength) as i32,
                        0,
                        0,
                    );
                    self.resetFont();
                    self.bindTexture(146);
                    self.drawSprite(192, 132, 0, 96, 96, 160, 48, 48, 48, 0xffffffff);
                    self.drawSprite(
                        208,
                        ((self.i32(menu + field::OptionsMenu_selection) * 32) + 152) as i16,
                        0,
                        64,
                        24,
                        64,
                        64,
                        64,
                        24,
                        0xffffffff,
                    );
                    self.drawSprite(208, 152, 0, 64, 24, 192, 176, 64, 24, 0xffffffff);
                    self.drawSprite(208, 184, 0, 64, 24, 192, 200, 64, 24, 0xffffffff);
                    self.drawSprite(
                        224,
                        (136.0f32 - self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        32,
                        32,
                        16,
                        0xffffffff,
                    );
                    self.drawSprite(
                        224,
                        (208.0f32 + self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        48,
                        32,
                        16,
                        0xffffffff,
                    );
                    y10 = (self.i32(menu + field::OptionsMenu_selection) * 32) + 128;
                    x10 = 272;
                    x10 = x10
                        + self.i32(
                            data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    y10 = y10
                        + self.i32(
                            data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    self.bindTexture(146);
                    self.drawSprite(
                        x10 as i16, y10 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                    );
                    if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_pulse,
                            self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                        );
                    }
                    break 'cases2;
                }
                208 | 700 => {
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 192, 128, 32, 0xffffffff);
                    self.drawSprite(
                        128,
                        ((self.i32(menu + field::OptionsMenu_selection) * 32) + 76) as i16,
                        0,
                        96,
                        24,
                        0,
                        96,
                        96,
                        24,
                        0xffffffff,
                    );
                    self.drawSprite(
                        (312 - ((self.i8(profile + field::SaveProfile_autoSave) as i32) * 48))
                            as i16,
                        168,
                        0,
                        32,
                        32,
                        96,
                        96,
                        32,
                        32,
                        0xffffffff,
                    );
                    self.drawSprite(128, 76, 0, 96, 24, 384, 336, 96, 24, 0xffffffff);
                    self.drawSprite(128, 108, 0, 96, 24, 384, 360, 96, 24, 0xffffffff);
                    self.drawSprite(128, 140, 0, 96, 24, 384, 384, 96, 24, 0xffffffff);
                    self.drawSprite(128, 172, 0, 96, 24, 384, 408, 96, 24, 0xffffffff);
                    self.drawSprite(248, 172, 0, 64, 24, 256, 464, 64, 24, 0xffffffff);
                    self.drawSprite(296, 172, 0, 64, 24, 256, 488, 64, 24, 0xffffffff);
                    if self.i32(menu + field::OptionsMenu_step) == 208 {
                        self.drawSprite(
                            144,
                            (56.0f32 - self.f32(data::optionArrow)) as i16,
                            0,
                            32,
                            16,
                            64,
                            32,
                            32,
                            16,
                            0xffffffff,
                        );
                        self.drawSprite(
                            144,
                            (200.0f32 + self.f32(data::optionArrow)) as i16,
                            0,
                            32,
                            16,
                            64,
                            48,
                            32,
                            16,
                            0xffffffff,
                        );
                        if self.i32(menu + field::OptionsMenu_selection) == 3 {
                            self.drawSprite(
                                (240.0f32 - self.f32(data::optionArrow)) as i16,
                                168,
                                0,
                                16,
                                32,
                                96,
                                32,
                                16,
                                32,
                                0xffffffff,
                            );
                            self.drawSprite(
                                (352.0f32 + self.f32(data::optionArrow)) as i16,
                                168,
                                0,
                                16,
                                32,
                                112,
                                32,
                                16,
                                32,
                                0xffffffff,
                            );
                        }
                        y11 = (self.i32(menu + field::OptionsMenu_selection) * 32) + 52;
                        x11 = 204;
                        x11 = x11
                            + self.i32(
                                data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse) * 4,
                            );
                        y11 = y11
                            + self.i32(
                                data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse) * 4,
                            );
                        self.bindTexture(146);
                        self.drawSprite(
                            x11 as i16, y11 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                        );
                        if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                            self.put_i32(
                                menu + field::OptionsMenu_pulse,
                                self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                            );
                        }
                        y12 = 148;
                        x12 = 336 - ((self.i8(profile + field::SaveProfile_autoSave) as i32) * 48);
                        x12 = x12
                            + self.i32(
                                data::optionCursorX
                                    + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                            );
                        y12 = y12
                            + self.i32(
                                data::optionCursorY
                                    + self.i32(menu + field::OptionsMenu_pulse2) * 4,
                            );
                        self.bindTexture(146);
                        self.drawSprite(
                            x12 as i16, y12 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                        );
                        if self.i32(menu + field::OptionsMenu_pulse2) != 0 {
                            self.put_i32(
                                menu + field::OptionsMenu_pulse2,
                                self.i32(menu + field::OptionsMenu_pulse2).wrapping_sub(1),
                            );
                        }
                    }
                    break 'cases2;
                }
                209 => {
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 192, 128, 32, 0xffffffff);
                    self.bindTexture(148);
                    self.drawSprite(0, 72, 0, 480, 128, 0, 0, 480, 128, 0xffffffff);
                    break 'cases2;
                }
                210 => {
                    self.bindTexture(146);
                    self.drawSprite(4, 32, 0, 128, 32, 0, 160, 128, 32, 0xffffffff);
                    self.drawSprite(4, 32, 0, 128, 32, 256, 224, 128, 32, 0xffffffff);
                    self.drawOptionBanner();
                    self.drawSprite(112, 72, 0, 256, 40, 0, 464, 256, 40, 0xff000000);
                    self.drawSprite(192, 132, 0, 96, 96, 160, 48, 48, 48, 0xffffffff);
                    self.drawSprite(
                        208,
                        ((self.i32(menu + field::OptionsMenu_selection) * 32) + 152) as i16,
                        0,
                        64,
                        24,
                        64,
                        64,
                        64,
                        24,
                        0xffffffff,
                    );
                    self.drawSprite(208, 152, 0, 64, 24, 192, 128, 64, 24, 0xffffffff);
                    self.drawSprite(208, 184, 0, 64, 24, 192, 152, 64, 24, 0xffffffff);
                    self.drawSprite(
                        224,
                        (136.0f32 - self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        32,
                        32,
                        16,
                        0xffffffff,
                    );
                    self.drawSprite(
                        224,
                        (208.0f32 + self.f32(data::optionArrow)) as i16,
                        0,
                        32,
                        16,
                        64,
                        48,
                        32,
                        16,
                        0xffffffff,
                    );
                    y13 = (self.i32(menu + field::OptionsMenu_selection) * 32) + 128;
                    x13 = 272;
                    x13 = x13
                        + self.i32(
                            data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    y13 = y13
                        + self.i32(
                            data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                    self.bindTexture(146);
                    self.drawSprite(
                        x13 as i16, y13 as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff,
                    );
                    if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                        self.put_i32(
                            menu + field::OptionsMenu_pulse,
                            self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                        );
                    }
                    break 'cases2;
                }
                201 => {
                    self.bindTexture(self.i32(menu + field::OptionsMenu_page) + 149);
                    self.drawSprite(
                        0,
                        40,
                        0,
                        480,
                        192,
                        0,
                        self.i32(menu + field::OptionsMenu_scroll) as u16,
                        480,
                        192,
                        0xffffffff,
                    );
                    break 'cases2;
                }
                _ => {
                    self.memset(categoryY, 0, 28);
                    self.put_i32(categoryY + 0, 40);
                    self.put_i32(categoryY + 4, 64);
                    self.put_i32(categoryY + 8, 88);
                    self.put_i32(categoryY + 12, 112);
                    self.put_i32(categoryY + 16, 136);
                    self.put_i32(categoryY + 20, 160);
                    self.put_i32(categoryY + 24, 192);
                    self.bindTexture(146);
                    self.drawSprite(
                        176,
                        self.i32(categoryY + self.i32(menu + field::OptionsMenu_category) * 4)
                            as i16,
                        0,
                        128,
                        32,
                        0,
                        128,
                        128,
                        32,
                        0xffffffff,
                    );
                    self.drawSprite(176, 40, 0, 128, 32, 256, 0, 128, 32, 0xffffffff);
                    self.drawSprite(176, 64, 0, 128, 32, 256, 32, 128, 32, 0xffffffff);
                    self.drawSprite(176, 88, 0, 128, 32, 256, 64, 128, 32, 0xffffffff);
                    self.drawSprite(176, 112, 0, 128, 32, 256, 96, 128, 32, 0xffffffff);
                    self.drawSprite(176, 136, 0, 128, 32, 256, 128, 128, 32, 0xffffffff);
                    self.drawSprite(176, 160, 0, 128, 32, 256, 192, 128, 32, 0xffffffff);
                    self.drawSprite(176, 192, 0, 128, 32, 256, 224, 128, 32, 0xffffffff);
                    if self.i32(menu + field::OptionsMenu_step) != 801 {
                        self.drawSprite(
                            224,
                            (28.0f32 - self.f32(data::optionArrow)) as i16,
                            0,
                            32,
                            16,
                            64,
                            32,
                            32,
                            16,
                            0xffffffff,
                        );
                        self.drawSprite(
                            224,
                            (220.0f32 + self.f32(data::optionArrow)) as i16,
                            0,
                            32,
                            16,
                            64,
                            48,
                            32,
                            16,
                            0xffffffff,
                        );
                        y = self.i32(categoryY + self.i32(menu + field::OptionsMenu_category) * 4)
                            - 20;
                        x = 280;
                        x = x + self.i32(
                            data::optionCursorX + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                        y = y + self.i32(
                            data::optionCursorY + self.i32(menu + field::OptionsMenu_pulse) * 4,
                        );
                        self.bindTexture(146);
                        self.drawSprite(x as i16, y as i16, 0, 32, 48, 128, 48, 32, 48, 0xffffffff);
                        if self.i32(menu + field::OptionsMenu_pulse) != 0 {
                            self.put_i32(
                                menu + field::OptionsMenu_pulse,
                                self.i32(menu + field::OptionsMenu_pulse).wrapping_sub(1),
                            );
                        }
                    }
                    break 'cases2;
                    choice2 = 202;
                    continue 'cases2;
                }
            }
            break;
        }
    }
    pub(crate) fn drawOptionControls(
        &self,
        confirm: i32,
        confirmText: i32,
        back: i32,
        backText: i32,
        reset: i32,
        resetText: i32,
        single: i32,
        singleText: i32,
    ) {
        if confirm == 1 {
            self.drawSprite(64, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
        }
        if confirmText == 1 {
            self.drawSprite(96, 248, 0, 64, 16, 128, 128, 64, 16, 0xffffffff);
        }
        if confirmText == 2 {
            self.drawSprite(96, 248, 0, 64, 16, 128, 144, 64, 16, 0xffffffff);
        }
        if back == 1 {
            self.drawSprite(192, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
        }
        if backText == 1 {
            self.drawSprite(224, 248, 0, 64, 16, 128, 160, 64, 16, 0xffffffff);
        }
        if reset == 1 {
            self.drawSprite(320, 240, 0, 32, 32, 64, 0, 32, 32, 0xffffffff);
        }
        if resetText == 1 {
            self.drawSprite(352, 248, 0, 64, 16, 128, 176, 64, 16, 0xffffffff);
        }
        if single == 1 {
            self.drawSprite(192, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
        }
        if singleText == 1 {
            self.drawSprite(224, 248, 0, 64, 16, 128, 144, 64, 16, 0xffffffff);
        }
    }
}
