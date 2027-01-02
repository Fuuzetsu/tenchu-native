use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawItemCursor(&self, menu: i32) {
        let mut c: i32 = 0;
        let mut s: i32 = 0;
        let vertices: i32 = self.spriteVertices();
        let x: i32 = (self.i16(
            (data::itemCursorX + self.i32(menu + field::ItemSelection_row) * 12)
                + self.i32(menu + field::ItemSelection_column) * 2,
        ) as i32)
            + 24;
        let y: i32 = (self.i16(
            (data::itemCursorY + self.i32(menu + field::ItemSelection_row) * 12)
                + self.i32(menu + field::ItemSelection_column) * 2,
        ) as i32)
            + 24;
        self.put_f32(
            menu + field::ItemSelection_angle,
            self.wrapAngle(
                (-8.0f32 * 0.01745329238474369f32) + self.f32(menu + field::ItemSelection_angle),
            ),
        );
        c = (24.0f32 * self.f32(menu + field::ItemSelection_angle).cos()) as i32;
        s = (24.0f32 * self.f32(menu + field::ItemSelection_angle).sin()) as i32;
        self.put_u16((vertices + 0) + field::SpriteVertex_u, 128);
        self.put_u16((vertices + 0) + field::SpriteVertex_v, 160);
        self.put_u32((vertices + 0) + field::SpriteVertex_color, 0xffffffff);
        self.put_i16((vertices + 0) + field::SpriteVertex_x, (x - s) as i16);
        self.put_i16((vertices + 0) + field::SpriteVertex_y, (y + c) as i16);
        self.put_i16((vertices + 0) + field::SpriteVertex_z, 0);
        self.put_u16((vertices + 16) + field::SpriteVertex_u, 176);
        self.put_u16((vertices + 16) + field::SpriteVertex_v, 160);
        self.put_u32((vertices + 16) + field::SpriteVertex_color, 0xffffffff);
        self.put_i16((vertices + 16) + field::SpriteVertex_x, (x + c) as i16);
        self.put_i16((vertices + 16) + field::SpriteVertex_y, (y + s) as i16);
        self.put_i16((vertices + 16) + field::SpriteVertex_z, 0);
        self.put_u16((vertices + 32) + field::SpriteVertex_u, 128);
        self.put_u16((vertices + 32) + field::SpriteVertex_v, 208);
        self.put_u32((vertices + 32) + field::SpriteVertex_color, 0xffffffff);
        self.put_i16((vertices + 32) + field::SpriteVertex_x, (x - c) as i16);
        self.put_i16((vertices + 32) + field::SpriteVertex_y, (y - s) as i16);
        self.put_i16((vertices + 32) + field::SpriteVertex_z, 0);
        self.put_u16((vertices + 48) + field::SpriteVertex_u, 176);
        self.put_u16((vertices + 48) + field::SpriteVertex_v, 208);
        self.put_u32((vertices + 48) + field::SpriteVertex_color, 0xffffffff);
        self.put_i16((vertices + 48) + field::SpriteVertex_x, (x + s) as i16);
        self.put_i16((vertices + 48) + field::SpriteVertex_y, (y - c) as i16);
        self.put_i16((vertices + 48) + field::SpriteVertex_z, 0);
        self.bindTexture(141);
        self.setBlendMode(1);
        self.drawSpriteQuad();
    }
    pub(crate) fn item_selection_draw_randomRange(&self, scale: f32) -> f32 {
        let value: f32 = (1.0f32 / 2147483648.0f32) * (self.rand() as f32);
        value * scale
    }
    pub(crate) fn drawItemSelection(&self, work: i32) {
        let mut item: i32 = 0;
        let mut column: i32 = 0;
        let mut row: i32 = 0;
        let mut interval: i32 = 0;
        let mut visible: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let menu: i32 = work;
        self.setDepthMode(0, 0);
        if (self.u32(data::missionRules) & 4) != 0 {
            self.drawSpriteList(data::networkItemBackdrop, 0, 10, 0);
        } else {
            self.drawSpriteList(data::itemBackdrop, 0, 10, 0);
        }
        self.drawStockCount(
            440,
            39,
            self.i32(menu + field::ItemSelection_limit)
                - self.i32(menu + field::ItemSelection_total),
        );
        self.put_i32(
            menu + field::ItemSelection_flashTimer,
            self.i32(menu + field::ItemSelection_flashTimer)
                .wrapping_sub(1),
        );
        if self.i32(menu + field::ItemSelection_flashTimer) <= 0 {
            self.put_i32(
                menu + field::ItemSelection_flashTimer,
                (self.item_selection_draw_randomRange(12.0f32) + 4.0f32) as i32,
            );
            self.put_i32(
                menu + field::ItemSelection_flashStrength,
                (self.item_selection_draw_randomRange(64.0f32) + 32.0f32) as i32,
            );
        }
        self.drawTintedSprite(
            data::itemFlash,
            96,
            32,
            (((255
                - (self.i32(menu + field::ItemSelection_flashStrength)
                    / self.i32(menu + field::ItemSelection_flashTimer))) as i32)
                .wrapping_shl(24)
                | 0xffffff) as u32,
            0,
        );
        self.drawSpriteUV(
            data::itemHeading,
            0,
            (((if self.i32(menu + field::ItemSelection_variant) < 2 {
                self.i32(menu + field::ItemSelection_variant)
            } else {
                2
            }) * 48) as u16) as u32,
            0,
        );
        self.drawSpriteList(data::itemPortrait, 0, 1, 0);
        item = self.i16(
            ((data::itemGrid + self.i32(menu + field::ItemSelection_variant) * 36)
                + self.i32(menu + field::ItemSelection_row) * 12)
                + self.i32(menu + field::ItemSelection_column) * 2,
        ) as i32;
        if !(self.i32((menu + field::ItemSelection_locked) + item * 4) != 0) {
            self.drawSpriteUV(
                data::itemNameLabel,
                (((item / 8) * 84) as u16) as u32,
                (((item % 8) * 32) as u16) as u32,
                0,
            );
        }
        if self.i32(menu + field::ItemSelection_messageTimer) != 0 {
            interval = 8;
            self.put_i32(
                menu + field::ItemSelection_messageTimer,
                self.i32(menu + field::ItemSelection_messageTimer)
                    .wrapping_sub(1),
            );
            if self.i32(menu + field::ItemSelection_messageTimer) > (120 - interval) {
                visible = 0;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 2)) {
                visible = 1;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 3)) {
                visible = 0;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 4)) {
                visible = 1;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 5)) {
                visible = 0;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 6)) {
                visible = 1;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 7)) {
                visible = 0;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 8)) {
                visible = 1;
            } else if self.i32(menu + field::ItemSelection_messageTimer) > (120 - (interval * 9)) {
                visible = 0;
            } else {
                visible = 1
            }
            if visible != 0 {
                self.drawSpriteUV(
                    data::itemDescription,
                    256,
                    (((self.i32(menu + field::ItemSelection_message) + 6) * 32) as u16) as u32,
                    0,
                );
            }
        } else if !(self.i32((menu + field::ItemSelection_locked) + item * 4) != 0) {
            self.drawSpriteUV(
                data::itemDescription,
                (((item / 16) * 256) as u16) as u32,
                (((item % 16) * 32) as u16) as u32,
                0,
            );
        } else {
            self.drawSpriteUV(data::itemDescription, 256, 192, 0);
        }
        self.drawItemCursor(menu);
        self.put_i32(
            menu + field::ItemSelection_newAlpha,
            (if (255.0f32 * self.f32(menu + field::ItemSelection_newAngle).sin()) < 0.0f32 {
                -(255.0f32 * self.f32(menu + field::ItemSelection_newAngle).sin())
            } else {
                255.0f32 * self.f32(menu + field::ItemSelection_newAngle).sin()
            }) as i32,
        );
        self.put_f32(
            menu + field::ItemSelection_newAngle,
            self.wrapAngle(
                (4.0f32 * 0.01745329238474369f32) + self.f32(menu + field::ItemSelection_newAngle),
            ),
        );
        row = 0;
        'cycle1: while row < 3 {
            column = 0;
            'cycle2: while column < 6 {
                item = self.i16(
                    ((data::itemGrid + self.i32(menu + field::ItemSelection_variant) * 36)
                        + row * 12)
                        + column * 2,
                ) as i32;
                if (item == -1) || (self.i32((menu + field::ItemSelection_locked) + item * 4) == 1)
                {
                    column = column.wrapping_add(1);
                    continue 'cycle2;
                }
                self.drawSpriteList(data::stockIcons + item * 48, 0, 1, 0);
                self.drawStockCount(
                    self.i16((data::stockCountX + row * 12) + column * 2) as i32,
                    self.i16((data::stockCountY + row * 12) + column * 2) as i32,
                    self.i32((menu + field::ItemSelection_stock) + item * 4),
                );
                if self.i32((menu + field::ItemSelection_newItems) + item * 4) != 0 {
                    x = (self.i16((data::itemCursorX + row * 12) + column * 2) as i32) + 20;
                    y = (self.i16((data::itemCursorY + row * 12) + column * 2) as i32) + 4;
                    self.bindTexture(7);
                    self.setBlendMode(2);
                    self.drawSprite(x as i16, y as i16, 0, 16, 16, 32, 0, 32, 32, 0x80ffffff);
                    self.drawSprite(
                        x as i16,
                        y as i16,
                        0,
                        16,
                        16,
                        32,
                        0,
                        32,
                        32,
                        (self
                            .i32(menu + field::ItemSelection_newAlpha)
                            .wrapping_shl(24)
                            | 0xffffff) as u32,
                    );
                }
                column = column.wrapping_add(1);
            }
            row = row.wrapping_add(1);
        }
        self.bindTexture(144);
        self.setBlendMode(1);
        self.drawSprite(440, 212, 0, 24, 24, 0, 160, 24, 24, 0xffffffff);
        column = 1;
        'cycle3: while column < 6 {
            item = self.i32((menu + field::ItemSelection_slots) + column * 4);
            if item == -1 {
                break 'cycle3;
            }
            self.bindTexture(144);
            self.drawSprite(
                (440 - (column * 24)) as i16,
                212,
                0,
                24,
                24,
                self.i16(data::packedItemU + item * 2) as u16,
                self.i16(data::packedItemV + item * 2) as u16,
                24,
                24,
                0xffffffff,
            );
            self.drawStockCount(
                447 - (column * 24),
                230,
                self.i32((menu + field::ItemSelection_counts) + column * 4),
            );
            column = column.wrapping_add(1);
        }
    }
    pub(crate) fn drawStockCount(&self, x: i32, y: i32, number: i32) {
        let tens: i32 = number / 10;
        let units: i32 = number % 10;
        self.setDepthMode(0, 0);
        self.bindTexture(141);
        self.setBlendMode(1);
        if tens != 0 {
            self.drawSprite(
                x as i16,
                y as i16,
                0,
                9,
                12,
                (((tens % 5) * 9) + 160) as u16,
                (((tens / 5) * 12) + 64) as u16,
                9,
                12,
                0xffffffff,
            );
        }
        self.drawSprite(
            (x + 9) as i16,
            y as i16,
            0,
            9,
            12,
            (((units % 5) * 9) + 160) as u16,
            (((units / 5) * 12) + 64) as u16,
            9,
            12,
            0xffffffff,
        );
    }
}
