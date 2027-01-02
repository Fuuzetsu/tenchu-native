use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startOpening(&self, next: i32) {
        let opening: i32 = self.createTask(
            data::updateOpening,
            0x3a98,
            88,
            1,
            2,
            data::openingName,
            0,
            0,
            0,
        );
        self.put_i32(opening + field::Opening_step, 0);
        self.put_i32(opening + field::Opening_next, next);
    }
    pub(crate) fn updateOpening(&self, task: i32) {
        let opening: i32 = task;
        let profile: i32 = data::profileData;
        match self.i32(opening + field::Opening_step) {
            0 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.setFadeState(0x20000000);
                self.put_i32(opening + field::Opening_result, 0);
                self.loadTextureGroup(
                    data::openingTextures,
                    data::openingArchive,
                    opening + field::Opening_result,
                );
                self.put_i32(
                    opening + field::Opening_step,
                    self.i32(opening + field::Opening_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i32(opening + field::Opening_result) != 0 {
                    if !(self.i32(data::triedProfileLoad) != 0) {
                        self.put_i32(data::triedProfileLoad, 1);
                        self.put_i32(opening + field::Opening_step, 2);
                    } else {
                        self.put_i32(opening + field::Opening_step, 4);
                    }
                }
            }
            2 => {
                self.put_i32(opening + field::Opening_result, 0);
                self.startSaveTask(1, 0, opening + field::Opening_result);
                self.put_i32(
                    opening + field::Opening_step,
                    self.i32(opening + field::Opening_step).wrapping_add(1),
                );
            }
            3 => {
                if self.i32(opening + field::Opening_result) == 1 {
                    self.setMusicVolume(
                        (self.i32(profile + field::SaveProfile_musicVolume) * 5) as u8,
                    );
                    self.setSoundLevel(
                        (self.i32(profile + field::SaveProfile_soundVolume) * 5) as u8,
                    );
                    self.put_i32(opening + field::Opening_step, 4);
                } else if self.i32(opening + field::Opening_result) != 0 {
                    self.put_i32(
                        opening + field::Opening_step,
                        self.i32(opening + field::Opening_step).wrapping_add(1),
                    );
                }
            }
            4 => {
                self.put_i32(
                    opening + field::Opening_brightness,
                    self.i32(opening + field::Opening_brightness)
                        .wrapping_add(1),
                );
                if self.i32(opening + field::Opening_brightness) >= 30 {
                    self.put_i32(
                        opening + field::Opening_step,
                        self.i32(opening + field::Opening_step).wrapping_add(1),
                    );
                }
            }
            5 => {
                self.put_i32(
                    opening + field::Opening_holdFrames,
                    self.i32(opening + field::Opening_holdFrames)
                        .wrapping_add(1),
                );
                if self.i32(opening + field::Opening_holdFrames) >= 90 {
                    self.put_i32(opening + field::Opening_holdFrames, 0);
                    self.put_i32(
                        opening + field::Opening_step,
                        self.i32(opening + field::Opening_step).wrapping_add(1),
                    );
                }
            }
            6 => {
                self.put_i32(
                    opening + field::Opening_brightness,
                    self.i32(opening + field::Opening_brightness)
                        .wrapping_sub(1),
                );
                if self.i32(opening + field::Opening_brightness) <= 0 {
                    self.put_i32(opening + field::Opening_brightness, 0);
                    self.put_i32(
                        opening + field::Opening_step,
                        self.i32(opening + field::Opening_step).wrapping_add(1),
                    );
                }
            }
            7 => {
                self.put_i32(
                    opening + field::Opening_brightness,
                    self.i32(opening + field::Opening_brightness)
                        .wrapping_add(1),
                );
                if self.i32(opening + field::Opening_brightness) > 29 {
                    self.put_i32(
                        opening + field::Opening_step,
                        self.i32(opening + field::Opening_step).wrapping_add(1),
                    );
                }
                if (self.u32(data::buttonsPressed) & ((8 | 8192) as u32)) != 0 {
                    self.put_i32(opening + field::Opening_step, 9);
                }
            }
            8 => {
                self.put_i32(
                    opening + field::Opening_holdFrames,
                    self.i32(opening + field::Opening_holdFrames)
                        .wrapping_add(1),
                );
                if self.i32(opening + field::Opening_holdFrames) > 89 {
                    self.put_i32(opening + field::Opening_holdFrames, 0);
                    self.put_i32(
                        opening + field::Opening_step,
                        self.i32(opening + field::Opening_step).wrapping_add(1),
                    );
                }
                if (self.u32(data::buttonsPressed) & ((8 | 8192) as u32)) != 0 {
                    self.put_i32(opening + field::Opening_step, 9);
                }
            }
            9 => {
                self.put_i32(
                    opening + field::Opening_brightness,
                    self.i32(opening + field::Opening_brightness)
                        .wrapping_sub(1),
                );
                if self.i32(opening + field::Opening_brightness) <= 0 {
                    self.put_i32(opening + field::Opening_brightness, 0);
                    self.put_i32(
                        opening + field::Opening_step,
                        self.i32(opening + field::Opening_step).wrapping_add(1),
                    );
                }
            }
            10 => {
                self.put_i8(data::movieRequest, 1);
                self.put_i32(
                    opening + field::Opening_step,
                    self.i32(opening + field::Opening_step).wrapping_add(1),
                );
            }
            11 => {
                if !(self.i16(data::movieBusy) != 0) {
                    self.put_i32(opening + field::Opening_step, 12);
                }
            }
            12 => {
                self.setFadeState(0x40000000);
                self.freeTextureGroup(data::openingTextures);
                self.put_i32(self.i32(opening + field::Opening_next), 2);
                self.endTask(task);
                return;
            }
            _ => {}
        }
        self.drawOpening(opening);
    }
    pub(crate) fn drawOpening(&self, opening: i32) {
        let mut alpha: i32 = 0;
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(16);
        match self.i32(opening + field::Opening_step) {
            0 | 1 | 2 | 3 => {}
            4 | 5 | 6 => {
                alpha = (255.0f32
                    * ((self.i32(opening + field::Opening_brightness) as f32) / 30.0f32))
                    as i32;
                self.drawSprite(
                    0,
                    0,
                    0,
                    480,
                    272,
                    0,
                    0,
                    480,
                    272,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            }
            7 | 8 | 9 => {
                alpha = (255.0f32
                    * ((self.i32(opening + field::Opening_brightness) as f32) / 30.0f32))
                    as i32;
                self.drawSprite(
                    0,
                    0,
                    0,
                    480,
                    272,
                    0,
                    240,
                    480,
                    272,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            }
            10 | 11 => {}
            _ => {}
        }
    }
}
