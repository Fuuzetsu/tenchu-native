use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawReadingScroll(&self, bar: i32, total: i32, visible: i32, offset: i32) {
        let mut left: i32 = self.i32(bar + field::Sprite_x);
        let mut right: i32 = self.i32(bar + field::Sprite_x) + self.i32(bar + field::Sprite_width);
        if visible < total {
            left = (((self.i32(bar + field::Sprite_x) + self.i32(bar + field::Sprite_width))
                as f32)
                - (((self.i32(bar + field::Sprite_width) as f32) * ((visible + offset) as f32))
                    / (total as f32))) as i32;
            left = if left > self.i32(bar + field::Sprite_x) {
                left
            } else {
                self.i32(bar + field::Sprite_x)
            };
            right = (((self.i32(bar + field::Sprite_x) + self.i32(bar + field::Sprite_width))
                as f32)
                - (((self.i32(bar + field::Sprite_width) as f32) * (offset as f32))
                    / (total as f32))) as i32;
        }
        self.drawSprite(
            left as i16,
            self.i32(bar + field::Sprite_y) as i16,
            0,
            (right - left) as i16,
            self.i32(bar + field::Sprite_height) as i16,
            self.f32(bar + field::Sprite_u) as u16,
            self.f32(bar + field::Sprite_v) as u16,
            self.f32(bar + field::Sprite_du) as u16,
            self.f32(bar + field::Sprite_dv) as u16,
            self.u32(bar + field::Sprite_color),
        );
    }
    pub(crate) fn drawLineScroll(&self, bar: i32, total: i32, visible: i32, offset: i32) {
        let mut top: i32 = self.i32(bar + field::Sprite_y);
        let mut bottom: i32 =
            self.i32(bar + field::Sprite_y) + self.i32(bar + field::Sprite_height);
        if visible < total {
            top = ((self.i32(bar + field::Sprite_y) as f32)
                + (((self.i32(bar + field::Sprite_height) as f32) * (offset as f32))
                    / (total as f32))) as i32;
            bottom = ((self.i32(bar + field::Sprite_y) as f32)
                + (((self.i32(bar + field::Sprite_height) as f32) * ((visible + offset) as f32))
                    / (total as f32))) as i32;
            bottom = if bottom
                < (self.i32(bar + field::Sprite_y) + self.i32(bar + field::Sprite_height))
            {
                bottom
            } else {
                self.i32(bar + field::Sprite_y) + self.i32(bar + field::Sprite_height)
            };
        }
        self.drawSprite(
            self.i32(bar + field::Sprite_x) as i16,
            top as i16,
            0,
            self.i32(bar + field::Sprite_width) as i16,
            (bottom - top) as i16,
            self.f32(bar + field::Sprite_u) as u16,
            self.f32(bar + field::Sprite_v) as u16,
            self.f32(bar + field::Sprite_du) as u16,
            self.f32(bar + field::Sprite_dv) as u16,
            self.u32(bar + field::Sprite_color),
        );
    }
}
