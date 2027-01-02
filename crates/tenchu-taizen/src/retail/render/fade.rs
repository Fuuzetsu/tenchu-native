use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn requestFade(&self, frames: u32, flags: u32) {
        if self.u32(data::fadeFlags) != flags {
            self.startScreenFade(
                frames,
                flags,
                if (flags & 1) != 0 {
                    0xffffffff
                } else {
                    0xff000000
                },
            );
        }
    }
    pub(crate) fn startScreenFade(&self, frames: u32, flags: u32, color: u32) {
        let mut alpha: f32 = 0.0f32;
        self.put_u32(data::fadeFrames, frames);
        self.put_u32(data::fadeFlags, flags);
        self.put_f32(data::fadeAlpha, (color as u32).wrapping_shr(24) as f32);
        self.put_u32(data::fadeColor, color & 0xffffff);
        if (flags & 0x40000000) != 0 {
            alpha = self.f32(data::fadeAlpha);
            self.put_f32(data::alphaStep, alpha / (frames as f32));
            self.put_f32(data::fadeAlpha, 0.0f32);
        } else {
            self.put_f32(
                data::alphaStep,
                -self.f32(data::fadeAlpha) / (frames as f32),
            );
        }
    }
    pub(crate) fn setFadeState(&self, flags: u32) {
        self.put_u32(data::fadeFrames, 0);
        self.put_u32(data::fadeFlags, flags);
        if flags == 0x40000000 {
            self.put_f32(data::fadeAlpha, 255.0f32);
            self.put_u32(data::fadeColor, 0);
        } else if flags == ((0x40000000 | 1) as u32) {
            self.put_f32(data::fadeAlpha, 255.0f32);
            self.put_u32(data::fadeColor, 0xffffff);
        } else {
            self.put_f32(data::fadeAlpha, 0.0f32);
            self.put_u32(data::fadeColor, 0);
        }
    }
    pub(crate) fn fadeFinished(&self) -> i32 {
        !(self.u32(data::fadeFrames) != 0) as i32
    }
    pub(crate) fn screenIsClear(&self) -> i32 {
        (self.f32(data::fadeAlpha) == 0.0f32) as i32
    }
    pub(crate) fn drawFade(&self) {
        let mut color: u32 = 0;
        let mut vertex: i32 = self.screenVertices();
        if !((self.u32(data::gameFlags) & 0x80000000) != 0) {
            if self.u32(data::fadeFrames) != 0 {
                self.put_u32(data::fadeFrames, self.u32(data::fadeFrames).wrapping_sub(1));
                {
                    let place = data::fadeAlpha;
                    self.put_f32(place, self.f32(place) + self.f32(data::alphaStep));
                };
            } else if (self.u32(data::fadeFlags) & 0x40000000) != 0 {
                self.put_f32(data::fadeAlpha, 255.0f32);
            } else if (self.u32(data::fadeFlags) & 0x20000000) != 0 {
                self.put_f32(data::fadeAlpha, 0.0f32);
            }
        }
        self.setDepthMode(0, 1);
        if (self.f32(data::fadeAlpha) as i32) != 0 {
            color = self.u32(data::fadeColor)
                | ((self.f32(data::fadeAlpha) as i32) as u32).wrapping_shl(24);
            self.setBlendMode(1);
            self.setScreenVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(12);
                    prior_value
                },
                0,
                0,
                0,
                color,
            );
            self.setScreenVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(12);
                    prior_value
                },
                480,
                272,
                0,
                color,
            );
            self.drawScreenRects(2);
        }
        if (self.f32(data::darkenAlpha) as i32) != 0 {
            self.setBlendMode(3);
            color = ((self.f32(data::darkenAlpha) as i32) as u32).wrapping_shl(24) | 0xffffff;
            self.setScreenVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(12);
                    prior_value
                },
                0,
                0,
                0,
                color,
            );
            self.setScreenVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(12);
                    prior_value
                },
                480,
                272,
                0,
                color,
            );
            self.drawScreenRects(2);
        }
    }
    pub(crate) fn blendPreviousFrame(&self) {
        let mut inverse: u8 = 0;
        let mut tint: u32 = 0;
        let mut opacity: f32 = 0.0f32;
        let mut vertex: i32 = 0;
        let mut crop: i32 = self.i32(data::frameInset);
        let mut margin: i32 = 0;
        if !(self.i32(data::frameBlend) != 0) {
            return;
        }
        if crop < 0 {
            margin = -crop;
            crop = 0;
        }
        inverse = (255 - (self.u8(data::frameTint + 3) as i32)) as u8;
        opacity = ((self.u8(data::frameTint + 3) as u32) as f32) / 255.0f32;
        tint = (((((self.u8(data::frameTint + 2) as u32) as f32) * opacity) as u32)
            .wrapping_shl(16)
            | ((((self.u8(data::frameTint + 1) as u32) as f32) * opacity) as u32).wrapping_shl(8))
            | ((((self.u8(data::frameTint) as u32) as f32) * opacity) as u32);
        'cycle1: loop {
            match self.i32(data::frameBlend) {
                1 => {
                    self.sceGuEnable(4);
                    self.sceGuBlendFunc(
                        0,
                        10,
                        10,
                        tint,
                        (((inverse as i32).wrapping_shl(16) | (inverse as i32).wrapping_shl(8))
                            | (inverse as i32)) as u32,
                    );
                }
                2 => {
                    self.sceGuEnable(4);
                    self.sceGuBlendFunc(0, 10, 10, tint, 0xffffff);
                }
                _ => {}
            }
            self.setDepthMode(0, 0);
            self.bindFrameBuffer(1);
            self.sceGuTexWrap(1, 1);
            vertex = self.spriteVertices();
            self.setSpriteVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                crop as u16,
                crop as u16,
                0xffffffff,
                margin as i16,
                margin as i16,
                0,
            );
            self.setSpriteVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                (480 - crop) as u16,
                (272 - crop) as u16,
                0xffffffff,
                (480 - margin) as i16,
                (272 - margin) as i16,
                0,
            );
            self.drawSprites(2);
            if !(0 != 0) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn blendFrame(
        &self,
        mode: i32,
        inset: i32,
        alpha: u32,
        blue: u32,
        green: u32,
        red: u32,
    ) {
        let mut inverse: u8 = 0;
        let mut tint: u32 = 0;
        let mut opacity: f32 = 0.0f32;
        let mut vertex: i32 = 0;
        let mut crop: i32 = inset;
        let mut margin: i32 = 0;
        if crop < 0 {
            margin = -crop;
            crop = 0;
        }
        inverse = (255 - ((alpha as u8) as i32)) as u8;
        opacity = (alpha as f32) / 255.0f32;
        tint = ((((blue as f32) * opacity) as u32).wrapping_shl(16)
            | (((green as f32) * opacity) as u32).wrapping_shl(8))
            | (((red as f32) * opacity) as u32);
        'cycle1: loop {
            match mode {
                1 => {
                    self.sceGuEnable(4);
                    self.sceGuBlendFunc(
                        0,
                        10,
                        10,
                        tint,
                        (((inverse as i32).wrapping_shl(16) | (inverse as i32).wrapping_shl(8))
                            | (inverse as i32)) as u32,
                    );
                }
                2 => {
                    self.sceGuEnable(4);
                    self.sceGuBlendFunc(0, 10, 10, tint, 0xffffff);
                }
                _ => {}
            }
            self.setDepthMode(0, 0);
            self.bindFrameBuffer(1);
            self.sceGuTexWrap(1, 1);
            vertex = self.spriteVertices();
            self.setSpriteVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                crop as u16,
                crop as u16,
                0xffffffff,
                margin as i16,
                margin as i16,
                0,
            );
            self.setSpriteVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                (480 - crop) as u16,
                (272 - crop) as u16,
                0xffffffff,
                (480 - margin) as i16,
                (272 - margin) as i16,
                0,
            );
            self.drawSprites(2);
            if !(0 != 0) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn drawFrameEffects(&self) {
        self.blendPreviousFrame();
        self.drawFade();
    }
}
