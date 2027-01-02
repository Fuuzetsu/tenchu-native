use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawResultNumber(
        &self,
        mut value: i32,
        boxes: i32,
        digits: i32,
        colorNegative: i32,
    ) {
        let locals = self.locals(176);
        let uv = locals.at(0);
        let mut i: i32 = 0;
        let mut position: i32 = 0;
        let mut divisor: i32 = 0;
        let mut digit: i32 = 0;
        let mut color: u32 = 0;
        self.memset(uv, 0, 176);
        self.put_f32(uv + 0, 288.0f32);
        self.put_f32(uv + 4, 88.0f32);
        self.put_f32(uv + 8, 16.0f32);
        self.put_f32(uv + 12, 24.0f32);
        self.put_f32(uv + 16, 304.0f32);
        self.put_f32(uv + 20, 88.0f32);
        self.put_f32(uv + 24, 16.0f32);
        self.put_f32(uv + 28, 24.0f32);
        self.put_f32(uv + 32, 320.0f32);
        self.put_f32(uv + 36, 88.0f32);
        self.put_f32(uv + 40, 16.0f32);
        self.put_f32(uv + 44, 24.0f32);
        self.put_f32(uv + 48, 336.0f32);
        self.put_f32(uv + 52, 88.0f32);
        self.put_f32(uv + 56, 16.0f32);
        self.put_f32(uv + 60, 24.0f32);
        self.put_f32(uv + 64, 352.0f32);
        self.put_f32(uv + 68, 88.0f32);
        self.put_f32(uv + 72, 16.0f32);
        self.put_f32(uv + 76, 24.0f32);
        self.put_f32(uv + 80, 368.0f32);
        self.put_f32(uv + 84, 88.0f32);
        self.put_f32(uv + 88, 16.0f32);
        self.put_f32(uv + 92, 24.0f32);
        self.put_f32(uv + 96, 384.0f32);
        self.put_f32(uv + 100, 88.0f32);
        self.put_f32(uv + 104, 16.0f32);
        self.put_f32(uv + 108, 24.0f32);
        self.put_f32(uv + 112, 400.0f32);
        self.put_f32(uv + 116, 88.0f32);
        self.put_f32(uv + 120, 16.0f32);
        self.put_f32(uv + 124, 24.0f32);
        self.put_f32(uv + 128, 416.0f32);
        self.put_f32(uv + 132, 88.0f32);
        self.put_f32(uv + 136, 16.0f32);
        self.put_f32(uv + 140, 24.0f32);
        self.put_f32(uv + 144, 432.0f32);
        self.put_f32(uv + 148, 88.0f32);
        self.put_f32(uv + 152, 16.0f32);
        self.put_f32(uv + 156, 24.0f32);
        self.put_f32(uv + 160, 448.0f32);
        self.put_f32(uv + 164, 88.0f32);
        self.put_f32(uv + 168, 16.0f32);
        self.put_f32(uv + 172, 24.0f32);
        position = 0;
        divisor = 1;
        color = 0xffffffff;
        i = 1;
        'cycle1: while i < digits {
            divisor = divisor * 10;
            i = i.wrapping_add(1);
        }
        if value < 0 {
            self.drawSprite(
                self.i32((boxes + position * 16) + field::ResultRect_x) as i16,
                self.i32((boxes + position * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + position * 16) + field::ResultRect_width) as i16,
                self.i32((boxes + position * 16) + field::ResultRect_height) as i16,
                self.f32((uv + 160) + field::DigitUV_u) as u16,
                self.f32((uv + 160) + field::DigitUV_v) as u16,
                self.f32((uv + 160) + field::DigitUV_width) as u16,
                self.f32((uv + 160) + field::DigitUV_height) as u16,
                0xff2020ff,
            );
            value = -value;
            if colorNegative != 0 {
                color = 0xff2020ff;
            }
        }
        i = 0;
        'cycle2: while i < (digits - 1) {
            if (value / divisor) > 0 {
                digit = value / divisor;
                digit = digit % 10;
                self.drawSprite(
                    self.i32((boxes + position * 16) + field::ResultRect_x) as i16,
                    self.i32((boxes + position * 16) + field::ResultRect_y) as i16,
                    0,
                    self.i32((boxes + position * 16) + field::ResultRect_width) as i16,
                    self.i32((boxes + position * 16) + field::ResultRect_height) as i16,
                    self.f32((uv + digit * 16) + field::DigitUV_u) as u16,
                    self.f32((uv + digit * 16) + field::DigitUV_v) as u16,
                    self.f32((uv + digit * 16) + field::DigitUV_width) as u16,
                    self.f32((uv + digit * 16) + field::DigitUV_height) as u16,
                    color,
                );
            }
            divisor = divisor / 10;
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = position;
                    position = prior_value.wrapping_add(1);
                }
            };
        }
        digit = value / divisor;
        digit = digit % 10;
        self.drawSprite(
            self.i32((boxes + position * 16) + field::ResultRect_x) as i16,
            self.i32((boxes + position * 16) + field::ResultRect_y) as i16,
            0,
            self.i32((boxes + position * 16) + field::ResultRect_width) as i16,
            self.i32((boxes + position * 16) + field::ResultRect_height) as i16,
            self.f32((uv + digit * 16) + field::DigitUV_u) as u16,
            self.f32((uv + digit * 16) + field::DigitUV_v) as u16,
            self.f32((uv + digit * 16) + field::DigitUV_width) as u16,
            self.f32((uv + digit * 16) + field::DigitUV_height) as u16,
            color,
        );
    }
    pub(crate) fn drawNetworkNumber(&self, value: i32, boxes: i32, digits: i32) {
        let locals = self.locals(160);
        let uv = locals.at(0);
        let mut i: i32 = 0;
        let mut position: i32 = 0;
        let mut divisor: i32 = 0;
        let mut digit: i32 = 0;
        let mut color: u32 = 0;
        self.memset(uv, 0, 160);
        self.put_f32(uv + 0, 0.0f32);
        self.put_f32(uv + 4, 96.0f32);
        self.put_f32(uv + 8, 16.0f32);
        self.put_f32(uv + 12, 24.0f32);
        self.put_f32(uv + 16, 16.0f32);
        self.put_f32(uv + 20, 96.0f32);
        self.put_f32(uv + 24, 16.0f32);
        self.put_f32(uv + 28, 24.0f32);
        self.put_f32(uv + 32, 32.0f32);
        self.put_f32(uv + 36, 96.0f32);
        self.put_f32(uv + 40, 16.0f32);
        self.put_f32(uv + 44, 24.0f32);
        self.put_f32(uv + 48, 48.0f32);
        self.put_f32(uv + 52, 96.0f32);
        self.put_f32(uv + 56, 16.0f32);
        self.put_f32(uv + 60, 24.0f32);
        self.put_f32(uv + 64, 64.0f32);
        self.put_f32(uv + 68, 96.0f32);
        self.put_f32(uv + 72, 16.0f32);
        self.put_f32(uv + 76, 24.0f32);
        self.put_f32(uv + 80, 80.0f32);
        self.put_f32(uv + 84, 96.0f32);
        self.put_f32(uv + 88, 16.0f32);
        self.put_f32(uv + 92, 24.0f32);
        self.put_f32(uv + 96, 96.0f32);
        self.put_f32(uv + 100, 96.0f32);
        self.put_f32(uv + 104, 16.0f32);
        self.put_f32(uv + 108, 24.0f32);
        self.put_f32(uv + 112, 112.0f32);
        self.put_f32(uv + 116, 96.0f32);
        self.put_f32(uv + 120, 16.0f32);
        self.put_f32(uv + 124, 24.0f32);
        self.put_f32(uv + 128, 128.0f32);
        self.put_f32(uv + 132, 96.0f32);
        self.put_f32(uv + 136, 16.0f32);
        self.put_f32(uv + 140, 24.0f32);
        self.put_f32(uv + 144, 144.0f32);
        self.put_f32(uv + 148, 96.0f32);
        self.put_f32(uv + 152, 16.0f32);
        self.put_f32(uv + 156, 24.0f32);
        position = 0;
        divisor = 1;
        color = 0xffffffff;
        i = 1;
        'cycle1: while i < digits {
            divisor = divisor * 10;
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < (digits - 1) {
            if (value / divisor) > 0 {
                digit = value / divisor;
                digit = digit % 10;
                self.drawSprite(
                    self.i32((boxes + position * 16) + field::ResultRect_x) as i16,
                    self.i32((boxes + position * 16) + field::ResultRect_y) as i16,
                    0,
                    self.i32((boxes + position * 16) + field::ResultRect_width) as i16,
                    self.i32((boxes + position * 16) + field::ResultRect_height) as i16,
                    self.f32((uv + digit * 16) + field::DigitUV_u) as u16,
                    self.f32((uv + digit * 16) + field::DigitUV_v) as u16,
                    self.f32((uv + digit * 16) + field::DigitUV_width) as u16,
                    self.f32((uv + digit * 16) + field::DigitUV_height) as u16,
                    color,
                );
            }
            divisor = divisor / 10;
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = position;
                    position = prior_value.wrapping_add(1);
                }
            };
        }
        digit = value / divisor;
        digit = digit % 10;
        self.drawSprite(
            self.i32((boxes + position * 16) + field::ResultRect_x) as i16,
            self.i32((boxes + position * 16) + field::ResultRect_y) as i16,
            0,
            self.i32((boxes + position * 16) + field::ResultRect_width) as i16,
            self.i32((boxes + position * 16) + field::ResultRect_height) as i16,
            self.f32((uv + digit * 16) + field::DigitUV_u) as u16,
            self.f32((uv + digit * 16) + field::DigitUV_v) as u16,
            self.f32((uv + digit * 16) + field::DigitUV_width) as u16,
            self.f32((uv + digit * 16) + field::DigitUV_height) as u16,
            color,
        );
    }
}
