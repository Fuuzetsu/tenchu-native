use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawLoadingScreen(&self) {
        self.setDepthMode(0, 1);
        self.setBlendMode(1);
        self.bindTexture(2);
        if (self.u32(data::gameFlags) & 0x1000000) != 0 {
            if self.i32(data::loadingDelay) > 0 {
                self.put_i32(
                    data::loadingDelay,
                    self.i32(data::loadingDelay).wrapping_sub(1),
                );
            } else if (self.u32(data::gameFlags) & 0x800000) != 0 {
                self.put_i32(data::loadingDelay, 90);
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!0x800000) as u32));
                };
                return;
            } else {
                self.put_i32(
                    data::pulseAlpha,
                    (if (255.0f32 * self.f32(data::loadingPhase).sin()) < 0.0f32 {
                        -(255.0f32 * self.f32(data::loadingPhase).sin())
                    } else {
                        255.0f32 * self.f32(data::loadingPhase).sin()
                    }) as i32,
                );
                self.put_f32(
                    data::loadingPhase,
                    self.wrapAngle(
                        (4.0f32 * 0.01745329238474369f32) + self.f32(data::loadingPhase),
                    ),
                );
                self.put_i32(
                    data::loadingAlpha,
                    if self.i32(data::loadingAlpha) > self.i32(data::pulseAlpha) {
                        self.i32(data::loadingAlpha)
                    } else {
                        self.i32(data::pulseAlpha)
                    },
                );
                self.drawSprite(
                    320,
                    148,
                    0,
                    160,
                    100,
                    96,
                    0,
                    160,
                    100,
                    (self.i32(data::loadingAlpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                self.drawSprite(
                    320,
                    240,
                    0,
                    160,
                    28,
                    96,
                    100,
                    160,
                    28,
                    (self.i32(data::pulseAlpha) as u32).wrapping_shl(24) | 0xffffff,
                );
                if 0 <= self.i32(data::activeMission) {
                    self.bindTexture(4);
                    self.drawSprite(
                        0,
                        48,
                        0,
                        480,
                        128,
                        0,
                        0,
                        480,
                        128,
                        (self.i32(data::loadingAlpha) as u32).wrapping_shl(24) | 0xffffff,
                    );
                }
            }
        } else {
            self.put_i32(data::loadingDelay, 0);
            self.put_f32(data::loadingPhase, 0.0f32);
            {
                let place = data::loadingAlpha;
                self.put_i32(
                    place,
                    ((self.i32(place) as f32) * 0.800000011920929f32) as i32,
                );
            };
            {
                let place = data::pulseAlpha;
                self.put_i32(
                    place,
                    ((self.i32(place) as f32) * 0.800000011920929f32) as i32,
                );
            };
            if self.i32(data::loadingAlpha) != 0 {
                self.drawSprite(
                    320,
                    148,
                    0,
                    160,
                    100,
                    96,
                    0,
                    160,
                    100,
                    (self.i32(data::loadingAlpha) as u32).wrapping_shl(24) | 0xffffff,
                );
            }
            if self.i32(data::pulseAlpha) != 0 {
                self.drawSprite(
                    320,
                    240,
                    0,
                    160,
                    28,
                    96,
                    100,
                    160,
                    28,
                    (self.i32(data::pulseAlpha) as u32).wrapping_shl(24) | 0xffffff,
                );
            }
            if 0 <= self.i32(data::activeMission) {
                if !(self.i32(data::loadingAlpha) != 0) {
                    self.put_i32(data::activeMission, -1);
                }
                self.bindTexture(4);
                self.drawSprite(
                    0,
                    48,
                    0,
                    480,
                    128,
                    0,
                    0,
                    480,
                    128,
                    (self.i32(data::loadingAlpha) as u32).wrapping_shl(24) | 0xffffff,
                );
            }
        }
    }
}
