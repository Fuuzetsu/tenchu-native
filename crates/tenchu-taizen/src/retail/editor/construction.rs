use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initConstructionStage(&self) {
        let mut i: i32 = 0;
        let stage: i32 = data::currentStage;
        let roster: i32 = stage + field::MissionStage_roster;
        let story: i32 = stage + field::MissionStage_narration;
        let scenes: i32 = stage + field::MissionStage_scenes;
        self.memset(stage, 0, 0x15920);
        self.put_i8(stage + field::MissionStage_storyMission, -1);
        self.put_i32(stage + field::MissionStage_timeLimit, 0xd2f0);
        self.put_u8((roster + field::StageCharacters_ids) + 0, 101);
        self.put_u8((roster + field::StageCharacters_healthPercent) + 0, 100);
        self.put_u8((roster + field::StageCharacters_powerPercent) + 0, 100);
        self.put_u8((roster + field::StageCharacters_ids) + 1, 61);
        self.put_u8((roster + field::StageCharacters_healthPercent) + 1, 100);
        self.put_u8((roster + field::StageCharacters_powerPercent) + 1, 100);
        self.put_u8((roster + field::StageCharacters_ids) + 2, 67);
        self.put_u8((roster + field::StageCharacters_healthPercent) + 2, 100);
        self.put_u8((roster + field::StageCharacters_powerPercent) + 2, 100);
        self.put_u8((roster + field::StageCharacters_ids) + 3, 69);
        self.put_u8((roster + field::StageCharacters_healthPercent) + 3, 100);
        self.put_u8((roster + field::StageCharacters_powerPercent) + 3, 100);
        self.put_u8((roster + field::StageCharacters_ids) + 4, 91);
        self.put_u8((roster + field::StageCharacters_healthPercent) + 4, 100);
        self.put_u8((roster + field::StageCharacters_powerPercent) + 4, 1);
        self.put_u8((roster + field::StageCharacters_ids) + 5, 92);
        self.put_u8((roster + field::StageCharacters_healthPercent) + 5, 100);
        self.put_u8((roster + field::StageCharacters_powerPercent) + 5, 1);
        self.memcpy(story + field::Narration_text, data::defaultStageText, 24);
        self.put_u16(story + field::Narration_length, 12);
        self.put_i8(story + field::Narration_speed, 7);
        i = 0;
        'cycle1: while i < 3 {
            self.put_i8((scenes + field::MissionScenes_skip) + i, 0);
            self.put_i8((scenes + field::MissionScenes_count) + i, 1);
            self.put_u16(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0) + field::SceneLine_length,
                12,
            );
            self.memcpy(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0) + field::SceneLine_text,
                data::defaultStageText,
                24,
            );
            self.put_i8(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0)
                    + field::SceneLine_speaker,
                0,
            );
            self.put_i8(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0)
                    + field::SceneLine_expression,
                0,
            );
            self.put_i8(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0) + field::SceneLine_speed,
                7,
            );
            self.put_i8(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0)
                    + field::SceneLine_fontSize,
                1,
            );
            self.put_i8(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0)
                    + field::SceneLine_textColor,
                1,
            );
            self.put_i8(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0)
                    + field::SceneLine_balloonColor,
                0,
            );
            self.put_i8(
                (((scenes + field::MissionScenes_lines) + i * 18432) + 0)
                    + field::SceneLine_balloonStyle,
                0,
            );
            i = i.wrapping_add(1);
        }
        self.memcpy(
            scenes + field::MissionScenes_nameLength,
            data::initialSpeakerLengths,
            20,
        );
        self.memcpy(
            scenes + field::MissionScenes_name,
            data::defaultSpeakerNames,
            160,
        );
        self.memcpy(
            scenes + field::MissionScenes_portrait,
            data::defaultPortraits,
            10,
        );
        self.editor_defaults(story, scenes);
        self.prepareMap();
    }
    pub(crate) fn startConstruction(&self, next: i32) {
        let menu: i32 = self.createTask(
            data::updateConstruction,
            0x7fbc,
            96,
            1,
            2,
            data::constructionName,
            0,
            0,
            0,
        );
        self.put_i32(menu + field::ConstructionMenu_next, next);
        self.put_i32(menu + field::ConstructionMenu_step, 0);
        self.put_u32(data::missionRules, 0);
        {
            let place = data::missionRules;
            self.put_u32(place, self.u32(place) | 8);
        };
    }
    pub(crate) fn updateConstruction(&self, task: i32) {
        let menu: i32 = task;
        let mut dy: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            dy = dy.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            dy = dy.wrapping_add(1);
        }
        match self.i32(menu + field::ConstructionMenu_step) {
            0 => {
                self.put_i32(menu + field::ConstructionMenu_result, 0);
                self.loadTextureGroup(
                    data::constructionTextures,
                    data::constructionArchive,
                    menu + field::ConstructionMenu_result,
                );
                self.put_i32(
                    menu + field::ConstructionMenu_step,
                    self.i32(menu + field::ConstructionMenu_step)
                        .wrapping_add(1),
                );
            }
            1 => {
                if self.i32(menu + field::ConstructionMenu_result) != 0 {
                    self.put_i32(menu + field::ConstructionMenu_step, 100);
                }
            }
            100 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.requestFade(5, 0x20000000);
                self.put_i32(
                    menu + field::ConstructionMenu_step,
                    self.i32(menu + field::ConstructionMenu_step)
                        .wrapping_add(1),
                );
                self.startMusic(data::constructionTrack, 0);
            }
            101 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(menu + field::ConstructionMenu_step, 200);
                }
            }
            200 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    if self.i32(menu + field::ConstructionMenu_selection) == 0 {
                        self.initConstructionStage();
                        self.put_i32(menu + field::ConstructionMenu_screen, 7);
                        self.put_i32(menu + field::ConstructionMenu_step, 900);
                    } else if self.i32(menu + field::ConstructionMenu_selection) == 1 {
                        self.put_i32(menu + field::ConstructionMenu_screen, 5);
                        self.put_i32(menu + field::ConstructionMenu_step, 900);
                    } else if self.i32(menu + field::ConstructionMenu_selection) == 2 {
                        self.put_i32(menu + field::ConstructionMenu_step, 800);
                    } else {
                        self.put_i32(menu + field::ConstructionMenu_screen, 19);
                        self.put_i32(menu + field::ConstructionMenu_step, 900);
                    }
                    self.playSound(22, 4095, 4095);
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(menu + field::ConstructionMenu_screen, 2);
                    self.put_i32(menu + field::ConstructionMenu_step, 900);
                    self.playSound(84, 4095, 4095);
                } else if dy != 0 {
                    self.put_i32(
                        menu + field::ConstructionMenu_selection,
                        if (self.i32(menu + field::ConstructionMenu_selection) + dy) < 0 {
                            (self.i32(menu + field::ConstructionMenu_selection) + dy) + 4
                        } else if (self.i32(menu + field::ConstructionMenu_selection) + dy) > 3 {
                            (self.i32(menu + field::ConstructionMenu_selection) + dy) - 4
                        } else {
                            self.i32(menu + field::ConstructionMenu_selection) + dy
                        },
                    );
                    self.put_i32(menu + field::ConstructionMenu_cursor, 2);
                    self.playSound(21, 4095, 4095);
                }
            }
            800 => {
                self.startSaveTask(5, 0, menu + field::ConstructionMenu_result);
                self.put_i32(
                    menu + field::ConstructionMenu_step,
                    self.i32(menu + field::ConstructionMenu_step)
                        .wrapping_add(1),
                );
            }
            801 => {
                if (self.i32(menu + field::ConstructionMenu_result) & 1) != 0 {
                    {
                        let place = data::missionRules;
                        self.put_u32(place, self.u32(place) | 16);
                    };
                    self.put_i32(menu + field::ConstructionMenu_screen, 9);
                    self.put_i32(menu + field::ConstructionMenu_step, 900);
                } else if (self.i32(menu + field::ConstructionMenu_result) & 6) != 0 {
                    self.put_i32(menu + field::ConstructionMenu_step, 200);
                }
            }
            900 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    menu + field::ConstructionMenu_step,
                    self.i32(menu + field::ConstructionMenu_step)
                        .wrapping_add(1),
                );
                self.stopMusic(1);
            }
            901 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(menu + field::ConstructionMenu_step, 999);
                }
            }
            999 => {
                self.freeTextureGroup(data::constructionTextures);
                self.put_i32(
                    self.i32(menu + field::ConstructionMenu_next),
                    self.i32(menu + field::ConstructionMenu_screen),
                );
                self.endTask(task);
            }
            _ => {}
        }
        self.drawConstruction(menu);
    }
    pub(crate) fn drawConstruction(&self, menu: i32) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        self.put_f32(
            data::constructionArrow,
            if (self.f32(data::constructionArrow) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(data::constructionArrow) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(data::constructionArrow) + 0.25f32
            },
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.put_f32(
            menu + field::ConstructionMenu_clouds,
            if (self.f32(menu + field::ConstructionMenu_clouds) - 0.5f32) < 0.0f32 {
                1.0f32 + (512.0f32 + (self.f32(menu + field::ConstructionMenu_clouds) - 0.5f32))
            } else if (self.f32(menu + field::ConstructionMenu_clouds) - 0.5f32) > 512.0f32 {
                ((self.f32(menu + field::ConstructionMenu_clouds) - 0.5f32) - 512.0f32) - 1.0f32
            } else {
                self.f32(menu + field::ConstructionMenu_clouds) - 0.5f32
            },
        );
        self.put_f32(
            menu + field::ConstructionMenu_mist,
            if (0.10000000149011612f32 + self.f32(menu + field::ConstructionMenu_mist)) < 0.0f32 {
                1.0f32
                    + (512.0f32
                        + (0.10000000149011612f32 + self.f32(menu + field::ConstructionMenu_mist)))
            } else if (0.10000000149011612f32 + self.f32(menu + field::ConstructionMenu_mist))
                > 512.0f32
            {
                ((0.10000000149011612f32 + self.f32(menu + field::ConstructionMenu_mist))
                    - 512.0f32)
                    - 1.0f32
            } else {
                0.10000000149011612f32 + self.f32(menu + field::ConstructionMenu_mist)
            },
        );
        self.sceGuTexWrap(0, 0);
        self.bindTexture(23);
        self.drawSprite(
            0,
            0,
            0,
            512,
            272,
            self.f32(menu + field::ConstructionMenu_clouds) as u16,
            8,
            512,
            272,
            0xffffffff,
        );
        self.drawSprite(
            0,
            0,
            0,
            512,
            272,
            self.f32(menu + field::ConstructionMenu_mist) as u16,
            8,
            512,
            272,
            0x40ffffff,
        );
        self.sceGuTexWrap(1, 1);
        self.setBlendMode(3);
        self.bindTexture(23);
        self.drawSprite(0, 0, 0, 480, 272, 257, 305, 238, 134, 0xc0ffffff);
        self.drawSprite(144, 48, 0, 192, 192, 18, 308, 192, 192, 0x30ffffff);
        self.setBlendMode(1);
        self.bindTexture(22);
        self.drawSprite(144, 0, 0, 192, 64, 0, 128, 192, 64, 0xffffffff);
        if self.i32(menu + field::ConstructionMenu_step) == 801 {
        } else {
            self.bindTexture(22);
            self.drawSprite(
                180,
                ((self.i32(menu + field::ConstructionMenu_selection) * 32) + 84) as i16,
                0,
                128,
                32,
                0,
                96,
                128,
                32,
                0xff000000,
            );
            self.drawSprite(
                176,
                ((self.i32(menu + field::ConstructionMenu_selection) * 32) + 80) as i16,
                0,
                128,
                32,
                0,
                96,
                128,
                32,
                0xffffffff,
            );
            self.drawSprite(176, 80, 0, 128, 24, 128, 0, 128, 24, 0xffffffff);
            self.drawSprite(176, 112, 0, 128, 24, 128, 24, 128, 24, 0xffffffff);
            self.drawSprite(176, 144, 0, 128, 24, 128, 48, 128, 24, 0xffffffff);
            self.drawSprite(176, 176, 0, 128, 24, 128, 72, 128, 24, 0xffffffff);
            self.drawSprite(
                224,
                (64.0f32 - self.f32(data::constructionArrow)) as i16,
                0,
                32,
                16,
                64,
                0,
                32,
                16,
                0xffffffff,
            );
            self.drawSprite(
                224,
                (200.0f32 + self.f32(data::constructionArrow)) as i16,
                0,
                32,
                16,
                64,
                16,
                32,
                16,
                0xffffffff,
            );
            y = (self.i32(menu + field::ConstructionMenu_selection) * 32) + 56;
            x = 280;
            x = x + self.i32(
                data::constructionCursorX + self.i32(menu + field::ConstructionMenu_cursor) * 4,
            );
            y = y + self.i32(
                data::constructionCursorY + self.i32(menu + field::ConstructionMenu_cursor) * 4,
            );
            self.bindTexture(22);
            self.drawSprite(x as i16, y as i16, 0, 32, 48, 192, 128, 32, 48, 0xffffffff);
            if self.i32(menu + field::ConstructionMenu_cursor) != 0 {
                self.put_i32(
                    menu + field::ConstructionMenu_cursor,
                    self.i32(menu + field::ConstructionMenu_cursor)
                        .wrapping_sub(1),
                );
            }
            self.drawSprite(120, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
            self.drawSprite(280, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
            self.drawSprite(152, 248, 0, 64, 16, 64, 64, 64, 16, 0xffffffff);
            self.drawSprite(312, 248, 0, 64, 16, 64, 80, 64, 16, 0xffffffff);
        }
    }
}
