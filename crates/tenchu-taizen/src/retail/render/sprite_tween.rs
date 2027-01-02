use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initSpriteTween(
        &self,
        s: i32,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        opacity: f32,
    ) {
        self.put_f32(s + field::SpriteTween_x, x);
        self.put_f32(s + field::SpriteTween_y, y);
        self.put_f32(s + field::SpriteTween_width, width);
        self.put_f32(s + field::SpriteTween_height, height);
        self.put_f32(s + field::SpriteTween_targetX, x);
        self.put_f32(s + field::SpriteTween_targetY, y);
        self.put_f32(s + field::SpriteTween_targetWidth, width);
        self.put_f32(s + field::SpriteTween_targetHeight, height);
        self.put_f32(s + field::SpriteTween_dx, 0.0f32);
        self.put_f32(s + field::SpriteTween_dy, 0.0f32);
        self.put_f32(s + field::SpriteTween_dw, 0.0f32);
        self.put_f32(s + field::SpriteTween_dh, 0.0f32);
        self.put_f32(s + field::SpriteTween_opacity, opacity);
        self.put_f32(s + field::SpriteTween_targetOpacity, opacity);
        self.put_f32(s + field::SpriteTween_opacityStep, 0.0f32);
        self.put_u32(s + field::SpriteTween_frames, 0);
    }
    pub(crate) fn setTweenImage(
        &self,
        s: i32,
        u: f32,
        v: f32,
        du: f32,
        dv: f32,
        color: u32,
        textureBase: i32,
        blend: i32,
    ) {
        self.put_f32(s + field::SpriteTween_u, u);
        self.put_f32(s + field::SpriteTween_v, v);
        self.put_f32(s + field::SpriteTween_du, du);
        self.put_f32(s + field::SpriteTween_dv, dv);
        self.put_u32(s + field::SpriteTween_color, color);
        self.put_i32(s + field::SpriteTween_textureBase, textureBase);
        self.put_i32(s + field::SpriteTween_texture, 0);
        self.put_i32(s + field::SpriteTween_blend, blend);
    }
    pub(crate) fn moveSpriteTween(
        &self,
        s: i32,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        opacity: f32,
        frames: u32,
    ) {
        self.put_f32(s + field::SpriteTween_targetX, x);
        self.put_f32(s + field::SpriteTween_targetY, y);
        self.put_f32(s + field::SpriteTween_targetWidth, width);
        self.put_f32(s + field::SpriteTween_targetHeight, height);
        self.put_f32(s + field::SpriteTween_targetOpacity, opacity);
        self.put_u32(s + field::SpriteTween_frames, frames);
        if !(frames != 0) {
            self.put_f32(s + field::SpriteTween_x, x);
            self.put_f32(s + field::SpriteTween_y, y);
            self.put_f32(s + field::SpriteTween_width, width);
            self.put_f32(s + field::SpriteTween_height, height);
            self.put_f32(s + field::SpriteTween_opacity, opacity);
            self.put_f32(s + field::SpriteTween_dx, 0.0f32);
            self.put_f32(s + field::SpriteTween_dy, 0.0f32);
            self.put_f32(s + field::SpriteTween_dw, 0.0f32);
            self.put_f32(s + field::SpriteTween_dh, 0.0f32);
            self.put_f32(s + field::SpriteTween_opacityStep, 0.0f32);
        } else {
            self.put_f32(
                s + field::SpriteTween_dx,
                (self.f32(s + field::SpriteTween_targetX) - self.f32(s + field::SpriteTween_x))
                    / (frames as f32),
            );
            self.put_f32(
                s + field::SpriteTween_dy,
                (self.f32(s + field::SpriteTween_targetY) - self.f32(s + field::SpriteTween_y))
                    / (frames as f32),
            );
            self.put_f32(
                s + field::SpriteTween_dw,
                (self.f32(s + field::SpriteTween_targetWidth)
                    - self.f32(s + field::SpriteTween_width))
                    / (frames as f32),
            );
            self.put_f32(
                s + field::SpriteTween_dh,
                (self.f32(s + field::SpriteTween_targetHeight)
                    - self.f32(s + field::SpriteTween_height))
                    / (frames as f32),
            );
            self.put_f32(
                s + field::SpriteTween_opacityStep,
                (self.f32(s + field::SpriteTween_targetOpacity)
                    - self.f32(s + field::SpriteTween_opacity))
                    / (frames as f32),
            );
        }
    }
    pub(crate) fn fadeSpriteTween(&self, s: i32, opacity: f32, frames: u32) {
        self.put_f32(s + field::SpriteTween_targetOpacity, opacity);
        self.put_u32(s + field::SpriteTween_frames, frames);
        if !(frames != 0) {
            self.put_f32(s + field::SpriteTween_opacity, opacity);
            self.put_f32(s + field::SpriteTween_opacityStep, 0.0f32);
        } else {
            self.put_f32(
                s + field::SpriteTween_opacityStep,
                (self.f32(s + field::SpriteTween_targetOpacity)
                    - self.f32(s + field::SpriteTween_opacity))
                    / (frames as f32),
            );
        }
    }
    pub(crate) fn advanceSpriteTween(&self, s: i32) {
        if self.u32(s + field::SpriteTween_frames) != 0 {
            self.put_u32(
                s + field::SpriteTween_frames,
                self.u32(s + field::SpriteTween_frames).wrapping_sub(1),
            );
            {
                let place = s + field::SpriteTween_x;
                self.put_f32(place, self.f32(place) + self.f32(s + field::SpriteTween_dx));
            };
            {
                let place = s + field::SpriteTween_y;
                self.put_f32(place, self.f32(place) + self.f32(s + field::SpriteTween_dy));
            };
            {
                let place = s + field::SpriteTween_width;
                self.put_f32(place, self.f32(place) + self.f32(s + field::SpriteTween_dw));
            };
            {
                let place = s + field::SpriteTween_height;
                self.put_f32(place, self.f32(place) + self.f32(s + field::SpriteTween_dh));
            };
            {
                let place = s + field::SpriteTween_opacity;
                self.put_f32(
                    place,
                    self.f32(place) + self.f32(s + field::SpriteTween_opacityStep),
                );
            };
        } else {
            self.put_f32(
                s + field::SpriteTween_x,
                self.f32(s + field::SpriteTween_targetX),
            );
            self.put_f32(
                s + field::SpriteTween_y,
                self.f32(s + field::SpriteTween_targetY),
            );
            self.put_f32(
                s + field::SpriteTween_width,
                self.f32(s + field::SpriteTween_targetWidth),
            );
            self.put_f32(
                s + field::SpriteTween_height,
                self.f32(s + field::SpriteTween_targetHeight),
            );
            self.put_f32(
                s + field::SpriteTween_opacity,
                self.f32(s + field::SpriteTween_targetOpacity),
            );
        }
    }
    pub(crate) fn bindTweenImage(&self, s: i32) {
        if self.i32(s + field::SpriteTween_texture) == -1 {
            self.bindTexture(0);
        } else {
            self.bindTexture(
                self.i32(s + field::SpriteTween_textureBase)
                    + self.i32(s + field::SpriteTween_texture),
            );
        }
        self.setBlendMode(self.i32(s + field::SpriteTween_blend) + 1);
    }
    pub(crate) fn drawSpriteTween(&self, s: i32) {
        let mut alpha: i32 = self.u32(s + field::SpriteTween_color).wrapping_shr(24) as i32;
        let mut color: u32 = self.u32(s + field::SpriteTween_color) & 0xffffff;
        alpha = ((alpha as f32) * (self.f32(s + field::SpriteTween_opacity) / 255.0f32)) as i32;
        if !(alpha != 0) {
            return;
        }
        color = color | ((alpha as i32).wrapping_shl(24) as u32);
        self.bindTweenImage(s);
        self.drawSprite(
            self.f32(s + field::SpriteTween_x) as i16,
            self.f32(s + field::SpriteTween_y) as i16,
            1,
            self.f32(s + field::SpriteTween_width) as i16,
            self.f32(s + field::SpriteTween_height) as i16,
            self.f32(s + field::SpriteTween_u) as u16,
            self.f32(s + field::SpriteTween_v) as u16,
            self.f32(s + field::SpriteTween_du) as u16,
            self.f32(s + field::SpriteTween_dv) as u16,
            color,
        );
    }
    pub(crate) fn drawSpriteTweenAt(&self, s: i32, x: i32, y: i32) {
        let mut alpha: i32 = self.u32(s + field::SpriteTween_color).wrapping_shr(24) as i32;
        let mut color: u32 = self.u32(s + field::SpriteTween_color) & 0xffffff;
        alpha = ((alpha as f32) * (self.f32(s + field::SpriteTween_opacity) / 255.0f32)) as i32;
        if !(alpha != 0) {
            return;
        }
        color = color | ((alpha as i32).wrapping_shl(24) as u32);
        self.bindTweenImage(s);
        self.drawSprite(
            (self.f32(s + field::SpriteTween_x) + (x as f32)) as i16,
            (self.f32(s + field::SpriteTween_y) + (y as f32)) as i16,
            1,
            self.f32(s + field::SpriteTween_width) as i16,
            self.f32(s + field::SpriteTween_height) as i16,
            self.f32(s + field::SpriteTween_u) as u16,
            self.f32(s + field::SpriteTween_v) as u16,
            self.f32(s + field::SpriteTween_du) as u16,
            self.f32(s + field::SpriteTween_dv) as u16,
            color,
        );
    }
    pub(crate) fn drawTweenBounds(&self, s: i32) {
        let mut alpha: i32 = self.u32(s + field::SpriteTween_color).wrapping_shr(24) as i32;
        let mut color: u32 = 224;
        let mut next: i32 = self.screenVertices();
        alpha = ((alpha as f32) * (self.f32(s + field::SpriteTween_opacity) / 255.0f32)) as i32;
        if !(alpha != 0) {
            return;
        }
        color = color | ((alpha as i32).wrapping_shl(24) as u32);
        self.setBlendMode(1);
        self.setScreenVertex(
            {
                let prior_value = next;
                next = prior_value.wrapping_add(12);
                prior_value
            },
            self.f32(s + field::SpriteTween_x) as i16,
            self.f32(s + field::SpriteTween_y) as i16,
            0,
            color,
        );
        self.setScreenVertex(
            {
                let prior_value = next;
                next = prior_value.wrapping_add(12);
                prior_value
            },
            (self.f32(s + field::SpriteTween_x) + self.f32(s + field::SpriteTween_width)) as i16,
            self.f32(s + field::SpriteTween_y) as i16,
            0,
            color,
        );
        self.setScreenVertex(
            {
                let prior_value = next;
                next = prior_value.wrapping_add(12);
                prior_value
            },
            (self.f32(s + field::SpriteTween_x) + self.f32(s + field::SpriteTween_width)) as i16,
            (self.f32(s + field::SpriteTween_y) + self.f32(s + field::SpriteTween_height)) as i16,
            0,
            color,
        );
        self.setScreenVertex(
            {
                let prior_value = next;
                next = prior_value.wrapping_add(12);
                prior_value
            },
            self.f32(s + field::SpriteTween_x) as i16,
            (self.f32(s + field::SpriteTween_y) + self.f32(s + field::SpriteTween_height)) as i16,
            0,
            color,
        );
        self.setScreenVertex(
            {
                let prior_value = next;
                next = prior_value.wrapping_add(12);
                prior_value
            },
            self.f32(s + field::SpriteTween_x) as i16,
            self.f32(s + field::SpriteTween_y) as i16,
            0,
            color,
        );
        self.drawScreenLineStrip(5);
    }
}
