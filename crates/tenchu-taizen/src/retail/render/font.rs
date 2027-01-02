use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetFont(&self) {
        self.restoreFontDefaults();
    }
    pub(crate) fn setFontSize(&self, width: i32, height: i32) {
        self.put_i32(data::fontWidth, width);
        self.put_i32(data::fontHeight, height);
    }
    pub(crate) fn setFontColor(&self, alpha: u32, blue: u32, green: u32, red: u32) {
        self.put_u32(
            data::fontColor,
            (red & 255)
                | (((green & 255) as u32).wrapping_shl(8)
                    | (((alpha & 255) as u32).wrapping_shl(24)
                        | ((blue & 255) as u32).wrapping_shl(16))),
        );
    }
    pub(crate) fn textLength(&self, text: i32) -> i32 {
        let mut i: i32 = 0;
        'cycle1: loop {
            if (self.u16(text + i * 2) as i32) == 0xffff {
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        i
    }
    pub(crate) fn drawText(
        &self,
        mut x: f32,
        mut y: f32,
        text: i32,
        count: i32,
        vertical: i32,
        highlight: i32,
    ) -> i32 {
        let mut glyph: i32 = 0;
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        let mut saved: u32 = 0;
        let scaleX: f32 = (self.i32(data::fontWidth) as f32) / 16.0f32;
        let scaleY: f32 = (self.i32(data::fontHeight) as f32) / 16.0f32;
        let mut vertex: i32 = self.spriteVertices();
        let alpha: i32 = self.u32(data::fontColor).wrapping_shr(24) as i32;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            glyph = if (self.u16(text + i * 2) as i32) < 0 {
                0
            } else if (self.u16(text + i * 2) as i32) > (632 - 1) {
                632 - 1
            } else {
                self.u16(text + i * 2) as i32
            };
            if (self.u16(text + i * 2) as i32) == 598 {
                if !(highlight != 0) {
                    i = i.wrapping_add(1);
                    break 'cycle1;
                }
                saved = self.u32(data::fontColor);
                self.put_u32(data::fontColor, 0xff3f3fbf);
            }
            if alpha != 0 {
                self.bindGlyph(self.u16(text + i * 2) as i32);
                if !(vertical != 0) {
                    self.setSpriteVertex(
                        {
                            let prior_value = vertex;
                            vertex = prior_value.wrapping_add(16);
                            prior_value
                        },
                        (16 * ((self.u16(text + i * 2) as i32) % 2)) as u16,
                        0,
                        self.u32(data::fontColor),
                        x as i16,
                        y as i16,
                        0,
                    );
                    self.setSpriteVertex(
                        {
                            let prior_value = vertex;
                            vertex = prior_value.wrapping_add(16);
                            prior_value
                        },
                        ((16 * ((self.u16(text + i * 2) as i32) % 2)) + 16) as u16,
                        16,
                        self.u32(data::fontColor),
                        (x + (self.i32(data::fontWidth) as f32)) as i16,
                        (y + (self.i32(data::fontHeight) as f32)) as i16,
                        0,
                    );
                    self.drawSprites(2);
                    x = x
                        + (self.f32(data::fontScale)
                            * ((self.i32(data::fontWidth) as f32)
                                - (((self.i8(data::glyphTrim + glyph) as i32) as f32) * scaleX)));
                } else {
                    dx = (((self.i8(data::verticalOffsetX + glyph) as i32) as f32) * scaleY) as i32;
                    dy = (((self.i8(data::verticalOffsetY + glyph) as i32) as f32) * scaleY) as i32;
                    if self.i8(data::turnGlyph + glyph) != 0 {
                        if glyph == 32 {
                            self.sceGuColor(self.u32(data::fontColor));
                            self.sceGuSpriteMode(
                                16,
                                16,
                                self.i32(data::fontWidth),
                                self.i32(data::fontHeight),
                            );
                            self.sceGuDrawSprite(
                                (x + (dx as f32)) as i32,
                                (y + (dy as f32)) as i32,
                                0,
                                16 * ((self.u16(text + i * 2) as i32) % 2),
                                0,
                                2,
                                1,
                            );
                        } else {
                            self.setSpriteVertex(
                                {
                                    let prior_value = vertex;
                                    vertex = prior_value.wrapping_add(16);
                                    prior_value
                                },
                                (16 * ((self.u16(text + i * 2) as i32) % 2)) as u16,
                                0,
                                self.u32(data::fontColor),
                                ((self.i32(data::fontWidth) as f32) + (x + (dx as f32))) as i16,
                                (y + (dy as f32)) as i16,
                                0,
                            );
                            self.setSpriteVertex(
                                {
                                    let prior_value = vertex;
                                    vertex = prior_value.wrapping_add(16);
                                    prior_value
                                },
                                ((16 * ((self.u16(text + i * 2) as i32) % 2)) + 16) as u16,
                                16,
                                self.u32(data::fontColor),
                                (x + (dx as f32)) as i16,
                                ((self.i32(data::fontHeight) as f32) + (y + (dy as f32))) as i16,
                                0,
                            );
                            self.drawSprites(2);
                        }
                    } else {
                        self.setSpriteVertex(
                            {
                                let prior_value = vertex;
                                vertex = prior_value.wrapping_add(16);
                                prior_value
                            },
                            (16 * ((self.u16(text + i * 2) as i32) % 2)) as u16,
                            0,
                            self.u32(data::fontColor),
                            (x + (dx as f32)) as i16,
                            (y + (dy as f32)) as i16,
                            0,
                        );
                        self.setSpriteVertex(
                            {
                                let prior_value = vertex;
                                vertex = prior_value.wrapping_add(16);
                                prior_value
                            },
                            ((16 * ((self.u16(text + i * 2) as i32) % 2)) + 16) as u16,
                            16,
                            self.u32(data::fontColor),
                            ((self.i32(data::fontWidth) as f32) + (x + (dx as f32))) as i16,
                            ((self.i32(data::fontHeight) as f32) + (y + (dy as f32))) as i16,
                            0,
                        );
                        self.drawSprites(2);
                    }
                    y = y
                        + (self.f32(data::fontScale)
                            * (((self.i32(data::fontHeight) + dy) as f32)
                                + (((self.i8(data::verticalSpacing + glyph) as i32) as f32)
                                    * scaleY)));
                }
            }
            if (self.u16(text + i * 2) as i32) == 598 {
                i = i.wrapping_add(1);
                self.put_u32(data::fontColor, saved);
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        i
    }
    pub(crate) fn drawCenteredText(
        &self,
        mut x: f32,
        mut y: f32,
        text: i32,
        count: i32,
        vertical: i32,
        highlight: i32,
    ) -> i32 {
        let mut i: i32 = 0;
        let mut glyph: i32 = 0;
        let mut dy: i32 = 0;
        let mut index: i32 = 0;
        let scaleX: f32 = (self.i32(data::fontWidth) as f32) / 16.0f32;
        let scaleY: f32 = (self.i32(data::fontHeight) as f32) / 16.0f32;
        let mut length: f32 = 0.0f32;
        if !(vertical != 0) {
            i = 0;
            'cycle1: while i < count {
                index = if (self.u16(text + i * 2) as i32) < 0 {
                    0
                } else if (self.u16(text + i * 2) as i32) > (632 - 1) {
                    632 - 1
                } else {
                    self.u16(text + i * 2) as i32
                };
                length = length
                    + (self.f32(data::fontScale)
                        * ((self.i32(data::fontWidth) as f32)
                            - (scaleX * ((self.i8(data::glyphTrim + index) as i32) as f32))));
                i = i.wrapping_add(1);
            }
            x = x - (0.5f32 * length);
            y = y - (0.5f32 * (self.i32(data::fontHeight) as f32));
        } else {
            i = 0;
            'cycle2: while i < count {
                glyph = if (self.u16(text + i * 2) as i32) < 0 {
                    0
                } else if (self.u16(text + i * 2) as i32) > (632 - 1) {
                    632 - 1
                } else {
                    self.u16(text + i * 2) as i32
                };
                dy = (((self.i8(data::verticalOffsetY + glyph) as i32) as f32) * scaleY) as i32;
                length = length
                    + (self.f32(data::fontScale)
                        * (((self.i32(data::fontHeight) + dy) as f32)
                            + (((self.i8(data::verticalSpacing + glyph) as i32) as f32) * scaleY)));
                i = i.wrapping_add(1);
            }
            x = x - (0.5f32 * (self.i32(data::fontWidth) as f32));
            y = y - (0.5f32 * length);
        }
        self.drawText(x, y, text, count, vertical, highlight)
    }
    pub(crate) fn drawCenteredLabel(&self, x: f32, y: f32, text: i32) {
        self.drawCenteredText(x, y, text, self.textLength(text), 0, 0);
    }
}
