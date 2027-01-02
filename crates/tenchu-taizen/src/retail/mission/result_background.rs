use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawResultBackground(&self, screen: i32, rank: i32) {
        match rank {
            0 => {
                self.drawTopRank(screen);
            }
            1 | 2 | 3 => {
                self.drawRankPortrait(screen);
            }
            4 => {
                self.drawLowestRank(screen);
            }
            _ => {}
        }
    }
    pub(crate) fn drawTopRank(&self, screen: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.sceGuTexWrap(0, 0);
        self.bindTexture(267);
        self.put_f32(
            screen + field::Results_backScroll,
            if (self.f32(screen + field::Results_backScroll) + -0.5f32) < 0.0f32 {
                ((self.f32(screen + field::Results_backScroll) + -0.5f32) + 256.0f32) + 1.0f32
            } else if (self.f32(screen + field::Results_backScroll) + -0.5f32) > 256.0f32 {
                ((self.f32(screen + field::Results_backScroll) + -0.5f32) - 256.0f32) - 1.0f32
            } else {
                self.f32(screen + field::Results_backScroll) + -0.5f32
            },
        );
        self.drawSprite(
            0,
            0,
            0,
            240,
            272,
            self.f32(screen + field::Results_backScroll) as u16,
            0,
            256,
            256,
            0xffffffff,
        );
        self.drawSprite(
            240,
            0,
            0,
            240,
            272,
            self.f32(screen + field::Results_backScroll) as u16,
            0,
            256,
            256,
            0xffffffff,
        );
        self.put_f32(
            screen + field::Results_frontScroll,
            if (self.f32(screen + field::Results_frontScroll) + 0.125f32) < 0.0f32 {
                ((self.f32(screen + field::Results_frontScroll) + 0.125f32) + 256.0f32) + 1.0f32
            } else if (self.f32(screen + field::Results_frontScroll) + 0.125f32) > 256.0f32 {
                ((self.f32(screen + field::Results_frontScroll) + 0.125f32) - 256.0f32) - 1.0f32
            } else {
                self.f32(screen + field::Results_frontScroll) + 0.125f32
            },
        );
        self.drawSprite(
            0,
            0,
            0,
            240,
            272,
            self.f32(screen + field::Results_frontScroll) as u16,
            0,
            256,
            256,
            0x40ffffff,
        );
        self.drawSprite(
            240,
            0,
            0,
            240,
            272,
            self.f32(screen + field::Results_frontScroll) as u16,
            0,
            256,
            256,
            0x40ffffff,
        );
        self.bindTexture(266);
        self.drawSprite(0, 0, 0, 480, 272, 0, 0, 480, 272, 0xffffffff);
        self.sceGuTexWrap(1, 1);
        if self.i32(screen + field::Results_shade) == 1 {
            self.bindTexture(265);
            self.drawSprite(0, 0, 0, 480, 272, 0, 0, 256, 256, 0x7fffffff);
        }
    }
    pub(crate) fn drawRankPortrait(&self, screen: i32) {
        self.setDepthMode(0, 0);
        self.bindTexture(268);
        self.setBlendMode(0);
        self.drawSprite(0, 0, 0, 480, 272, 0, 0, 480, 256, 0xffffffff);
        self.bindTexture(269);
        self.sceGuTexWrap(0, 0);
        self.setBlendMode(3);
        self.put_f32(
            screen + field::Results_backScroll,
            if (self.f32(screen + field::Results_backScroll) + -0.5f32) < 0.0f32 {
                ((self.f32(screen + field::Results_backScroll) + -0.5f32) + 512.0f32) + 1.0f32
            } else if (self.f32(screen + field::Results_backScroll) + -0.5f32) > 512.0f32 {
                ((self.f32(screen + field::Results_backScroll) + -0.5f32) - 512.0f32) - 1.0f32
            } else {
                self.f32(screen + field::Results_backScroll) + -0.5f32
            },
        );
        self.drawSprite(
            0,
            0,
            0,
            512,
            256,
            self.f32(screen + field::Results_backScroll) as u16,
            0,
            512,
            256,
            0x78fffff,
        );
        self.drawSprite(0, 0, 0, 512, 256, 0, 0, 512, 256, 0x5afffff);
        self.put_f32(
            screen + field::Results_frontScroll,
            if (self.f32(screen + field::Results_frontScroll) + 0.25f32) < 0.0f32 {
                ((self.f32(screen + field::Results_frontScroll) + 0.25f32) + 512.0f32) + 1.0f32
            } else if (self.f32(screen + field::Results_frontScroll) + 0.25f32) > 512.0f32 {
                ((self.f32(screen + field::Results_frontScroll) + 0.25f32) - 512.0f32) - 1.0f32
            } else {
                self.f32(screen + field::Results_frontScroll) + 0.25f32
            },
        );
        self.drawSprite(
            0,
            0,
            0,
            512,
            256,
            self.f32(screen + field::Results_frontScroll) as u16,
            0,
            512,
            256,
            0x3cffffff,
        );
        self.bindTexture(270);
        self.sceGuTexWrap(1, 1);
        self.setBlendMode(1);
        self.drawSprite(0, 0, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        self.bindTexture(277);
        self.drawSprite(216, 24, 0, 256, 256, 0, 0, 256, 256, 0xc0000000);
        self.drawSprite(224, 16, 0, 256, 256, 0, 0, 256, 256, 0xffffffff);
        if self.i32(screen + field::Results_shade) == 1 {
            self.bindTexture(265);
            self.drawSprite(0, 0, 0, 480, 272, 0, 0, 256, 256, 0x7fffffff);
        }
    }
    pub(crate) fn drawLowestRank(&self, screen: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if self.i32(screen + field::Results_step) < 302 {
            if self.i32(screen + field::Results_animate) == 1 {
                self.put_f32(
                    screen + field::Results_backY,
                    if (self.f32(screen + field::Results_backY) + -2.0f32) < -112.0f32 {
                        -112.0f32
                    } else if (self.f32(screen + field::Results_backY) + -2.0f32) > 0.0f32 {
                        0.0f32
                    } else {
                        self.f32(screen + field::Results_backY) + -2.0f32
                    },
                );
            }
            self.bindTexture(271);
            self.drawSprite(
                0,
                self.f32(screen + field::Results_backY) as i16,
                0,
                480,
                272,
                0,
                0,
                480,
                256,
                0xffffffff,
            );
            if self.i32(screen + field::Results_animate) == 1 {
                self.put_f32(
                    screen + field::Results_frontY,
                    if (self.f32(screen + field::Results_frontY) + -2.0f32) < -112.0f32 {
                        -112.0f32
                    } else if (self.f32(screen + field::Results_frontY) + -2.0f32) > 0.0f32 {
                        0.0f32
                    } else {
                        self.f32(screen + field::Results_frontY) + -2.0f32
                    },
                );
            }
            self.bindTexture(272);
            self.drawSprite(
                0,
                (self.f32(screen + field::Results_frontY) + -112.0f32) as i16,
                0,
                480,
                512,
                0,
                0,
                480,
                512,
                0xffffffff,
            );
        } else {
            self.bindTexture(271);
            self.drawSprite(0, -112, 0, 480, 272, 0, 0, 480, 256, 0xffffffff);
            self.put_f32(
                screen + field::Results_frontY,
                if (self.f32(screen + field::Results_frontY) + -2.0f32) < -112.0f32 {
                    -112.0f32
                } else if (self.f32(screen + field::Results_frontY) + -2.0f32) > 0.0f32 {
                    0.0f32
                } else {
                    self.f32(screen + field::Results_frontY) + -2.0f32
                },
            );
            self.bindTexture(272);
            self.drawSprite(0, -224, 0, 480, 512, 0, 0, 480, 512, 0xffffffff);
        }
        if self.i32(screen + field::Results_shade) == 1 {
            self.bindTexture(265);
            self.drawSprite(0, 0, 0, 480, 272, 0, 0, 256, 256, 0x7fffffff);
        }
    }
}
