use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initNarrationSetup(&self, menu: i32) {
        let mut i: i32 = 0;
        let mut s: i32 = 0;
        let mut s2: i32 = 0;
        let mut s3: i32 = 0;
        let mut s4: i32 = 0;
        let mut s5: i32 = 0;
        let mut s6: i32 = 0;
        let mut s7: i32 = 0;
        let mut s8: i32 = 0;
        let mut s9: i32 = 0;
        let story: i32 = data::currentStage + field::MissionStage_narration;
        self.memset(menu, 0, 9004);
        i = 0;
        'cycle1: while i < 5 {
            s = data::storyPreview + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_preview) + i * 96,
                self.i32(s + field::Sprite_x) as f32,
                self.i32(s + field::Sprite_y) as f32,
                self.i32(s + field::Sprite_width) as f32,
                self.i32(s + field::Sprite_height) as f32,
                255.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_preview) + i * 96,
                self.f32(s + field::Sprite_u),
                self.f32(s + field::Sprite_v),
                self.f32(s + field::Sprite_du),
                self.f32(s + field::Sprite_dv),
                self.u32(s + field::Sprite_color),
                self.i16(s + field::Sprite_texture) as i32,
                self.i16(s + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        self.put_i32(
            ((menu + field::NarrationSetup_preview) + 96) + field::SpriteTween_texture,
            self.i32(
                data::narrationBackgrounds
                    + (self.i8(story + field::Narration_background) as i32) * 4,
            ),
        );
        self.put_u32(
            ((menu + field::NarrationSetup_preview) + 96) + field::SpriteTween_color,
            self.u32(
                data::narrationTints + (self.i8(story + field::Narration_background) as i32) * 4,
            ) | 0xff000000,
        );
        self.put_i32(
            ((menu + field::NarrationSetup_preview) + 192) + field::SpriteTween_texture,
            (self.i8(story + field::Narration_overlay) as i32) - 1,
        );
        self.put_i32(
            ((menu + field::NarrationSetup_preview) + 288) + field::SpriteTween_texture,
            (self.i8(story + field::Narration_effect) as i32) - 1,
        );
        self.put_i32(
            menu + field::NarrationSetup_music,
            self.i8(story + field::Narration_music) as i32,
        );
        i = 0;
        'cycle2: while i < 9 {
            s2 = data::storyBackgrounds + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_backgrounds) + i * 96,
                self.i32(s2 + field::Sprite_x) as f32,
                self.i32(s2 + field::Sprite_y) as f32,
                self.i32(s2 + field::Sprite_width) as f32,
                self.i32(s2 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_backgrounds) + i * 96,
                self.f32(s2 + field::Sprite_u),
                self.f32(s2 + field::Sprite_v),
                self.f32(s2 + field::Sprite_du),
                self.f32(s2 + field::Sprite_dv),
                self.u32(s2 + field::Sprite_color),
                self.i16(s2 + field::Sprite_texture) as i32,
                self.i16(s2 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 9 {
            s3 = data::storyOverlays + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_overlays) + i * 96,
                self.i32(s3 + field::Sprite_x) as f32,
                self.i32(s3 + field::Sprite_y) as f32,
                self.i32(s3 + field::Sprite_width) as f32,
                self.i32(s3 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_overlays) + i * 96,
                self.f32(s3 + field::Sprite_u),
                self.f32(s3 + field::Sprite_v),
                self.f32(s3 + field::Sprite_du),
                self.f32(s3 + field::Sprite_dv),
                self.u32(s3 + field::Sprite_color),
                self.i16(s3 + field::Sprite_texture) as i32,
                self.i16(s3 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle4: while i < 9 {
            s4 = data::storyEffects + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_effects) + i * 96,
                self.i32(s4 + field::Sprite_x) as f32,
                self.i32(s4 + field::Sprite_y) as f32,
                self.i32(s4 + field::Sprite_width) as f32,
                self.i32(s4 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_effects) + i * 96,
                self.f32(s4 + field::Sprite_u),
                self.f32(s4 + field::Sprite_v),
                self.f32(s4 + field::Sprite_du),
                self.f32(s4 + field::Sprite_dv),
                self.u32(s4 + field::Sprite_color),
                self.i16(s4 + field::Sprite_texture) as i32,
                self.i16(s4 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle5: while i < 13 {
            s5 = data::storyPlaylist + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_playlist) + i * 96,
                self.i32(s5 + field::Sprite_x) as f32,
                self.i32(s5 + field::Sprite_y) as f32,
                self.i32(s5 + field::Sprite_width) as f32,
                self.i32(s5 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_playlist) + i * 96,
                self.f32(s5 + field::Sprite_u),
                self.f32(s5 + field::Sprite_v),
                self.f32(s5 + field::Sprite_du),
                self.f32(s5 + field::Sprite_dv),
                self.u32(s5 + field::Sprite_color),
                self.i16(s5 + field::Sprite_texture) as i32,
                self.i16(s5 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle6: while i < 11 {
            s6 = data::storyLabels + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_labels) + i * 96,
                self.i32(s6 + field::Sprite_x) as f32,
                self.i32(s6 + field::Sprite_y) as f32,
                self.i32(s6 + field::Sprite_width) as f32,
                self.i32(s6 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_labels) + i * 96,
                self.f32(s6 + field::Sprite_u),
                self.f32(s6 + field::Sprite_v),
                self.f32(s6 + field::Sprite_du),
                self.f32(s6 + field::Sprite_dv),
                self.u32(s6 + field::Sprite_color),
                self.i16(s6 + field::Sprite_texture) as i32,
                self.i16(s6 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle7: while i < 16 {
            s7 = data::storyPalette + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_palette) + i * 96,
                self.i32(s7 + field::Sprite_x) as f32,
                self.i32(s7 + field::Sprite_y) as f32,
                self.i32(s7 + field::Sprite_width) as f32,
                self.i32(s7 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_palette) + i * 96,
                self.f32(s7 + field::Sprite_u),
                self.f32(s7 + field::Sprite_v),
                self.f32(s7 + field::Sprite_du),
                self.f32(s7 + field::Sprite_dv),
                self.u32(s7 + field::Sprite_color),
                self.i16(s7 + field::Sprite_texture) as i32,
                self.i16(s7 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle8: while i < 4 {
            s8 = data::storySpeed + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_speed) + i * 96,
                self.i32(s8 + field::Sprite_x) as f32,
                self.i32(s8 + field::Sprite_y) as f32,
                self.i32(s8 + field::Sprite_width) as f32,
                self.i32(s8 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_speed) + i * 96,
                self.f32(s8 + field::Sprite_u),
                self.f32(s8 + field::Sprite_v),
                self.f32(s8 + field::Sprite_du),
                self.f32(s8 + field::Sprite_dv),
                self.u32(s8 + field::Sprite_color),
                self.i16(s8 + field::Sprite_texture) as i32,
                self.i16(s8 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle9: while i < 15 {
            s9 = data::storyTabs + i * 48;
            self.initSpriteTween(
                (menu + field::NarrationSetup_tabs) + i * 96,
                self.i32(s9 + field::Sprite_x) as f32,
                self.i32(s9 + field::Sprite_y) as f32,
                self.i32(s9 + field::Sprite_width) as f32,
                self.i32(s9 + field::Sprite_height) as f32,
                0.0f32,
            );
            self.setTweenImage(
                (menu + field::NarrationSetup_tabs) + i * 96,
                self.f32(s9 + field::Sprite_u),
                self.f32(s9 + field::Sprite_v),
                self.f32(s9 + field::Sprite_du),
                self.f32(s9 + field::Sprite_dv),
                self.u32(s9 + field::Sprite_color),
                self.i16(s9 + field::Sprite_texture) as i32,
                self.i16(s9 + field::Sprite_blend) as i32,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn updateNarrationSetup(&self, menu: i32) -> i32 {
        let mut i: i32 = 0;
        let mut sprite: i32 = 0;
        let mut sprite2: i32 = 0;
        let mut sprite3: i32 = 0;
        let mut sprite4: i32 = 0;
        let mut sprite5: i32 = 0;
        let mut sprite6: i32 = 0;
        let mut sprite7: i32 = 0;
        let mut sprite8: i32 = 0;
        let mut sprite9: i32 = 0;
        let mut sprite10: i32 = 0;
        let mut sprite11: i32 = 0;
        let story: i32 = data::currentStage + field::MissionStage_narration;
        let mut vertical: i32 = 0;
        let mut horizontal: i32 = 0;
        self.put_i32(menu + field::NarrationSetup_musicDuration, 3);
        if self.i32(menu + field::NarrationSetup_playing) != 0 {
            match self.i32(menu + field::NarrationSetup_playbackStep) {
                0 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::NarrationSetup_playbackStep,
                        self.i32(menu + field::NarrationSetup_playbackStep)
                            .wrapping_add(1),
                    );
                    self.stopMusic(1);
                }
                1 => {
                    if self.fadeFinished() != 0 {
                        self.startNarration(menu + field::NarrationSetup_previewDone);
                        self.put_i32(
                            menu + field::NarrationSetup_playbackStep,
                            self.i32(menu + field::NarrationSetup_playbackStep)
                                .wrapping_add(1),
                        );
                    }
                }
                2 => {
                    if self.i32(menu + field::NarrationSetup_previewDone) == 1 {
                        self.put_i32(
                            menu + field::NarrationSetup_playbackStep,
                            self.i32(menu + field::NarrationSetup_playbackStep)
                                .wrapping_add(1),
                        );
                    }
                    return 2;
                }
                3 => {
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        menu + field::NarrationSetup_playbackStep,
                        self.i32(menu + field::NarrationSetup_playbackStep)
                            .wrapping_add(1),
                    );
                    self.startMusic(data::setupTrack, 0);
                }
                4 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(menu + field::NarrationSetup_playing, 0);
                    }
                }
                _ => {}
            }
            return 0;
        }
        if self.i32(menu + field::NarrationSetup_editing) != 0 {
            if self.updateKeyboard() != 0 {
                self.put_i32(menu + field::NarrationSetup_editing, 0);
                self.put_i32(menu + field::NarrationSetup_step, 11);
            }
            return 2;
        }
        if self.i32(menu + field::NarrationSetup_help) != 0 {
            if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                self.put_i32(menu + field::NarrationSetup_help, 0);
                self.put_i32(menu + field::NarrationSetup_helpScroll, 0);
                self.playSound(84, 4095, 4095);
            } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 16) != 0 {
                self.put_i32(
                    menu + field::NarrationSetup_helpScroll,
                    if (self.i32(menu + field::NarrationSetup_helpScroll) - 8) > 0 {
                        self.i32(menu + field::NarrationSetup_helpScroll) - 8
                    } else {
                        0
                    },
                );
            } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 64) != 0 {
                self.put_i32(
                    menu + field::NarrationSetup_helpScroll,
                    if (self.i32(menu + field::NarrationSetup_helpScroll) + 8) < 160 {
                        self.i32(menu + field::NarrationSetup_helpScroll) + 8
                    } else {
                        160
                    },
                );
            }
            return 0;
        }
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            vertical = vertical.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            vertical = vertical.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            horizontal = horizontal.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            horizontal = horizontal.wrapping_add(1);
        }
        if (self.u32(data::buttonsPressed) & 8) != 0 {
            self.put_i32(menu + field::NarrationSetup_step, 0);
            self.playSound(22, 4095, 4095);
            return 3;
        }
        if (self.u32(data::buttonsPressed) & 4096) != 0 {
            self.put_i32(menu + field::NarrationSetup_playing, 1);
            self.put_i32(menu + field::NarrationSetup_playbackStep, 0);
            self.playSound(20, 4095, 4095);
            return 0;
        }
        if (self.u32(data::buttonsPressed) & 1) != 0 {
            self.put_i32(menu + field::NarrationSetup_help, 1);
            self.playSound(85, 4095, 4095);
            return 0;
        }
        let mut choice2 = self.i32(menu + field::NarrationSetup_step);
        'cases2: loop {
            match choice2 {
                0 => {
                    i = 0;
                    'cycle3: while i < 5 {
                        if i < self.i32(menu + field::NarrationSetup_selection) {
                            sprite = data::storyPreview + i * 48;
                            self.moveSpriteTween(
                                (menu + field::NarrationSetup_preview) + i * 96,
                                self.i32(sprite + field::Sprite_x) as f32,
                                self.i32(sprite + field::Sprite_y) as f32,
                                self.i32(sprite + field::Sprite_width) as f32,
                                self.i32(sprite + field::Sprite_height) as f32,
                                128.0f32,
                                4,
                            );
                        } else if i == self.i32(menu + field::NarrationSetup_selection) {
                            sprite2 = data::storyFocused + i * 48;
                            self.moveSpriteTween(
                                (menu + field::NarrationSetup_preview) + i * 96,
                                self.i32(sprite2 + field::Sprite_x) as f32,
                                self.i32(sprite2 + field::Sprite_y) as f32,
                                self.i32(sprite2 + field::Sprite_width) as f32,
                                self.i32(sprite2 + field::Sprite_height) as f32,
                                255.0f32,
                                4,
                            );
                        } else {
                            sprite3 = data::storyBelow + i * 48;
                            self.moveSpriteTween(
                                (menu + field::NarrationSetup_preview) + i * 96,
                                self.i32(sprite3 + field::Sprite_x) as f32,
                                self.i32(sprite3 + field::Sprite_y) as f32,
                                self.i32(sprite3 + field::Sprite_width) as f32,
                                self.i32(sprite3 + field::Sprite_height) as f32,
                                128.0f32,
                                4,
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle4: while i < 15 {
                        sprite4 = data::storyTabs + i * 48;
                        self.moveSpriteTween(
                            (menu + field::NarrationSetup_tabs) + i * 96,
                            self.i32(sprite4 + field::Sprite_x) as f32,
                            self.i32(sprite4 + field::Sprite_y) as f32,
                            self.i32(sprite4 + field::Sprite_width) as f32,
                            self.i32(sprite4 + field::Sprite_height) as f32,
                            0.0f32,
                            4,
                        );
                        if i < self.i32(menu + field::NarrationSetup_selection) {
                            sprite5 = data::storyTabs + i * 48;
                            self.moveSpriteTween(
                                (menu + field::NarrationSetup_tabs) + i * 96,
                                self.i32(sprite5 + field::Sprite_x) as f32,
                                self.i32(sprite5 + field::Sprite_y) as f32,
                                self.i32(sprite5 + field::Sprite_width) as f32,
                                self.i32(sprite5 + field::Sprite_height) as f32,
                                128.0f32,
                                16,
                            );
                        } else if (i - 5) == self.i32(menu + field::NarrationSetup_selection) {
                            sprite6 = data::storyTabs + i * 48;
                            self.moveSpriteTween(
                                (menu + field::NarrationSetup_tabs) + i * 96,
                                self.i32(sprite6 + field::Sprite_x) as f32,
                                self.i32(sprite6 + field::Sprite_y) as f32,
                                self.i32(sprite6 + field::Sprite_width) as f32,
                                self.i32(sprite6 + field::Sprite_height) as f32,
                                255.0f32,
                                16,
                            );
                        } else if (i - 10) > self.i32(menu + field::NarrationSetup_selection) {
                            sprite7 = data::storyTabs + i * 48;
                            self.moveSpriteTween(
                                (menu + field::NarrationSetup_tabs) + i * 96,
                                self.i32(sprite7 + field::Sprite_x) as f32,
                                self.i32(sprite7 + field::Sprite_y) as f32,
                                self.i32(sprite7 + field::Sprite_width) as f32,
                                self.i32(sprite7 + field::Sprite_height) as f32,
                                128.0f32,
                                16,
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(menu + field::NarrationSetup_step, 1);
                    choice2 = 1;
                    continue 'cases2;
                }
                1 => {
                    if vertical != 0 {
                        self.put_i32(
                            menu + field::NarrationSetup_selection,
                            if (self.i32(menu + field::NarrationSetup_selection) + vertical) < 0 {
                                0
                            } else if (self.i32(menu + field::NarrationSetup_selection) + vertical)
                                > 4
                            {
                                4
                            } else {
                                self.i32(menu + field::NarrationSetup_selection) + vertical
                            },
                        );
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((32 | 8192) as u32)) != 0 {
                        i = 0;
                        'cycle5: while i < 5 {
                            if i < self.i32(menu + field::NarrationSetup_selection) {
                                sprite8 = data::storyEditAbove + i * 48;
                                self.moveSpriteTween(
                                    (menu + field::NarrationSetup_preview) + i * 96,
                                    self.i32(sprite8 + field::Sprite_x) as f32,
                                    self.i32(sprite8 + field::Sprite_y) as f32,
                                    self.i32(sprite8 + field::Sprite_width) as f32,
                                    self.i32(sprite8 + field::Sprite_height) as f32,
                                    128.0f32,
                                    4,
                                );
                            } else if i == self.i32(menu + field::NarrationSetup_selection) {
                                sprite9 = data::storyEditFocused + i * 48;
                                self.moveSpriteTween(
                                    (menu + field::NarrationSetup_preview) + i * 96,
                                    self.i32(sprite9 + field::Sprite_x) as f32,
                                    self.i32(sprite9 + field::Sprite_y) as f32,
                                    self.i32(sprite9 + field::Sprite_width) as f32,
                                    self.i32(sprite9 + field::Sprite_height) as f32,
                                    255.0f32,
                                    4,
                                );
                            } else {
                                sprite10 = data::storyEditBelow + i * 48;
                                self.moveSpriteTween(
                                    (menu + field::NarrationSetup_preview) + i * 96,
                                    self.i32(sprite10 + field::Sprite_x) as f32,
                                    self.i32(sprite10 + field::Sprite_y) as f32,
                                    self.i32(sprite10 + field::Sprite_width) as f32,
                                    self.i32(sprite10 + field::Sprite_height) as f32,
                                    128.0f32,
                                    4,
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                        i = 0;
                        'cycle6: while i < 15 {
                            sprite11 = data::storyTabs + i * 48;
                            self.moveSpriteTween(
                                (menu + field::NarrationSetup_tabs) + i * 96,
                                self.i32(sprite11 + field::Sprite_x) as f32,
                                self.i32(sprite11 + field::Sprite_y) as f32,
                                self.i32(sprite11 + field::Sprite_width) as f32,
                                self.i32(sprite11 + field::Sprite_height) as f32,
                                0.0f32,
                                4,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(
                            menu + field::NarrationSetup_step,
                            self.i32(menu + field::NarrationSetup_selection) + 2,
                        );
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((128 | 0x4000) as u32)) != 0 {
                        self.put_i32(menu + field::NarrationSetup_step, 19);
                        self.playSound(84, 4095, 4095);
                    }
                    break 'cases2;
                }
                2 => {
                    i = 0;
                    'cycle7: while i < 13 {
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_playlist) + i * 96,
                            255.0f32,
                            8,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(menu + field::NarrationSetup_step, 7);
                    choice2 = 7;
                    continue 'cases2;
                }
                7 => {
                    if vertical != 0 {
                        self.put_i32(
                            menu + field::NarrationSetup_music,
                            if (self.i32(menu + field::NarrationSetup_music) + vertical) < 0 {
                                (self.i32(menu + field::NarrationSetup_music) + vertical) + 26
                            } else if (self.i32(menu + field::NarrationSetup_music) + vertical) > 25
                            {
                                (self.i32(menu + field::NarrationSetup_music) + vertical) - 26
                            } else {
                                self.i32(menu + field::NarrationSetup_music) + vertical
                            },
                        );
                        self.put_i32(
                            menu + field::NarrationSetup_musicStep,
                            vertical * self.i32(menu + field::NarrationSetup_musicDuration),
                        );
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        i = 0;
                        'cycle8: while i < 13 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_playlist) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i8(
                            story + field::Narration_music,
                            self.i32(menu + field::NarrationSetup_music) as i8,
                        );
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((128 | 0x4000) as u32)) != 0 {
                        i = 0;
                        'cycle9: while i < 13 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_playlist) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(
                            menu + field::NarrationSetup_music,
                            self.i8(story + field::Narration_music) as i32,
                        );
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i32(menu + field::NarrationSetup_music, 0);
                        self.playSound(84, 4095, 4095);
                    }
                    break 'cases2;
                }
                3 => {
                    i = 0;
                    'cycle10: while i < 9 {
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_backgrounds) + i * 96,
                            255.0f32,
                            8,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(
                        menu + field::NarrationSetup_savedBackground,
                        self.i8(story + field::Narration_background) as i32,
                    );
                    self.put_i32(menu + field::NarrationSetup_step, 8);
                    choice2 = 8;
                    continue 'cases2;
                }
                8 => {
                    if vertical != 0 {
                        self.put_i8(
                            story + field::Narration_background,
                            (if ((self.i8(story + field::Narration_background) as i32) + vertical)
                                < 0
                            {
                                21
                            } else if ((self.i8(story + field::Narration_background) as i32)
                                + vertical)
                                > 21
                            {
                                0
                            } else {
                                (self.i8(story + field::Narration_background) as i32) + vertical
                            }) as i8,
                        );
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        i = 0;
                        'cycle11: while i < 9 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_backgrounds) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((128 | 0x4000) as u32)) != 0 {
                        i = 0;
                        'cycle12: while i < 9 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_backgrounds) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i8(
                            story + field::Narration_background,
                            self.i32(menu + field::NarrationSetup_savedBackground) as i8,
                        );
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i8(story + field::Narration_background, 0);
                        self.playSound(84, 4095, 4095);
                    }
                    self.put_i32(
                        ((menu + field::NarrationSetup_backgrounds) + 96)
                            + field::SpriteTween_texture,
                        self.i32(
                            data::narrationBackgrounds
                                + (if ((self.i8(story + field::Narration_background) as i32) - 1)
                                    < 0
                                {
                                    21
                                } else if ((self.i8(story + field::Narration_background) as i32)
                                    - 1)
                                    > 21
                                {
                                    0
                                } else {
                                    (self.i8(story + field::Narration_background) as i32) - 1
                                }) * 4,
                        ),
                    );
                    self.put_i32(
                        ((menu + field::NarrationSetup_preview) + 96) + field::SpriteTween_texture,
                        self.i32(
                            data::narrationBackgrounds
                                + (if (self.i8(story + field::Narration_background) as i32) < 0 {
                                    21
                                } else if (self.i8(story + field::Narration_background) as i32) > 21
                                {
                                    0
                                } else {
                                    self.i8(story + field::Narration_background) as i32
                                }) * 4,
                        ),
                    );
                    self.put_i32(
                        ((menu + field::NarrationSetup_backgrounds) + 0)
                            + field::SpriteTween_texture,
                        self.i32(
                            data::narrationBackgrounds
                                + (if ((self.i8(story + field::Narration_background) as i32) + 1)
                                    < 0
                                {
                                    21
                                } else if ((self.i8(story + field::Narration_background) as i32)
                                    + 1)
                                    > 21
                                {
                                    0
                                } else {
                                    (self.i8(story + field::Narration_background) as i32) + 1
                                }) * 4,
                        ),
                    );
                    self.put_u32(
                        ((menu + field::NarrationSetup_backgrounds) + 96)
                            + field::SpriteTween_color,
                        self.u32(
                            data::narrationTints
                                + (if ((self.i8(story + field::Narration_background) as i32) - 1)
                                    < 0
                                {
                                    21
                                } else if ((self.i8(story + field::Narration_background) as i32)
                                    - 1)
                                    > 21
                                {
                                    0
                                } else {
                                    (self.i8(story + field::Narration_background) as i32) - 1
                                }) * 4,
                        ) | 0x80000000,
                    );
                    self.put_u32(
                        ((menu + field::NarrationSetup_preview) + 96) + field::SpriteTween_color,
                        self.u32(
                            data::narrationTints
                                + (if (self.i8(story + field::Narration_background) as i32) < 0 {
                                    21
                                } else if (self.i8(story + field::Narration_background) as i32) > 21
                                {
                                    0
                                } else {
                                    self.i8(story + field::Narration_background) as i32
                                }) * 4,
                        ) | 0xff000000,
                    );
                    self.put_u32(
                        ((menu + field::NarrationSetup_backgrounds) + 0) + field::SpriteTween_color,
                        self.u32(
                            data::narrationTints
                                + (if ((self.i8(story + field::Narration_background) as i32) + 1)
                                    < 0
                                {
                                    21
                                } else if ((self.i8(story + field::Narration_background) as i32)
                                    + 1)
                                    > 21
                                {
                                    0
                                } else {
                                    (self.i8(story + field::Narration_background) as i32) + 1
                                }) * 4,
                        ) | 0x80000000,
                    );
                    break 'cases2;
                }
                4 => {
                    i = 0;
                    'cycle13: while i < 9 {
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_overlays) + i * 96,
                            255.0f32,
                            8,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(
                        menu + field::NarrationSetup_savedOverlay,
                        self.i8(story + field::Narration_overlay) as i32,
                    );
                    self.put_i32(menu + field::NarrationSetup_step, 9);
                    choice2 = 9;
                    continue 'cases2;
                }
                9 => {
                    if vertical != 0 {
                        self.put_i8(
                            story + field::Narration_overlay,
                            (if ((self.i8(story + field::Narration_overlay) as i32) + vertical) < 0
                            {
                                3
                            } else if ((self.i8(story + field::Narration_overlay) as i32)
                                + vertical)
                                > 3
                            {
                                0
                            } else {
                                (self.i8(story + field::Narration_overlay) as i32) + vertical
                            }) as i8,
                        );
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        i = 0;
                        'cycle14: while i < 9 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_overlays) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((128 | 0x4000) as u32)) != 0 {
                        i = 0;
                        'cycle15: while i < 9 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_overlays) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i8(
                            story + field::Narration_overlay,
                            self.i32(menu + field::NarrationSetup_savedOverlay) as i8,
                        );
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i8(story + field::Narration_overlay, 0);
                        self.playSound(84, 4095, 4095);
                    }
                    self.put_i32(
                        ((menu + field::NarrationSetup_overlays) + 96) + field::SpriteTween_texture,
                        (if ((self.i8(story + field::Narration_overlay) as i32) - 1) < 0 {
                            3
                        } else if ((self.i8(story + field::Narration_overlay) as i32) - 1) > 3 {
                            0
                        } else {
                            (self.i8(story + field::Narration_overlay) as i32) - 1
                        }) - 1,
                    );
                    self.put_i32(
                        ((menu + field::NarrationSetup_preview) + 192) + field::SpriteTween_texture,
                        (if (self.i8(story + field::Narration_overlay) as i32) < 0 {
                            3
                        } else if (self.i8(story + field::Narration_overlay) as i32) > 3 {
                            0
                        } else {
                            self.i8(story + field::Narration_overlay) as i32
                        }) - 1,
                    );
                    self.put_i32(
                        ((menu + field::NarrationSetup_overlays) + 0) + field::SpriteTween_texture,
                        (if ((self.i8(story + field::Narration_overlay) as i32) + 1) < 0 {
                            3
                        } else if ((self.i8(story + field::Narration_overlay) as i32) + 1) > 3 {
                            0
                        } else {
                            (self.i8(story + field::Narration_overlay) as i32) + 1
                        }) - 1,
                    );
                    break 'cases2;
                }
                5 => {
                    i = 0;
                    'cycle16: while i < 9 {
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_effects) + i * 96,
                            255.0f32,
                            8,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(
                        menu + field::NarrationSetup_savedEffect,
                        self.i8(story + field::Narration_effect) as i32,
                    );
                    self.put_i32(menu + field::NarrationSetup_step, 10);
                    choice2 = 10;
                    continue 'cases2;
                }
                10 => {
                    if vertical != 0 {
                        self.put_i8(
                            story + field::Narration_effect,
                            (if ((self.i8(story + field::Narration_effect) as i32) + vertical) < 0 {
                                3
                            } else if ((self.i8(story + field::Narration_effect) as i32) + vertical)
                                > 3
                            {
                                0
                            } else {
                                (self.i8(story + field::Narration_effect) as i32) + vertical
                            }) as i8,
                        );
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        i = 0;
                        'cycle17: while i < 9 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_effects) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((128 | 0x4000) as u32)) != 0 {
                        i = 0;
                        'cycle18: while i < 9 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_effects) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i8(
                            story + field::Narration_effect,
                            self.i32(menu + field::NarrationSetup_savedEffect) as i8,
                        );
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i8(story + field::Narration_effect, 0);
                        self.playSound(84, 4095, 4095);
                    }
                    self.put_i32(
                        ((menu + field::NarrationSetup_effects) + 96) + field::SpriteTween_texture,
                        (if ((self.i8(story + field::Narration_effect) as i32) - 1) < 0 {
                            3
                        } else if ((self.i8(story + field::Narration_effect) as i32) - 1) > 3 {
                            0
                        } else {
                            (self.i8(story + field::Narration_effect) as i32) - 1
                        }) - 1,
                    );
                    self.put_i32(
                        ((menu + field::NarrationSetup_preview) + 288) + field::SpriteTween_texture,
                        (if (self.i8(story + field::Narration_effect) as i32) < 0 {
                            3
                        } else if (self.i8(story + field::Narration_effect) as i32) > 3 {
                            0
                        } else {
                            self.i8(story + field::Narration_effect) as i32
                        }) - 1,
                    );
                    self.put_i32(
                        ((menu + field::NarrationSetup_effects) + 0) + field::SpriteTween_texture,
                        (if ((self.i8(story + field::Narration_effect) as i32) + 1) < 0 {
                            3
                        } else if ((self.i8(story + field::Narration_effect) as i32) + 1) > 3 {
                            0
                        } else {
                            (self.i8(story + field::Narration_effect) as i32) + 1
                        }) - 1,
                    );
                    break 'cases2;
                }
                6 => {
                    i = 0;
                    'cycle19: while i < 11 {
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_labels) + i * 96,
                            255.0f32,
                            8,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(menu + field::NarrationSetup_step, 11);
                    choice2 = 11;
                    continue 'cases2;
                }
                11 => {
                    if vertical != 0 {
                        self.put_i32(
                            menu + field::NarrationSetup_textOption,
                            if (self.i32(menu + field::NarrationSetup_textOption) + vertical) < 0 {
                                0
                            } else if (self.i32(menu + field::NarrationSetup_textOption) + vertical)
                                > 2
                            {
                                2
                            } else {
                                self.i32(menu + field::NarrationSetup_textOption) + vertical
                            },
                        );
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            menu + field::NarrationSetup_step,
                            15 + self.i32(menu + field::NarrationSetup_textOption),
                        );
                        match self.i32(menu + field::NarrationSetup_textOption) {
                            0 => {
                                self.startKeyboard(
                                    story + field::Narration_text,
                                    story + field::Narration_length,
                                    720,
                                    0,
                                );
                                self.put_i32(menu + field::NarrationSetup_editing, 1);
                            }
                            1 => {
                                self.put_i32(
                                    menu + field::NarrationSetup_savedSetting,
                                    self.i8(story + field::Narration_color) as i32,
                                );
                                self.put_i32(
                                    menu + field::NarrationSetup_savedShadow,
                                    self.i8(story + field::Narration_shadow) as i32,
                                );
                                self.fadeSpriteTween(
                                    (menu + field::NarrationSetup_labels) + 480,
                                    0.0f32,
                                    8,
                                );
                                self.fadeSpriteTween(
                                    (menu + field::NarrationSetup_labels) + 576,
                                    0.0f32,
                                    8,
                                );
                                i = 0;
                                'cycle21: while i < 16 {
                                    self.fadeSpriteTween(
                                        (menu + field::NarrationSetup_palette) + i * 96,
                                        255.0f32,
                                        8,
                                    );
                                    i = i.wrapping_add(1);
                                }
                            }
                            2 => {
                                self.put_i32(
                                    menu + field::NarrationSetup_savedSetting,
                                    self.i8(story + field::Narration_speed) as i32,
                                );
                                self.fadeSpriteTween(
                                    (menu + field::NarrationSetup_labels) + 480,
                                    0.0f32,
                                    8,
                                );
                                self.fadeSpriteTween(
                                    (menu + field::NarrationSetup_labels) + 576,
                                    0.0f32,
                                    8,
                                );
                                i = 0;
                                'cycle22: while i < 4 {
                                    self.fadeSpriteTween(
                                        (menu + field::NarrationSetup_speed) + i * 96,
                                        255.0f32,
                                        8,
                                    );
                                    i = i.wrapping_add(1);
                                }
                            }
                            _ => {}
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((128 | 0x4000) as u32)) != 0 {
                        i = 0;
                        'cycle23: while i < 11 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_labels) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::NarrationSetup_step, 0);
                        self.playSound(84, 4095, 4095);
                    }
                    self.put_f32(
                        ((menu + field::NarrationSetup_labels) + 96) + field::SpriteTween_y,
                        self.put_f32(
                            ((menu + field::NarrationSetup_labels) + 96)
                                + field::SpriteTween_targetY,
                            (148 + (self.i32(menu + field::NarrationSetup_textOption) * 26)) as f32,
                        ),
                    );
                    self.put_u32(
                        ((menu + field::NarrationSetup_labels) + 192) + field::SpriteTween_color,
                        if self.i32(menu + field::NarrationSetup_textOption) == 0 {
                            0xffffffff
                        } else {
                            0xff9f9f9f
                        },
                    );
                    self.put_u32(
                        ((menu + field::NarrationSetup_labels) + 288) + field::SpriteTween_color,
                        if self.i32(menu + field::NarrationSetup_textOption) == 1 {
                            0xffffffff
                        } else {
                            0xff9f9f9f
                        },
                    );
                    self.put_u32(
                        ((menu + field::NarrationSetup_labels) + 384) + field::SpriteTween_color,
                        if self.i32(menu + field::NarrationSetup_textOption) == 2 {
                            0xffffffff
                        } else {
                            0xff9f9f9f
                        },
                    );
                    break 'cases2;
                }
                16 => {
                    if horizontal != 0 {
                        self.put_i8(
                            story + field::Narration_color,
                            (if ((self.i8(story + field::Narration_color) as i32) + horizontal) < 0
                            {
                                0
                            } else if ((self.i8(story + field::Narration_color) as i32)
                                + horizontal)
                                > 5
                            {
                                5
                            } else {
                                (self.i8(story + field::Narration_color) as i32) + horizontal
                            }) as i8,
                        );
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((16 | 64) as u32)) != 0 {
                        self.put_i8(
                            story + field::Narration_shadow,
                            (1 - (self.i8(story + field::Narration_shadow) as i32)) as i8,
                        );
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_labels) + 480,
                            255.0f32,
                            8,
                        );
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_labels) + 576,
                            255.0f32,
                            8,
                        );
                        i = 0;
                        'cycle24: while i < 16 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_palette) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::NarrationSetup_step, 11);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        if ((self.i8(story + field::Narration_color) as i32)
                            == self.i32(menu + field::NarrationSetup_savedSetting))
                            && ((self.i8(story + field::Narration_shadow) as i32)
                                == self.i32(menu + field::NarrationSetup_savedShadow))
                        {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_labels) + 480,
                                255.0f32,
                                8,
                            );
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_labels) + 576,
                                255.0f32,
                                8,
                            );
                            i = 0;
                            'cycle25: while i < 16 {
                                self.fadeSpriteTween(
                                    (menu + field::NarrationSetup_palette) + i * 96,
                                    0.0f32,
                                    8,
                                );
                                i = i.wrapping_add(1);
                            }
                            self.put_i32(menu + field::NarrationSetup_step, 11);
                        }
                        self.put_i8(
                            story + field::Narration_color,
                            self.i32(menu + field::NarrationSetup_savedSetting) as i8,
                        );
                        self.put_i8(
                            story + field::Narration_shadow,
                            self.i32(menu + field::NarrationSetup_savedShadow) as i8,
                        );
                        self.playSound(84, 4095, 4095);
                    }
                    i = 2;
                    'cycle26: while i < 14 {
                        self.put_u32(
                            ((menu + field::NarrationSetup_palette) + i * 96)
                                + field::SpriteTween_color,
                            if self.i8(story + field::Narration_shadow) != 0 {
                                0xffffffff
                            } else {
                                0xffffff
                            },
                        );
                        i = i + 2;
                    }
                    self.put_f32(
                        ((menu + field::NarrationSetup_palette) + 1344) + field::SpriteTween_x,
                        self.put_f32(
                            ((menu + field::NarrationSetup_palette) + 1344)
                                + field::SpriteTween_targetX,
                            (224 + ((self.i8(story + field::Narration_color) as i32) * 40)) as f32,
                        ),
                    );
                    self.put_f32(
                        ((menu + field::NarrationSetup_palette) + 1440) + field::SpriteTween_x,
                        self.put_f32(
                            ((menu + field::NarrationSetup_palette) + 1440)
                                + field::SpriteTween_targetX,
                            (224 + ((self.i8(story + field::Narration_color) as i32) * 40)) as f32,
                        ),
                    );
                    break 'cases2;
                }
                17 => {
                    if horizontal != 0 {
                        self.put_i32(menu + field::NarrationSetup_cursor, 2);
                        self.put_i8(
                            story + field::Narration_speed,
                            (if ((self.i8(story + field::Narration_speed) as i32) + horizontal) < 0
                            {
                                0
                            } else if ((self.i8(story + field::Narration_speed) as i32)
                                + horizontal)
                                > 15
                            {
                                15
                            } else {
                                (self.i8(story + field::Narration_speed) as i32) + horizontal
                            }) as i8,
                        );
                        self.playSound(76, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_labels) + 480,
                            255.0f32,
                            8,
                        );
                        self.fadeSpriteTween(
                            (menu + field::NarrationSetup_labels) + 576,
                            255.0f32,
                            8,
                        );
                        i = 0;
                        'cycle27: while i < 4 {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_speed) + i * 96,
                                0.0f32,
                                8,
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(menu + field::NarrationSetup_step, 11);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        if (self.i8(story + field::Narration_speed) as i32)
                            == self.i32(menu + field::NarrationSetup_savedSetting)
                        {
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_labels) + 480,
                                255.0f32,
                                8,
                            );
                            self.fadeSpriteTween(
                                (menu + field::NarrationSetup_labels) + 576,
                                255.0f32,
                                8,
                            );
                            i = 0;
                            'cycle28: while i < 4 {
                                self.fadeSpriteTween(
                                    (menu + field::NarrationSetup_speed) + i * 96,
                                    0.0f32,
                                    8,
                                );
                                i = i.wrapping_add(1);
                            }
                            self.put_i32(menu + field::NarrationSetup_step, 11);
                        }
                        self.put_i8(
                            story + field::Narration_speed,
                            self.i32(menu + field::NarrationSetup_savedSetting) as i8,
                        );
                        self.playSound(84, 4095, 4095);
                    }
                    break 'cases2;
                }
                19 => {
                    self.put_i32(menu + field::NarrationSetup_step, 1);
                    return 1;
                }
                _ => {}
            }
            break;
        }
        i = 0;
        'cycle29: while i < 5 {
            self.advanceSpriteTween((menu + field::NarrationSetup_preview) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle30: while i < 13 {
            self.advanceSpriteTween((menu + field::NarrationSetup_playlist) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle31: while i < 9 {
            self.advanceSpriteTween((menu + field::NarrationSetup_backgrounds) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle32: while i < 9 {
            self.advanceSpriteTween((menu + field::NarrationSetup_overlays) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle33: while i < 9 {
            self.advanceSpriteTween((menu + field::NarrationSetup_effects) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle34: while i < 11 {
            self.advanceSpriteTween((menu + field::NarrationSetup_labels) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle35: while i < 16 {
            self.advanceSpriteTween((menu + field::NarrationSetup_palette) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle36: while i < 4 {
            self.advanceSpriteTween((menu + field::NarrationSetup_speed) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle37: while i < 15 {
            self.advanceSpriteTween((menu + field::NarrationSetup_tabs) + i * 96);
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn drawNarrationSetup(&self, menu: i32) {
        let mut i: i32 = 0;
        let mut track: i32 = 0;
        let mut scale: f32 = 0.0f32;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut alpha: i32 = 0;
        let mut y: i32 = 0;
        let mut alpha2: i32 = 0;
        let mut x: i32 = 0;
        let story: i32 = data::currentStage + field::MissionStage_narration;
        self.put_f32(
            data::narrationArrow,
            if (self.f32(data::narrationArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::narrationArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::narrationArrow) + 0.25f32
            },
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(36);
        if self.i32(menu + field::NarrationSetup_help) != 0 {
            self.bindTexture(36);
            self.drawSprite(112, 240, 0, 32, 32, 160, 0, 32, 32, 0xffffffff);
            self.drawSprite(144, 248, 0, 64, 16, 0, 48, 64, 16, 0xffffffff);
            self.bindTexture(53);
            self.drawSprite(
                64,
                48,
                0,
                416,
                192,
                0,
                self.i32(menu + field::NarrationSetup_helpScroll) as u16,
                416,
                192,
                0xffffffff,
            );
            return;
        }
        self.drawSpriteList(data::storyControls, 0, 10, 0);
        self.drawSpriteTween((menu + field::NarrationSetup_backgrounds) + 0);
        self.drawTweenBounds((menu + field::NarrationSetup_backgrounds) + 0);
        self.drawSpriteTween((menu + field::NarrationSetup_backgrounds) + 96);
        self.drawTweenBounds((menu + field::NarrationSetup_backgrounds) + 96);
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_backgrounds) + 192,
            0,
            (-self.f32(data::narrationArrow)) as i32,
        );
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_backgrounds) + 288,
            0,
            self.f32(data::narrationArrow) as i32,
        );
        self.drawSpriteTween((menu + field::NarrationSetup_backgrounds) + 384);
        self.drawSpriteTween((menu + field::NarrationSetup_overlays) + 0);
        self.drawTweenBounds((menu + field::NarrationSetup_overlays) + 0);
        self.drawSpriteTween((menu + field::NarrationSetup_overlays) + 96);
        self.drawTweenBounds((menu + field::NarrationSetup_overlays) + 96);
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_overlays) + 192,
            0,
            (-self.f32(data::narrationArrow)) as i32,
        );
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_overlays) + 288,
            0,
            self.f32(data::narrationArrow) as i32,
        );
        self.drawSpriteTween((menu + field::NarrationSetup_overlays) + 384);
        self.drawSpriteTween((menu + field::NarrationSetup_effects) + 0);
        self.drawTweenBounds((menu + field::NarrationSetup_effects) + 0);
        self.drawSpriteTween((menu + field::NarrationSetup_effects) + 96);
        self.drawTweenBounds((menu + field::NarrationSetup_effects) + 96);
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_effects) + 192,
            0,
            (-self.f32(data::narrationArrow)) as i32,
        );
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_effects) + 288,
            0,
            self.f32(data::narrationArrow) as i32,
        );
        self.drawSpriteTween((menu + field::NarrationSetup_effects) + 384);
        self.drawSpriteTween((menu + field::NarrationSetup_preview) + 0);
        self.drawTweenBounds((menu + field::NarrationSetup_preview) + 0);
        if self.i32(menu + field::NarrationSetup_step) != 7 {
            u = (self.i32(menu + field::NarrationSetup_music) / 8) * 128;
            v = (self.i32(menu + field::NarrationSetup_music) % 8) * 32;
            track = (menu + field::NarrationSetup_preview) + 0;
            scale = self
                .f32(((menu + field::NarrationSetup_preview) + 0) + field::SpriteTween_width)
                / 240.0f32;
            alpha = (255.0f32 * scale) as i32;
            self.bindTexture(50);
            self.drawCenteredSprite(
                ((self.f32(track + field::SpriteTween_x)
                    + (self.f32(track + field::SpriteTween_width) / 2.0f32))
                    + 2.0f32) as i16,
                ((self.f32(track + field::SpriteTween_y)
                    + (self.f32(track + field::SpriteTween_height) / 2.0f32))
                    + 2.0f32) as i16,
                0,
                (128.0f32 * scale) as i16,
                (32.0f32 * scale) as i16,
                u as u16,
                v as u16,
                128,
                32,
                (alpha as i32).wrapping_shl(24) as u32,
            );
            self.drawCenteredSprite(
                (self.f32(track + field::SpriteTween_x)
                    + (self.f32(track + field::SpriteTween_width) / 2.0f32)) as i16,
                (self.f32(track + field::SpriteTween_y)
                    + (self.f32(track + field::SpriteTween_height) / 2.0f32))
                    as i16,
                0,
                (128.0f32 * scale) as i16,
                (32.0f32 * scale) as i16,
                u as u16,
                v as u16,
                128,
                32,
                ((alpha as i32).wrapping_shl(24) | 0xffffff) as u32,
            );
        }
        i = 1;
        'cycle1: while i < 4 {
            self.drawSpriteTween((menu + field::NarrationSetup_preview) + i * 96);
            self.drawTweenBounds((menu + field::NarrationSetup_preview) + i * 96);
            i = i.wrapping_add(1);
        }
        self.drawTweenBounds((menu + field::NarrationSetup_preview) + 384);
        if self.drawNarrationText(
            self.f32(((menu + field::NarrationSetup_preview) + 384) + field::SpriteTween_x),
            self.f32(((menu + field::NarrationSetup_preview) + 384) + field::SpriteTween_y),
            self.f32(menu + field::NarrationSetup_scroll),
            story,
            self.f32(((menu + field::NarrationSetup_preview) + 384) + field::SpriteTween_width)
                / 480.0f32,
        ) != 0
        {
            self.put_f32(menu + field::NarrationSetup_scroll, 0.0f32);
        } else {
            {
                let place = menu + field::NarrationSetup_scroll;
                self.put_f32(
                    place,
                    self.f32(place)
                        + ((0.25f64
                            * (((self.i8(story + field::Narration_speed) as i32) + 1) as f64))
                            as f32),
                );
            };
        }
        i = 0;
        'cycle2: while i < 15 {
            self.drawSpriteTween((menu + field::NarrationSetup_tabs) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 5;
        'cycle3: while i < 9 {
            self.drawSpriteTween((menu + field::NarrationSetup_backgrounds) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 5;
        'cycle4: while i < 9 {
            self.drawSpriteTween((menu + field::NarrationSetup_overlays) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 5;
        'cycle5: while i < 9 {
            self.drawSpriteTween((menu + field::NarrationSetup_effects) + i * 96);
            i = i.wrapping_add(1);
        }
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_playlist) + 0,
            0,
            (-self.f32(data::narrationArrow)) as i32,
        );
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_playlist) + 96,
            0,
            self.f32(data::narrationArrow) as i32,
        );
        self.drawSpriteTween((menu + field::NarrationSetup_playlist) + 192);
        self.put_f32(
            ((menu + field::NarrationSetup_playlist) + 288) + field::SpriteTween_u,
            ((self.i32(menu + field::NarrationSetup_music) / 8) * 128) as f32,
        );
        self.put_f32(
            ((menu + field::NarrationSetup_playlist) + 288) + field::SpriteTween_v,
            ((self.i32(menu + field::NarrationSetup_music) % 8) * 32) as f32,
        );
        self.drawSpriteTween((menu + field::NarrationSetup_playlist) + 288);
        i = 4;
        'cycle6: while i < 9 {
            self.put_f32(
                ((menu + field::NarrationSetup_playlist) + i * 96) + field::SpriteTween_u,
                (((if ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) < 0 {
                    ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) + 26
                } else if ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) > 25 {
                    ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) - 26
                } else {
                    (self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)
                }) / 8)
                    * 128) as f32,
            );
            self.put_f32(
                ((menu + field::NarrationSetup_playlist) + i * 96) + field::SpriteTween_v,
                (((if ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) < 0 {
                    ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) + 26
                } else if ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) > 25 {
                    ((self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)) - 26
                } else {
                    (self.i32(menu + field::NarrationSetup_music) - 2) + (i - 4)
                }) % 8)
                    * 32) as f32,
            );
            self.drawSpriteTween((menu + field::NarrationSetup_playlist) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 9;
        'cycle7: while i < 13 {
            self.drawSpriteTween((menu + field::NarrationSetup_playlist) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle8: while i < 5 {
            self.drawSpriteTween((menu + field::NarrationSetup_labels) + i * 96);
            i = i.wrapping_add(1);
        }
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_labels) + 480,
            0,
            (-self.f32(data::narrationArrow)) as i32,
        );
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_labels) + 576,
            0,
            self.f32(data::narrationArrow) as i32,
        );
        i = 7;
        'cycle9: while i < 11 {
            self.drawSpriteTween((menu + field::NarrationSetup_labels) + i * 96);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle10: while i < 14 {
            self.drawSpriteTween((menu + field::NarrationSetup_palette) + i * 96);
            i = i.wrapping_add(1);
        }
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_palette) + 1344,
            0,
            (-self.f32(data::narrationArrow)) as i32,
        );
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_palette) + 1440,
            0,
            self.f32(data::narrationArrow) as i32,
        );
        self.drawSpriteTween((menu + field::NarrationSetup_speed) + 0);
        alpha2 = self.f32(((menu + field::NarrationSetup_speed) + 96) + field::SpriteTween_opacity)
            as i32;
        y = 180;
        x = 231 + ((self.i8(story + field::Narration_speed) as i32) * 14);
        x = x + self.i32(data::speedCursorX + self.i32(menu + field::NarrationSetup_cursor) * 4);
        y = y + self.i32(data::speedCursorY + self.i32(menu + field::NarrationSetup_cursor) * 4);
        self.bindTexture(36);
        self.drawSprite(
            x as i16,
            y as i16,
            0,
            28,
            48,
            144,
            128,
            28,
            48,
            ((alpha2 as i32).wrapping_shl(24) | 0xffffff) as u32,
        );
        if self.i32(menu + field::NarrationSetup_cursor) != 0 {
            self.put_i32(
                menu + field::NarrationSetup_cursor,
                self.i32(menu + field::NarrationSetup_cursor)
                    .wrapping_sub(1),
            );
        }
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_speed) + 192,
            self.f32(data::narrationArrow) as i32,
            0,
        );
        self.drawSpriteTweenAt(
            (menu + field::NarrationSetup_speed) + 288,
            (-self.f32(data::narrationArrow)) as i32,
            0,
        );
        self.resetFont();
    }
}
