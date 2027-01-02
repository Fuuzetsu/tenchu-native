use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateItemSetup(&self, menu: i32) -> i32 {
        let locals = self.locals(64);
        let mut counts: i32 = 0;
        let mut vertical: i32 = 0;
        let mut horizontal: i32 = 0;
        let mut item: i32 = 0;
        let first = locals.at(0);
        let last = locals.at(32);
        counts = data::currentStage + field::MissionStage_itemCounts;
        vertical = 0;
        horizontal = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            vertical = vertical.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            vertical = vertical.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            horizontal = horizontal.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            horizontal = horizontal.wrapping_add(1);
        }
        match self.i32(menu + field::ItemSetup_step) {
            0 => {
                if (self.u32(data::buttonsRepeated) & 8192) != 0 {
                    item = self.i8((data::setupItemGrid
                        + self.i32(menu + field::ItemSetup_row) * 5)
                        + self.i32(menu + field::ItemSetup_column) * 1)
                        as i32;
                    if (self.i8(counts + item) as i32) == self.i32(data::stageItemLimits + item * 4)
                    {
                        self.playSound(27, 4095, 4095);
                    } else {
                        self.put_i8(
                            counts + item,
                            (if ((self.i8(counts + item) as i32) + 1) < 0 {
                                0
                            } else if ((self.i8(counts + item) as i32) + 1)
                                > self.i32(data::stageItemLimits + item * 4)
                            {
                                self.i32(data::stageItemLimits + item * 4)
                            } else {
                                (self.i8(counts + item) as i32) + 1
                            }) as i8,
                        );
                        self.playSound(24, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::ItemSetup_step, 0);
                    self.playSound(84, 4095, 4095);
                    return 1;
                } else if (self.u32(data::buttonsRepeated) & 0x8000) != 0 {
                    item = self.i8((data::setupItemGrid
                        + self.i32(menu + field::ItemSetup_row) * 5)
                        + self.i32(menu + field::ItemSetup_column) * 1)
                        as i32;
                    if !(self.i8(counts + item) != 0) {
                        self.playSound(27, 4095, 4095);
                    } else {
                        self.put_i8(
                            counts + item,
                            (if ((self.i8(counts + item) as i32) - 1) < 0 {
                                0
                            } else if ((self.i8(counts + item) as i32) - 1)
                                > self.i32(data::stageItemLimits + item * 4)
                            {
                                self.i32(data::stageItemLimits + item * 4)
                            } else {
                                (self.i8(counts + item) as i32) - 1
                            }) as i8,
                        );
                        self.playSound(23, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 512) != 0 {
                    item = self.i8((data::setupItemGrid
                        + self.i32(menu + field::ItemSetup_row) * 5)
                        + self.i32(menu + field::ItemSetup_column) * 1)
                        as i32;
                    if (self.i8(counts + item) as i32) == self.i32(data::stageItemLimits + item * 4)
                    {
                        self.playSound(27, 4095, 4095);
                    } else {
                        self.put_i8(
                            counts + item,
                            self.i32(data::stageItemLimits + item * 4) as i8,
                        );
                        self.playSound(24, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 256) != 0 {
                    item = self.i8((data::setupItemGrid
                        + self.i32(menu + field::ItemSetup_row) * 5)
                        + self.i32(menu + field::ItemSetup_column) * 1)
                        as i32;
                    if !(self.i8(counts + item) != 0) {
                        self.playSound(27, 4095, 4095);
                    } else {
                        self.put_i8(counts + item, 0);
                        self.playSound(23, 4095, 4095);
                    }
                } else if (self.u32(data::buttonsPressed) & 8) != 0 {
                    self.put_i32(menu + field::ItemSetup_step, 0);
                    self.playSound(22, 4095, 4095);
                    return 3;
                } else if (vertical != 0) || (horizontal != 0) {
                    self.memset(first, 0, 24);
                    self.put_i32(first + 0, 0);
                    self.put_i32(first + 4, 0);
                    self.put_i32(first + 8, 0);
                    self.put_i32(first + 12, 1);
                    self.put_i32(first + 16, 1);
                    self.put_i32(first + 20, 1);
                    self.memset(last, 0, 24);
                    self.put_i32(last + 0, 4);
                    self.put_i32(last + 4, 3);
                    self.put_i32(last + 8, 3);
                    self.put_i32(last + 12, 3);
                    self.put_i32(last + 16, 3);
                    self.put_i32(last + 20, 3);
                    self.put_i32(
                        menu + field::ItemSetup_row,
                        if (self.i32(menu + field::ItemSetup_row) + vertical) < 0 {
                            0
                        } else if (self.i32(menu + field::ItemSetup_row) + vertical) > 5 {
                            5
                        } else {
                            self.i32(menu + field::ItemSetup_row) + vertical
                        },
                    );
                    self.put_i32(
                        menu + field::ItemSetup_column,
                        if (self.i32(menu + field::ItemSetup_column) + horizontal)
                            < self.i32(first + self.i32(menu + field::ItemSetup_row) * 4)
                        {
                            self.i32(first + self.i32(menu + field::ItemSetup_row) * 4)
                        } else if (self.i32(menu + field::ItemSetup_column) + horizontal)
                            > self.i32(last + self.i32(menu + field::ItemSetup_row) * 4)
                        {
                            self.i32(last + self.i32(menu + field::ItemSetup_row) * 4)
                        } else {
                            self.i32(menu + field::ItemSetup_column) + horizontal
                        },
                    );
                    if self.i32(menu + field::ItemSetup_row)
                        < self.i32(menu + field::ItemSetup_firstRow)
                    {
                        self.put_i32(
                            menu + field::ItemSetup_firstRow,
                            self.i32(menu + field::ItemSetup_row),
                        );
                    } else if self.i32(menu + field::ItemSetup_row)
                        > (self.i32(menu + field::ItemSetup_firstRow) + 2)
                    {
                        self.put_i32(
                            menu + field::ItemSetup_firstRow,
                            self.i32(menu + field::ItemSetup_row) - 2,
                        );
                    }
                    self.playSound(21, 4095, 4095);
                }
            }
            _ => {}
        }
        0
    }
    pub(crate) fn drawItemSetup(&self, menu: i32) {
        let mut column: i32 = 0;
        let mut row: i32 = 0;
        let mut item: i32 = 0;
        let mut slot: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut p: i32 = 0;
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        let mut category: i32 = 0;
        let mut value: i32 = 0;
        let mut tens: i32 = 0;
        let mut ones: i32 = 0;
        let mut value2: i32 = 0;
        let mut tens2: i32 = 0;
        let mut ones2: i32 = 0;
        let counts: i32 = data::currentStage + field::MissionStage_itemCounts;
        self.put_f32(
            data::itemSetupArrow,
            if (self.f32(data::itemSetupArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::itemSetupArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::itemSetupArrow) + 0.25f32
            },
        );
        self.setDepthMode(1, 1);
        self.setBlendMode(1);
        p = self.spriteVertices();
        x = (self.i32(menu + field::ItemSetup_column) * 80) + 96;
        y = ((self.i32(menu + field::ItemSetup_row) - self.i32(menu + field::ItemSetup_firstRow))
            * 48)
            + 80;
        self.put_f32(
            menu + field::ItemSetup_angle,
            self.wrapAngle(
                self.f32(menu + field::ItemSetup_angle) + (-8.0f32 * 0.01745329238474369f32),
            ),
        );
        dx = (self.f32(menu + field::ItemSetup_angle).cos() * 34.0f32) as i32;
        dy = (self.f32(menu + field::ItemSetup_angle).sin() * 34.0f32) as i32;
        self.setSpriteVertex(
            p + 0,
            208,
            80,
            0xffffffff,
            (x - dy) as i16,
            (y + dx) as i16,
            0,
        );
        self.setSpriteVertex(
            p + 16,
            256,
            80,
            0xffffffff,
            (x + dx) as i16,
            (y + dy) as i16,
            0,
        );
        self.setSpriteVertex(
            p + 32,
            208,
            128,
            0xffffffff,
            (x - dx) as i16,
            (y - dy) as i16,
            0,
        );
        self.setSpriteVertex(
            p + 48,
            256,
            128,
            0xffffffff,
            (x + dy) as i16,
            (y - dx) as i16,
            0,
        );
        self.bindTexture(78);
        self.drawSpriteQuad();
        slot = 0;
        row = self.i32(menu + field::ItemSetup_firstRow);
        'cycle1: while row < (self.i32(menu + field::ItemSetup_firstRow) + 3) {
            column = 0;
            'cycle2: while column < 5 {
                item = self.i8((data::setupItemGrid + row * 5) + column) as i32;
                if item != -1 {
                    self.bindTexture(78);
                    self.drawSprite(
                        ((column + 1) * 80) as i16,
                        ((slot * 48) + 64) as i16,
                        0,
                        32,
                        32,
                        ((item % 8) * 32) as u16,
                        ((item / 8) * 32) as u16,
                        32,
                        32,
                        0xffffffff,
                    );
                    if item < 5 {
                        category = 0;
                    } else if item < 8 {
                        category = 80;
                    } else if item < 11 {
                        category = 120;
                    } else if item < 14 {
                        category = 160;
                    } else {
                        category = 40
                    }
                    self.drawSprite(
                        ((column * 80) + 104) as i16,
                        ((slot * 48) + 60) as i16,
                        0,
                        40,
                        24,
                        category as u16,
                        104,
                        40,
                        24,
                        0xffffffff,
                    );
                    self.bindTexture(36);
                    self.drawSprite(
                        ((column * 80) + 113) as i16,
                        ((slot * 48) + 81) as i16,
                        0,
                        16,
                        16,
                        64,
                        240,
                        16,
                        16,
                        0xff000000,
                    );
                    self.drawSprite(
                        ((column * 80) + 112) as i16,
                        ((slot * 48) + 80) as i16,
                        0,
                        16,
                        16,
                        64,
                        240,
                        16,
                        16,
                        0xffffffff,
                    );
                    value = self.i8(counts + item) as i32;
                    tens = value / 10;
                    ones = value % 10;
                    self.setDepthMode(0, 0);
                    self.bindTexture(36);
                    self.setBlendMode(1);
                    self.drawSprite(
                        (((column * 80) + 96) + 1) as i16,
                        ((slot * 48) + 81) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * tens)) as u16,
                        240,
                        16,
                        16,
                        0xff000000,
                    );
                    self.drawSprite(
                        (((column * 80) + 96) + 9) as i16,
                        ((slot * 48) + 81) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * ones)) as u16,
                        240,
                        16,
                        16,
                        0xff000000,
                    );
                    self.drawSprite(
                        ((column * 80) + 96) as i16,
                        ((slot * 48) + 80) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * tens)) as u16,
                        240,
                        16,
                        16,
                        0xffffffff,
                    );
                    self.drawSprite(
                        (((column * 80) + 96) + 8) as i16,
                        ((slot * 48) + 80) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * ones)) as u16,
                        240,
                        16,
                        16,
                        0xffffffff,
                    );
                    value2 = self.i32(data::stageItemLimits + item * 4);
                    tens2 = value2 / 10;
                    ones2 = value2 % 10;
                    self.setDepthMode(0, 0);
                    self.bindTexture(36);
                    self.setBlendMode(1);
                    self.drawSprite(
                        (((column * 80) + 120) + 1) as i16,
                        ((slot * 48) + 81) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * tens2)) as u16,
                        240,
                        16,
                        16,
                        0xff000000,
                    );
                    self.drawSprite(
                        (((column * 80) + 120) + 9) as i16,
                        ((slot * 48) + 81) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * ones2)) as u16,
                        240,
                        16,
                        16,
                        0xff000000,
                    );
                    self.drawSprite(
                        ((column * 80) + 120) as i16,
                        ((slot * 48) + 80) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * tens2)) as u16,
                        240,
                        16,
                        16,
                        0xffffffff,
                    );
                    self.drawSprite(
                        (((column * 80) + 120) + 8) as i16,
                        ((slot * 48) + 80) as i16,
                        0,
                        16,
                        16,
                        (96 + (16 * ones2)) as u16,
                        240,
                        16,
                        16,
                        0xffffffff,
                    );
                }
                column = column.wrapping_add(1);
            }
            {
                row = row.wrapping_add(1);
                {
                    let prior_value = slot;
                    slot = prior_value.wrapping_add(1);
                }
            };
        }
        self.bindTexture(36);
        self.drawSprite(
            240,
            (44.0f32 - self.f32(data::itemSetupArrow)) as i16,
            0,
            32,
            16,
            192,
            0,
            32,
            16,
            0xffffffff,
        );
        self.drawSprite(
            240,
            (196.0f32 + self.f32(data::itemSetupArrow)) as i16,
            0,
            32,
            16,
            192,
            16,
            32,
            16,
            0xffffffff,
        );
        self.drawSprite(0, 208, 0, 480, 32, 72, 184, 48, 16, 0xffffffff);
        item = self.i8(
            (data::setupItemGrid + self.i32(menu + field::ItemSetup_row) * 5)
                + self.i32(menu + field::ItemSetup_column) * 1,
        ) as i32;
        self.bindTexture(142);
        self.drawSprite(
            72,
            208,
            0,
            80,
            32,
            ((item / 8) * 84) as u16,
            ((item % 8) * 32) as u16,
            84,
            32,
            0xffffffff,
        );
        self.bindTexture(143);
        self.drawSprite(
            152,
            208,
            0,
            256,
            32,
            ((item / 16) * 256) as u16,
            ((item % 16) * 32) as u16,
            256,
            32,
            0xffffffff,
        );
        if self.i32(menu + field::ItemSetup_step) == 0 {
            self.bindTexture(36);
            self.drawSprite(16, 240, 0, 32, 32, 128, 0, 32, 32, 0xffffffff);
            self.drawSprite(48, 248, 0, 64, 16, 0, 16, 64, 16, 0xffffffff);
            self.drawSprite(112, 240, 0, 32, 32, 160, 0, 32, 32, 0xffffffff);
            self.drawSprite(144, 248, 0, 64, 16, 0, 48, 64, 16, 0xffffffff);
            self.drawSprite(192, 240, 0, 32, 32, 160, 32, 32, 32, 0xffffffff);
            self.drawSprite(224, 248, 0, 64, 16, 0, 144, 64, 16, 0xffffffff);
            self.drawSprite(368, 240, 0, 32, 32, 160, 64, 32, 32, 0xffffffff);
            self.drawSprite(400, 248, 0, 64, 16, 0, 192, 64, 16, 0xffffffff);
        }
    }
}
