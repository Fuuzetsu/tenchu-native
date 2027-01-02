use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startNarration(&self, done: i32) {
        let mut screen: i32 = 0;
        let story: i32 = data::currentStage + field::MissionStage_narration;
        if (self.u16(story + field::Narration_length) as i32) == 0 {
            self.put_i32(done, 1);
            return;
        }
        screen = self.createTask(
            data::updateNarration,
            0x3a98,
            104,
            1,
            2,
            data::narrationName,
            0,
            0,
            0,
        );
        self.put_i32(screen + field::NarrationScreen_done, done);
        self.put_i32(self.i32(screen + field::NarrationScreen_done), 0);
        self.put_f32(screen + field::NarrationScreen_brightness, 255.0f32);
        self.resetEffects();
        self.startEffects();
        match self.i8(story + field::Narration_effect) as i32 {
            0 => {}
            1 => {
                self.createEffect(115, 0, 0, 0, 0);
            }
            2 => {
                self.createEffect(114, 0, 0, 0, 0);
            }
            3 => {
                self.createEffect(116, 0, 0, 0, 0);
            }
            _ => {}
        }
    }
    pub(crate) fn updateNarration(&self, task: i32) {
        let mut index: i32 = 0;
        let screen: i32 = task;
        let story: i32 = data::currentStage + field::MissionStage_narration;
        let mut choice1 = self.i32(screen + field::NarrationScreen_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    index = self.i32(
                        data::narrationBackgrounds
                            + (self.i8(story + field::Narration_background) as i32) * 4,
                    );
                    self.put_i32(screen + field::NarrationScreen_loaded, 0);
                    self.loadTexture(
                        71,
                        data::narrationArchive,
                        self.i32(
                            (data::narrationTextures + index * 16) + field::TextureEntry_offset,
                        ),
                        self.i32((data::narrationTextures + index * 16) + field::TextureEntry_size),
                        0,
                        screen + field::NarrationScreen_loaded,
                    );
                    self.put_i32(
                        screen + field::NarrationScreen_step,
                        self.i32(screen + field::NarrationScreen_step)
                            .wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.i32(screen + field::NarrationScreen_loaded) != 0 {
                        self.put_i32(
                            screen + field::NarrationScreen_step,
                            self.i32(screen + field::NarrationScreen_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    self.put_i32(screen + field::NarrationScreen_loaded, 0);
                    self.loadTexture(
                        74,
                        data::narrationArchive,
                        self.i32((data::narrationTextures + 320) + field::TextureEntry_offset),
                        self.i32((data::narrationTextures + 320) + field::TextureEntry_size),
                        0,
                        screen + field::NarrationScreen_loaded,
                    );
                    self.put_i32(
                        screen + field::NarrationScreen_step,
                        self.i32(screen + field::NarrationScreen_step)
                            .wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.i32(screen + field::NarrationScreen_loaded) != 0 {
                        self.put_i32(
                            screen + field::NarrationScreen_step,
                            self.i32(screen + field::NarrationScreen_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    if !(self.i8(story + field::Narration_overlay) != 0) {
                        self.put_i32(screen + field::NarrationScreen_step, 100);
                        break 'cases1;
                    }
                    index = (self.i8(story + field::Narration_overlay) as i32) + 16;
                    self.put_i32(screen + field::NarrationScreen_loaded, 0);
                    self.loadTexture(
                        72,
                        data::narrationArchive,
                        self.i32(
                            (data::narrationTextures + index * 16) + field::TextureEntry_offset,
                        ),
                        self.i32((data::narrationTextures + index * 16) + field::TextureEntry_size),
                        0,
                        screen + field::NarrationScreen_loaded,
                    );
                    self.put_i32(
                        screen + field::NarrationScreen_step,
                        self.i32(screen + field::NarrationScreen_step)
                            .wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.i32(screen + field::NarrationScreen_loaded) != 0 {
                        self.put_i32(screen + field::NarrationScreen_step, 100);
                    }
                    break 'cases1;
                }
                100 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        screen + field::NarrationScreen_step,
                        self.i32(screen + field::NarrationScreen_step)
                            .wrapping_add(1),
                    );
                    if self.strcmp(
                        self.i32(
                            data::narrationTracks
                                + (self.i8(story + field::Narration_music) as i32) * 4,
                        ),
                        0x1fdfb8,
                    ) != 0
                    {
                        self.startMusic(
                            self.i32(
                                data::narrationTracks
                                    + (self.i8(story + field::Narration_music) as i32) * 4,
                            ),
                            0,
                        );
                    }
                    break 'cases1;
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(
                            screen + field::NarrationScreen_step,
                            self.i32(screen + field::NarrationScreen_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                102 => {
                    if self.i32(screen + field::NarrationScreen_timer) > 10 {
                        self.put_i32(screen + field::NarrationScreen_timer, 0);
                        self.put_i32(
                            screen + field::NarrationScreen_step,
                            self.i32(screen + field::NarrationScreen_step)
                                .wrapping_add(1),
                        );
                    } else {
                        self.put_i32(
                            screen + field::NarrationScreen_timer,
                            self.i32(screen + field::NarrationScreen_timer)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                103 => {
                    if self.f32(screen + field::NarrationScreen_brightness) < 64.0f32 {
                        self.put_f32(screen + field::NarrationScreen_brightness, 64.0f32);
                        self.put_i32(screen + field::NarrationScreen_step, 200);
                    } else {
                        {
                            let place = screen + field::NarrationScreen_brightness;
                            self.put_f32(place, self.f32(place) - 8.0f32);
                        };
                    }
                    break 'cases1;
                }
                200 => {
                    self.put_i32(screen + field::NarrationScreen_step, 300);
                    break 'cases1;
                }
                300 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            screen + field::NarrationScreen_paused,
                            1 - self.i32(screen + field::NarrationScreen_paused),
                        );
                        self.playSound(23, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((8 | 0x4000) as u32)) != 0 {
                        self.put_i32(screen + field::NarrationScreen_step, 500);
                        self.playSound(22, 4095, 4095);
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 256)
                        != 0
                    {
                        if {
                            let place = screen + field::NarrationScreen_scroll;
                            let changed = self.put_f32(place, self.f32(place) - 10.0f32);
                            changed
                        } < 0.0f32
                        {
                            self.put_f32(screen + field::NarrationScreen_scroll, 0.0f32);
                        }
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 512)
                        != 0
                    {
                        {
                            let place = screen + field::NarrationScreen_scroll;
                            self.put_f32(place, self.f32(place) + 10.0f32);
                        };
                    } else if !(self.i32(screen + field::NarrationScreen_paused) != 0) {
                        {
                            let place = screen + field::NarrationScreen_scroll;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + ((((self.i8(story + field::Narration_speed) as i32) + 1)
                                        as f32)
                                        * 0.25f32),
                            );
                        };
                    }
                    if (self.u32(data::buttonsPressed) & ((256 | 512) as u32)) != 0 {
                        self.playSound(43, 4095, 4095);
                    }
                    if self.i32(screen + field::NarrationScreen_finished) != 0 {
                        self.put_i32(screen + field::NarrationScreen_step, 400);
                    }
                    break 'cases1;
                }
                400 => {
                    self.put_i32(screen + field::NarrationScreen_step, 500);
                    break 'cases1;
                }
                500 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        screen + field::NarrationScreen_step,
                        self.i32(screen + field::NarrationScreen_step)
                            .wrapping_add(1),
                    );
                    self.stopMusic(1);
                    break 'cases1;
                }
                501 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(screen + field::NarrationScreen_step, 999);
                    }
                    break 'cases1;
                }
                999 => {
                    self.stopEffects();
                    self.freeTexture(71);
                    self.freeTexture(72);
                    self.freeTexture(73);
                    self.freeTexture(74);
                    self.put_i32(self.i32(screen + field::NarrationScreen_done), 1);
                    self.endTask(task);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawNarration(screen);
    }
    pub(crate) fn drawNarration(&self, screen: i32) {
        let mut color: u32 = 0;
        let story: i32 = data::currentStage + field::MissionStage_narration;
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if (self.i8(story + field::Narration_background) as i32) < 9 {
            color = 0xffffffff;
        } else {
            color = ((0xff000000
                | ((self.f32(screen + field::NarrationScreen_brightness) as i32).wrapping_shl(16)
                    as u32))
                | ((self.f32(screen + field::NarrationScreen_brightness) as i32).wrapping_shl(8)
                    as u32))
                | ((self.f32(screen + field::NarrationScreen_brightness) as i32) as u32)
        }
        color = color
            & (self.u32(
                data::narrationTints + (self.i8(story + field::Narration_background) as i32) * 4,
            ) | 0xff000000);
        self.bindTexture(71);
        self.drawSprite(0, 0, 1, 480, 272, 0, 0, 480, 272, color);
        self.bindTexture(72);
        self.drawSprite(0, 0, 1, 480, 272, 0, 0, 480, 272, 0xffffffff);
        if self.i32(screen + field::NarrationScreen_step) == 300 {
            self.put_i32(
                screen + field::NarrationScreen_finished,
                self.drawNarrationText(
                    0.0f32,
                    0.0f32,
                    self.f32(screen + field::NarrationScreen_scroll),
                    story,
                    1.0f32,
                ),
            );
        }
        if !((self.u32(data::missionRules) & 1) != 0) && !((self.u32(data::missionRules) & 16) != 0)
        {
            self.drawSpriteList(data::narrationControls, 0, 8, 0);
        }
        if self.i32(screen + field::NarrationScreen_paused) != 0 {
            self.put_i32(
                screen + field::NarrationScreen_alpha,
                (if (255.0f32 * self.f32(screen + field::NarrationScreen_phase).sin()) < 0.0f32 {
                    -(255.0f32 * self.f32(screen + field::NarrationScreen_phase).sin())
                } else {
                    255.0f32 * self.f32(screen + field::NarrationScreen_phase).sin()
                }) as i32,
            );
            self.put_f32(
                screen + field::NarrationScreen_phase,
                self.wrapAngle(
                    self.f32(screen + field::NarrationScreen_phase)
                        + (4.0f32 * 0.01745329238474369f32),
                ),
            );
            self.bindTexture(74);
            self.drawSprite(
                192,
                218,
                1,
                32,
                32,
                128,
                0,
                32,
                32,
                (self
                    .i32(screen + field::NarrationScreen_alpha)
                    .wrapping_shl(24)
                    | 0xffffff) as u32,
            );
            self.drawSprite(
                224,
                226,
                1,
                64,
                16,
                0,
                32,
                64,
                16,
                (self
                    .i32(screen + field::NarrationScreen_alpha)
                    .wrapping_shl(24)
                    | 0xffffff) as u32,
            );
        }
        self.resetFont();
    }
    pub(crate) fn drawNarrationText(
        &self,
        x: f32,
        y: f32,
        mut scroll: f32,
        story: i32,
        scale: f32,
    ) -> i32 {
        let mut i: i32 = 0;
        let mut alpha: i32 = 0;
        let margin: f32 = 16.0f32 * scale;
        let fade: f32 = 64.0f32 * scale;
        let mut red: i32 = 0;
        let mut green: i32 = 0;
        let mut blue: i32 = 0;
        let mut shadow: i32 = 0;
        let size: f32 = 16.0f32 * scale;
        let width: f32 = 480.0f32 * scale;
        let top: f32 = 24.0f32 * scale;
        scroll = scroll * scale;
        match self.i8(story + field::Narration_color) as i32 {
            0 => {
                blue = 255;
                green = 255;
                red = 255;
                shadow = 0;
            }
            1 => {
                blue = 0;
                green = 0;
                red = 0;
                shadow = 255;
            }
            2 => {
                blue = 26;
                green = 26;
                red = 255;
                shadow = 0;
            }
            3 => {
                blue = 255;
                green = 60;
                red = 20;
                shadow = 0;
            }
            4 => {
                blue = 26;
                green = 201;
                red = 255;
                shadow = 0;
            }
            5 => {
                blue = 41;
                green = 204;
                red = 0;
                shadow = 0;
            }
            _ => {}
        }
        self.setFontSize(size as i32, size as i32);
        if self.language != crate::Language::Japanese {
            return self.draw_localized_narration(
                story,
                [x, y],
                scale,
                scroll,
                [red as u32, green as u32, blue as u32, shadow as u32],
            );
        }
        i = 0;
        'cycle2: while i < (self.u16(story + field::Narration_length) as i32) {
            alpha = 255;
            if ((scroll - margin) < 0.0f32) || (scroll > ((width - size) - margin)) {
                alpha = 0;
            } else if (scroll - margin) < fade {
                alpha = (255.0f32 * ((scroll - margin) / fade)) as i32;
            } else if scroll > (((width - size) - margin) - fade) {
                alpha = (255.0f32
                    * (1.0f32 - ((scroll - (((width - size) - margin) - fade)) / fade)))
                    as i32;
            }
            self.setFontColor(
                (alpha & 255) as u32,
                (shadow & 255) as u32,
                (shadow & 255) as u32,
                (shadow & 255) as u32,
            );
            if (self.i8(story + field::Narration_shadow) != 0) && (alpha != 0) {
                self.drawText(
                    (x + scroll) + 1.0f32,
                    (y + top) + 1.0f32,
                    (story + field::Narration_text) + i * 2,
                    12,
                    1,
                    0,
                );
            }
            self.setFontColor(
                (alpha & 255) as u32,
                (blue & 255) as u32,
                (green & 255) as u32,
                (red & 255) as u32,
            );
            i = i + self.drawText(
                x + scroll,
                y + top,
                (story + field::Narration_text) + i * 2,
                12,
                1,
                0,
            );
            scroll = scroll - (24.0f32 * scale);
        }
        ((scroll + (32.0f32 * scale)) > (width - size)) as i32
    }
}
