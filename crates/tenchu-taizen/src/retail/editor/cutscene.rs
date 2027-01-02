use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startSceneEditor(&self, done: i32) {
        let editor: i32 = self.createTask(
            data::loadSceneEditor,
            0x7fbc,
            216,
            1,
            2,
            data::cutsceneName,
            0,
            0,
            0,
        );
        self.put_i32(editor + field::SceneEditor_step, 0);
        self.put_i32(editor + field::SceneEditor_done, done);
        self.put_i32(self.i32(editor + field::SceneEditor_done), 0);
        self.put_i32(editor + field::SceneEditor_portraitLoaded, 1);
        self.put_i32(editor + field::SceneEditor_portrait, -1);
    }
    pub(crate) fn loadSceneEditor(&self, task: i32) {
        let editor: i32 = task;
        let mut choice1 = self.i32(editor + field::SceneEditor_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i32(editor + field::SceneEditor_loaded, 0);
                    self.loadTextureGroup(
                        data::cutsceneTextures,
                        data::cutsceneArchive,
                        editor + field::SceneEditor_loaded,
                    );
                    self.put_i32(
                        editor + field::SceneEditor_step,
                        self.i32(editor + field::SceneEditor_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.i32(editor + field::SceneEditor_loaded) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_step,
                            self.i32(editor + field::SceneEditor_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    self.put_i32(editor + field::SceneEditor_loaded, 0);
                    self.loadTexture(
                        self.i32(data::cutsceneImages + field::TextureEntry_id),
                        data::cutsceneArchive,
                        self.i32(data::cutsceneImages + field::TextureEntry_offset),
                        self.i32(data::cutsceneImages + field::TextureEntry_size),
                        0,
                        editor + field::SceneEditor_loaded,
                    );
                    self.put_i32(
                        editor + field::SceneEditor_step,
                        self.i32(editor + field::SceneEditor_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.i32(editor + field::SceneEditor_loaded) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_step,
                            self.i32(editor + field::SceneEditor_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.requestFade(5, 0x20000000);
                    self.put_i32(editor + field::SceneEditor_step, 0);
                    self.put_i32(editor + field::SceneEditor_loaded, 0);
                    self.put_i32(task + field::Task_update, data::updateSceneEditor);
                    self.startMusic(data::sceneEditorTrack, 0);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn drawSceneControls(
        &self,
        confirm: i32,
        confirmText: i32,
        back: i32,
        backText: i32,
        help: i32,
        helpText: i32,
        altHelpText: i32,
        edit: i32,
        editText: i32,
        play: i32,
        playText: i32,
    ) {
        if confirm == 1 {
            self.drawSprite(48, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
        }
        if confirmText == 1 {
            self.drawSprite(80, 248, 0, 64, 16, 128, 0, 64, 16, 0xffffffff);
        }
        if back == 1 {
            self.drawSprite(144, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
        }
        if backText == 1 {
            self.drawSprite(176, 248, 0, 64, 16, 128, 16, 64, 16, 0xffffffff);
        }
        if help == 1 {
            self.drawSprite(240, 240, 0, 32, 32, 0, 64, 32, 32, 0xffffffff);
        }
        if helpText == 1 {
            self.drawSprite(272, 248, 0, 64, 16, 192, 0, 64, 16, 0xffffffff);
        }
        if altHelpText == 1 {
            self.drawSprite(272, 248, 0, 64, 16, 192, 16, 64, 16, 0xffffffff);
        }
        if edit == 1 {
            self.drawSprite(240, 240, 0, 32, 32, 32, 32, 32, 32, 0xffffffff);
        }
        if editText == 1 {
            self.drawSprite(272, 248, 0, 64, 16, 128, 32, 64, 16, 0xffffffff);
        }
        if play == 1 {
            self.drawSprite(368, 240, 0, 32, 32, 32, 64, 32, 32, 0xffffffff);
        }
        if playText == 1 {
            self.drawSprite(400, 248, 0, 64, 16, 192, 32, 64, 16, 0xffffffff);
        }
    }
    pub(crate) fn updateSceneEditor(&self, task: i32) {
        let locals = self.locals(352);
        let mut editor: i32 = 0;
        let mut scenes: i32 = 0;
        let mut line: i32 = 0;
        let mut i: i32 = 0;
        let mut dy: i32 = 0;
        let mut dx: i32 = 0;
        let next = locals.at(0);
        let previous = locals.at(32);
        let mut portrait: i32 = 0;
        let mut cue: i32 = 0;
        let mut lines: i32 = 0;
        let mut lines2: i32 = 0;
        let mut lines3: i32 = 0;
        let mut lines4: i32 = 0;
        let saved = locals.at(64);
        editor = task;
        scenes = data::currentStage + field::MissionStage_scenes;
        line = ((scenes + field::MissionScenes_lines)
            + self.i32(editor + field::SceneEditor_scene) * 18432)
            + self.i32(editor + field::SceneEditor_line) * 288;
        dy = 0;
        dx = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            dy = dy.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            dy = dy.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            dx = dx.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            dx = dx.wrapping_add(1);
        }
        if self.i32(editor + field::SceneEditor_editing) != 0 {
            if self.updateKeyboard() != 0 {
                self.put_i32(editor + field::SceneEditor_editing, 0);
                self.put_i32(editor + field::SceneEditor_step, 1);
            }
            return;
        }
        if self.i32(editor + field::SceneEditor_playing) != 0 {
            let mut choice1 = self.i32(editor + field::SceneEditor_playbackStep);
            'cases1: loop {
                match choice1 {
                    0 => {
                        self.requestFade(5, 0x40000000);
                        self.put_i32(
                            editor + field::SceneEditor_playbackStep,
                            self.i32(editor + field::SceneEditor_playbackStep)
                                .wrapping_add(1),
                        );
                        self.stopMusic(1);
                        choice1 = 1;
                        continue 'cases1;
                    }
                    1 => {
                        if self.fadeFinished() != 0 {
                            self.put_i32(editor + field::SceneEditor_loaded, 0);
                            self.startCutscene(
                                self.i32(editor + field::SceneEditor_scene),
                                editor + field::SceneEditor_loaded,
                            );
                            self.put_i32(self.i32(editor + field::SceneEditor_done), 1);
                            self.put_i32(
                                editor + field::SceneEditor_playbackStep,
                                self.i32(editor + field::SceneEditor_playbackStep)
                                    .wrapping_add(1),
                            );
                        }
                        self.drawSceneEditor(editor);
                        return;
                    }
                    2 => {
                        if self.i32(editor + field::SceneEditor_loaded) == 2 {
                            self.put_i32(
                                editor + field::SceneEditor_playbackStep,
                                self.i32(editor + field::SceneEditor_playbackStep)
                                    .wrapping_add(1),
                            );
                            self.put_i32(self.i32(editor + field::SceneEditor_done), 0);
                        }
                        break 'cases1;
                    }
                    3 => {
                        self.put_i32(editor + field::SceneEditor_loaded, 0);
                        self.loadTexture(
                            self.i32(data::cutsceneImages + field::TextureEntry_id),
                            data::cutsceneArchive,
                            self.i32(data::cutsceneImages + field::TextureEntry_offset),
                            self.i32(data::cutsceneImages + field::TextureEntry_size),
                            0,
                            editor + field::SceneEditor_loaded,
                        );
                        self.put_i32(
                            editor + field::SceneEditor_playbackStep,
                            self.i32(editor + field::SceneEditor_playbackStep)
                                .wrapping_add(1),
                        );
                        choice1 = 4;
                        continue 'cases1;
                    }
                    4 => {
                        if self.i32(editor + field::SceneEditor_loaded) != 0 {
                            self.put_i32(
                                editor + field::SceneEditor_playbackStep,
                                self.i32(editor + field::SceneEditor_playbackStep)
                                    .wrapping_add(1),
                            );
                        }
                        break 'cases1;
                    }
                    5 => {
                        self.requestFade(5, 0x20000000);
                        self.put_i32(
                            editor + field::SceneEditor_playbackStep,
                            self.i32(editor + field::SceneEditor_playbackStep)
                                .wrapping_add(1),
                        );
                        self.startMusic(data::sceneEditorTrack, 0);
                        choice1 = 6;
                        continue 'cases1;
                    }
                    6 => {
                        if self.fadeFinished() != 0 {
                            self.put_i32(editor + field::SceneEditor_playing, 0);
                        }
                        self.drawSceneEditor(editor);
                        return;
                    }
                    _ => {}
                }
                break;
            }
            return;
        }
        if self.i32(editor + field::SceneEditor_menuOpen) != 0 {
            if (self.u32(data::buttonsPressed) & 8192) != 0 {
                if ((self.i8(line + field::SceneLine_speaker) as i32) >= 10)
                    && (self.i32(editor + field::SceneEditor_selection) == 5)
                {
                    self.playSound(27, 4095, 4095);
                } else {
                    self.put_i32(
                        editor + field::SceneEditor_step,
                        self.i32(editor + field::SceneEditor_selection) + 1,
                    );
                    self.put_i32(editor + field::SceneEditor_menuOpen, 0);
                    self.playSound(22, 4095, 4095);
                }
            } else if (self.u32(data::buttonsPressed) & ((1 | 0x4000) as u32)) != 0 {
                self.put_i32(editor + field::SceneEditor_menuOpen, 0);
                self.playSound(84, 4095, 4095);
            } else if dy != 0 {
                self.put_i32(
                    editor + field::SceneEditor_selection,
                    if (self.i32(editor + field::SceneEditor_selection) + dy) < 0 {
                        (self.i32(editor + field::SceneEditor_selection) + dy) + 8
                    } else if (self.i32(editor + field::SceneEditor_selection) + dy) > 7 {
                        (self.i32(editor + field::SceneEditor_selection) + dy) - 8
                    } else {
                        self.i32(editor + field::SceneEditor_selection) + dy
                    },
                );
                self.put_i32(editor + field::SceneEditor_cursor, 2);
                self.playSound(21, 4095, 4095);
            }
            self.drawSceneEditor(editor);
            return;
        }
        if (self.u32(data::buttonsPressed) & 1) != 0 {
            match self.i32(editor + field::SceneEditor_step) {
                1 => {
                    self.put_i32(editor + field::SceneEditor_selection, 0);
                }
                2 => {
                    self.put_i32(editor + field::SceneEditor_selection, 1);
                }
                3 => {
                    self.put_i32(editor + field::SceneEditor_selection, 2);
                }
                4 | 17 => {
                    self.put_i32(editor + field::SceneEditor_selection, 3);
                }
                5 | 19 => {
                    self.put_i32(editor + field::SceneEditor_selection, 4);
                }
                _ => {
                    self.put_i32(editor + field::SceneEditor_selection, -1);
                }
            }
            if self.i32(editor + field::SceneEditor_selection) >= 0 {
                self.put_i32(editor + field::SceneEditor_menuOpen, 1);
                self.put_i32(
                    editor + field::SceneEditor_savedValue,
                    self.i32(editor + field::SceneEditor_step),
                );
                self.drawSceneEditor(editor);
                self.playSound(78, 4095, 4095);
                return;
            }
        } else if (self.u32(data::buttonsPressed) & 8) != 0 {
            match self.i32(editor + field::SceneEditor_step) {
                8 | 22 => {}
                _ => {
                    self.put_i32(editor + field::SceneEditor_playing, 1);
                    self.put_i32(editor + field::SceneEditor_playbackStep, 0);
                    self.drawSceneEditor(editor);
                    self.playSound(20, 4095, 4095);
                    return;
                }
            }
        }
        let mut choice4 = self.i32(editor + field::SceneEditor_step);
        'cases4: loop {
            match choice4 {
                0 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        match self.i32(editor + field::SceneEditor_step) {
                            2 => {
                                self.put_i32(editor + field::SceneEditor_selection, 1);
                            }
                            3 => {
                                self.put_i32(editor + field::SceneEditor_selection, 2);
                            }
                            4 | 17 => {
                                self.put_i32(editor + field::SceneEditor_selection, 3);
                            }
                            5 | 19 => {
                                self.put_i32(editor + field::SceneEditor_selection, 4);
                            }
                            6 => {
                                self.put_i32(editor + field::SceneEditor_selection, 5);
                            }
                            _ => {
                                self.put_i32(editor + field::SceneEditor_selection, 0);
                            }
                        }
                        self.put_i32(
                            editor + field::SceneEditor_step,
                            self.i32(editor + field::SceneEditor_selection) + 1,
                        );
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 23);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 1) != 0 {
                        self.put_i8(
                            (scenes + field::MissionScenes_skip)
                                + self.i32(editor + field::SceneEditor_scene) * 1,
                            (1 - (self.i8((scenes + field::MissionScenes_skip)
                                + self.i32(editor + field::SceneEditor_scene) * 1)
                                as i32)) as i8,
                        );
                        self.playSound(34, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(editor + field::SceneEditor_field, 0);
                        self.put_i32(editor + field::SceneEditor_line, 0);
                        self.put_i32(
                            editor + field::SceneEditor_scene,
                            if (self.i32(editor + field::SceneEditor_scene) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_scene) + dy) > 2 {
                                2
                            } else {
                                self.i32(editor + field::SceneEditor_scene) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                1 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        match self.i32(editor + field::SceneEditor_field) {
                            0 => {
                                self.put_i32(
                                    editor + field::SceneEditor_savedValue,
                                    self.i8(line + field::SceneLine_speaker) as i32,
                                );
                                if (self.i8(line + field::SceneLine_speaker) as i32) >= 10 {
                                    self.put_i8(line + field::SceneLine_speaker, 0);
                                }
                                self.put_i32(editor + field::SceneEditor_step, 9);
                                self.playSound(22, 4095, 4095);
                            }
                            1 => {
                                if (self.i8(line + field::SceneLine_speaker) as i32) < 10 {
                                    self.put_i32(
                                        editor + field::SceneEditor_savedValue,
                                        self.i8(line + field::SceneLine_expression) as i32,
                                    );
                                    self.put_i32(editor + field::SceneEditor_step, 10);
                                    self.playSound(22, 4095, 4095);
                                }
                            }
                            2 => {
                                if (self.i8(line + field::SceneLine_speaker) as i32) > 10 {
                                    self.put_i32(editor + field::SceneEditor_cueColumn, 0);
                                    self.put_i32(editor + field::SceneEditor_cueRow, 0);
                                    self.put_i32(editor + field::SceneEditor_step, 14);
                                } else {
                                    self.put_i32(editor + field::SceneEditor_step, 11);
                                }
                                self.playSound(22, 4095, 4095);
                            }
                            _ => {}
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 0);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 4096) != 0 {
                        if (self.i8(line + field::SceneLine_speaker) as i32) < 10 {
                            self.put_i32(editor + field::SceneEditor_step, 6);
                            self.playSound(12, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 2);
                        self.playSound(40, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_line,
                            if (self.i32(editor + field::SceneEditor_line) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_line) + dy)
                                > ((self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1)
                            {
                                (self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1
                            } else {
                                self.i32(editor + field::SceneEditor_line) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    } else if dx != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_field,
                            if (self.i32(editor + field::SceneEditor_field) + dx) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_field) + dx) > 2 {
                                2
                            } else {
                                self.i32(editor + field::SceneEditor_field) + dx
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                9 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            line + field::SceneLine_speaker,
                            self.i32(editor + field::SceneEditor_savedValue) as i8,
                        );
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & ((1 | 32) as u32)) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 12);
                        self.playSound(78, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i8(
                            line + field::SceneLine_speaker,
                            (if ((self.i8(line + field::SceneLine_speaker) as i32) + dy) < 0 {
                                6
                            } else if ((self.i8(line + field::SceneLine_speaker) as i32) + dy) > 6 {
                                0
                            } else {
                                (self.i8(line + field::SceneLine_speaker) as i32) + dy
                            }) as i8,
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    self.loadScenePortrait(editor, self.i8(line + field::SceneLine_speaker) as i32);
                    break 'cases4;
                }
                10 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i8(
                            line + field::SceneLine_expression,
                            self.i32(editor + field::SceneEditor_savedValue) as i8,
                        );
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.memset(next, 0, 24);
                        self.put_i32(next + 0, 4);
                        self.put_i32(next + 4, 2);
                        self.put_i32(next + 8, 3);
                        self.put_i32(next + 12, 0);
                        self.put_i32(next + 16, 5);
                        self.put_i32(next + 20, 1);
                        self.memset(previous, 0, 24);
                        self.put_i32(previous + 0, 3);
                        self.put_i32(previous + 4, 5);
                        self.put_i32(previous + 8, 1);
                        self.put_i32(previous + 12, 2);
                        self.put_i32(previous + 16, 0);
                        self.put_i32(previous + 20, 4);
                        if dy == 1 {
                            self.put_i8(
                                line + field::SceneLine_expression,
                                self.i32(
                                    next + (self.i8(line + field::SceneLine_expression) as i32) * 4,
                                ) as i8,
                            );
                        } else if dy == -1 {
                            self.put_i8(
                                line + field::SceneLine_expression,
                                self.i32(
                                    previous
                                        + (self.i8(line + field::SceneLine_expression) as i32) * 4,
                                ) as i8,
                            );
                        }
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    self.loadScenePortrait(editor, self.i8(line + field::SceneLine_speaker) as i32);
                    break 'cases4;
                }
                11 => {
                    self.startKeyboard(
                        line + field::SceneLine_text,
                        line + field::SceneLine_length,
                        128,
                        1,
                    );
                    self.put_i32(editor + field::SceneEditor_editing, 1);
                    break 'cases4;
                }
                12 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        match self.i32(editor + field::SceneEditor_speakerMenu) {
                            0 => {
                                self.put_i32(editor + field::SceneEditor_portraitColumn, 0);
                                self.put_i32(editor + field::SceneEditor_portraitRow, 0);
                                self.put_i32(editor + field::SceneEditor_step, 13);
                            }
                            1 => {
                                self.startKeyboard(
                                    (scenes + field::MissionScenes_name)
                                        + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                                    (scenes + field::MissionScenes_nameLength)
                                        + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                                    8,
                                    6,
                                );
                                self.put_i32(editor + field::SceneEditor_editing, 1);
                            }
                            2 => {
                                self.put_i8(line + field::SceneLine_speaker, 10);
                                self.put_i8(line + field::SceneLine_textColor, 1);
                                self.put_i8(line + field::SceneLine_balloonColor, 0);
                                self.put_i32(editor + field::SceneEditor_step, 1);
                            }
                            3 => {
                                self.put_i8(line + field::SceneLine_speaker, 11);
                                self.put_i32(editor + field::SceneEditor_step, 1);
                            }
                            _ => {}
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 9);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_speakerMenu,
                            if (self.i32(editor + field::SceneEditor_speakerMenu) + dy) < 0 {
                                3
                            } else if (self.i32(editor + field::SceneEditor_speakerMenu) + dy) > 3 {
                                0
                            } else {
                                self.i32(editor + field::SceneEditor_speakerMenu) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                13 => {
                    portrait = self.i32(
                        (data::portraitGrid
                            + self.i32(editor + field::SceneEditor_portraitRow) * 12)
                            + self.i32(editor + field::SceneEditor_portraitColumn) * 4,
                    );
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if portrait != -1 {
                            self.memcpy(
                                (scenes + field::MissionScenes_name)
                                    + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                                data::speakerNames + portrait * 16,
                                16,
                            );
                            self.put_u16(
                                (scenes + field::MissionScenes_nameLength)
                                    + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                                self.u16(data::speakerLengths + portrait * 2),
                            );
                            self.put_i8(
                                (scenes + field::MissionScenes_portrait)
                                    + (self.i8(line + field::SceneLine_speaker) as i32) * 1,
                                portrait as i8,
                            );
                            self.put_i32(editor + field::SceneEditor_step, 9);
                            self.playSound(22, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 9);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_portraitRow,
                            if (self.i32(editor + field::SceneEditor_portraitRow) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_portraitRow) + dy) > 14
                            {
                                14
                            } else {
                                self.i32(editor + field::SceneEditor_portraitRow) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    } else if dx != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_portraitColumn,
                            if (self.i32(editor + field::SceneEditor_portraitColumn) + dx) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_portraitColumn) + dx)
                                > 2
                            {
                                2
                            } else {
                                self.i32(editor + field::SceneEditor_portraitColumn) + dx
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    if (portrait < 0) || (portrait > 42) {
                        self.freeTexture(138);
                        self.put_i32(editor + field::SceneEditor_portrait, -1);
                    } else if (self.i32(editor + field::SceneEditor_portrait) != portrait)
                        && (self.i32(editor + field::SceneEditor_portraitLoaded) != 0)
                    {
                        self.put_i32(editor + field::SceneEditor_portrait, portrait);
                        self.freeTexture(138);
                        self.loadTexture(
                            138,
                            data::cutsceneArchive,
                            self.i32(
                                (data::cutsceneImages
                                    + (self.i32(editor + field::SceneEditor_portrait) + 1) * 16)
                                    + field::TextureEntry_offset,
                            ),
                            self.i32(
                                (data::cutsceneImages
                                    + (self.i32(editor + field::SceneEditor_portrait) + 1) * 16)
                                    + field::TextureEntry_size,
                            ),
                            0,
                            editor + field::SceneEditor_portraitLoaded,
                        );
                    }
                    break 'cases4;
                    choice4 = 14;
                    continue 'cases4;
                }
                14 => {
                    cue = self.i32(
                        (data::cueGrid + self.i32(editor + field::SceneEditor_cueRow) * 16)
                            + self.i32(editor + field::SceneEditor_cueColumn) * 4,
                    );
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if cue != -1 {
                            self.put_i8(line + field::SceneLine_speaker, (cue + 11) as i8);
                            self.put_i32(editor + field::SceneEditor_step, 1);
                            self.playSound(22, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        if cue != -1 {
                            self.playSound(
                                (self.i32(data::sceneSoundCues + cue * 4) as u16) as u32,
                                4095,
                                4095,
                            );
                        }
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_cueRow,
                            if (self.i32(editor + field::SceneEditor_cueRow) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_cueRow) + dy) > 8 {
                                8
                            } else {
                                self.i32(editor + field::SceneEditor_cueRow) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    } else if dx != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_cueColumn,
                            if (self.i32(editor + field::SceneEditor_cueColumn) + dx) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_cueColumn) + dx) > 3 {
                                3
                            } else {
                                self.i32(editor + field::SceneEditor_cueColumn) + dx
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                    choice4 = 2;
                    continue 'cases4;
                }
                2 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if ((self.i8((scenes + field::MissionScenes_count)
                            + self.i32(editor + field::SceneEditor_scene) * 1)
                            as i32)
                            + 1)
                            < 64
                        {
                            lines = (scenes + field::MissionScenes_lines)
                                + self.i32(editor + field::SceneEditor_scene) * 18432;
                            i = (self.i8((scenes + field::MissionScenes_count)
                                + self.i32(editor + field::SceneEditor_scene) * 1)
                                as i32)
                                - 1;
                            'cycle8: while i > self.i32(editor + field::SceneEditor_line) {
                                self.memcpy(lines + (i + 1) * 288, lines + i * 288, 288);
                                i = i.wrapping_sub(1);
                            }
                            line = lines + (self.i32(editor + field::SceneEditor_line) + 1) * 288;
                            self.memset(line, 0, 288);
                            self.memcpy(line + field::SceneLine_text, data::defaultDialogue, 8);
                            self.put_u16(line + field::SceneLine_length, 4);
                            self.put_i8(line + field::SceneLine_speed, 7);
                            self.put_i8(line + field::SceneLine_fontSize, 1);
                            self.put_i8(line + field::SceneLine_textColor, 1);
                            {
                                let place = (scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1;
                                self.put_i8(place, self.i8(place).wrapping_add(1));
                            };
                            self.put_i32(editor + field::SceneEditor_timer, 0);
                            self.put_i32(editor + field::SceneEditor_step, 15);
                            self.playSound(5, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 3);
                        self.playSound(40, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_line,
                            if (self.i32(editor + field::SceneEditor_line) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_line) + dy)
                                > ((self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1)
                            {
                                (self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1
                            } else {
                                self.i32(editor + field::SceneEditor_line) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                15 => {
                    self.put_i32(
                        editor + field::SceneEditor_timer,
                        self.i32(editor + field::SceneEditor_timer).wrapping_add(1),
                    );
                    if self.i32(editor + field::SceneEditor_timer) > 18 {
                        self.put_i32(editor + field::SceneEditor_step, 2);
                    }
                    break 'cases4;
                }
                3 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(editor + field::SceneEditor_timer, 0);
                        self.put_i32(editor + field::SceneEditor_step, 16);
                        self.playSound(79, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 4);
                        self.playSound(40, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_line,
                            if (self.i32(editor + field::SceneEditor_line) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_line) + dy)
                                > ((self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1)
                            {
                                (self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1
                            } else {
                                self.i32(editor + field::SceneEditor_line) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                16 => {
                    self.put_i32(
                        editor + field::SceneEditor_timer,
                        self.i32(editor + field::SceneEditor_timer).wrapping_add(1),
                    );
                    if self.i32(editor + field::SceneEditor_timer) > 18 {
                        lines2 = (scenes + field::MissionScenes_lines)
                            + self.i32(editor + field::SceneEditor_scene) * 18432;
                        i = self.i32(editor + field::SceneEditor_line);
                        'cycle9: while i
                            < ((self.i8((scenes + field::MissionScenes_count)
                                + self.i32(editor + field::SceneEditor_scene) * 1)
                                as i32)
                                - 1)
                        {
                            self.memcpy(lines2 + i * 288, lines2 + (i + 1) * 288, 288);
                            i = i.wrapping_add(1);
                        }
                        if (self.i8((scenes + field::MissionScenes_count)
                            + self.i32(editor + field::SceneEditor_scene) * 1)
                            as i32)
                            <= 1
                        {
                            self.memset(lines2, 0, 288);
                            self.memcpy(
                                (lines2 + 0) + field::SceneLine_text,
                                data::defaultDialogue,
                                8,
                            );
                            self.put_u16((lines2 + 0) + field::SceneLine_length, 4);
                        } else {
                            {
                                let place = (scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1;
                                self.put_i8(place, self.i8(place).wrapping_sub(1));
                            };
                            self.put_i32(
                                editor + field::SceneEditor_line,
                                if self.i32(editor + field::SceneEditor_line) < 0 {
                                    0
                                } else if self.i32(editor + field::SceneEditor_line)
                                    > ((self.i8((scenes + field::MissionScenes_count)
                                        + self.i32(editor + field::SceneEditor_scene) * 1)
                                        as i32)
                                        - 1)
                                {
                                    (self.i8((scenes + field::MissionScenes_count)
                                        + self.i32(editor + field::SceneEditor_scene) * 1)
                                        as i32)
                                        - 1
                                } else {
                                    self.i32(editor + field::SceneEditor_line)
                                },
                            );
                        }
                        self.put_i32(editor + field::SceneEditor_step, 3);
                    }
                    break 'cases4;
                }
                4 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_savedValue,
                            self.i32(editor + field::SceneEditor_line),
                        );
                        self.put_i32(editor + field::SceneEditor_step, 17);
                        self.playSound(5, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 5);
                        self.playSound(40, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_line,
                            if (self.i32(editor + field::SceneEditor_line) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_line) + dy)
                                > ((self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1)
                            {
                                (self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1
                            } else {
                                self.i32(editor + field::SceneEditor_line) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                17 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if ((self.i8((scenes + field::MissionScenes_count)
                            + self.i32(editor + field::SceneEditor_scene) * 1)
                            as i32)
                            + 1)
                            < 64
                        {
                            lines3 = (scenes + field::MissionScenes_lines)
                                + self.i32(editor + field::SceneEditor_scene) * 18432;
                            i = (self.i8((scenes + field::MissionScenes_count)
                                + self.i32(editor + field::SceneEditor_scene) * 1)
                                as i32)
                                - 1;
                            'cycle10: while i > self.i32(editor + field::SceneEditor_line) {
                                self.memcpy(lines3 + (i + 1) * 288, lines3 + i * 288, 288);
                                i = i.wrapping_sub(1);
                            }
                            if self.i32(editor + field::SceneEditor_savedValue)
                                > self.i32(editor + field::SceneEditor_line)
                            {
                                self.put_i32(
                                    editor + field::SceneEditor_savedValue,
                                    self.i32(editor + field::SceneEditor_savedValue)
                                        .wrapping_add(1),
                                );
                            }
                            self.memcpy(
                                lines3 + (self.i32(editor + field::SceneEditor_line) + 1) * 288,
                                lines3 + self.i32(editor + field::SceneEditor_savedValue) * 288,
                                288,
                            );
                            {
                                let place = (scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1;
                                self.put_i8(place, self.i8(place).wrapping_add(1));
                            };
                            self.put_i32(editor + field::SceneEditor_timer, 0);
                            self.put_i32(editor + field::SceneEditor_step, 18);
                            self.playSound(5, 4095, 4095);
                        }
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 4);
                        self.playSound(5, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_line,
                            if (self.i32(editor + field::SceneEditor_line) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_line) + dy)
                                > ((self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1)
                            {
                                (self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1
                            } else {
                                self.i32(editor + field::SceneEditor_line) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                18 => {
                    self.put_i32(
                        editor + field::SceneEditor_timer,
                        self.i32(editor + field::SceneEditor_timer).wrapping_add(1),
                    );
                    if self.i32(editor + field::SceneEditor_timer) > 18 {
                        self.put_i32(editor + field::SceneEditor_step, 17);
                    }
                    break 'cases4;
                }
                6 => {
                    if (self.u32(data::buttonsPressed) & ((8192 | 0x4000) as u32)) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_option,
                            if (self.i32(editor + field::SceneEditor_option) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_option) + dy) > 4 {
                                4
                            } else {
                                self.i32(editor + field::SceneEditor_option) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    } else if dx != 0 {
                        match self.i32(editor + field::SceneEditor_option) {
                            0 => {
                                self.put_i8(
                                    line + field::SceneLine_speed,
                                    (if ((self.i8(line + field::SceneLine_speed) as i32) + dx) < 0 {
                                        0
                                    } else if ((self.i8(line + field::SceneLine_speed) as i32) + dx)
                                        > 16
                                    {
                                        16
                                    } else {
                                        (self.i8(line + field::SceneLine_speed) as i32) + dx
                                    }) as i8,
                                );
                            }
                            1 => {
                                self.put_i8(
                                    line + field::SceneLine_fontSize,
                                    (if ((self.i8(line + field::SceneLine_fontSize) as i32) + dx)
                                        < 0
                                    {
                                        0
                                    } else if ((self.i8(line + field::SceneLine_fontSize) as i32)
                                        + dx)
                                        > 2
                                    {
                                        2
                                    } else {
                                        (self.i8(line + field::SceneLine_fontSize) as i32) + dx
                                    }) as i8,
                                );
                            }
                            2 => {
                                self.put_i8(
                                    line + field::SceneLine_textColor,
                                    (if ((self.i8(line + field::SceneLine_textColor) as i32) + dx)
                                        < 0
                                    {
                                        0
                                    } else if ((self.i8(line + field::SceneLine_textColor) as i32)
                                        + dx)
                                        > 5
                                    {
                                        5
                                    } else {
                                        (self.i8(line + field::SceneLine_textColor) as i32) + dx
                                    }) as i8,
                                );
                            }
                            3 => {
                                self.put_i8(
                                    line + field::SceneLine_balloonColor,
                                    (if ((self.i8(line + field::SceneLine_balloonColor) as i32)
                                        + dx)
                                        < 0
                                    {
                                        0
                                    } else if ((self.i8(line + field::SceneLine_balloonColor)
                                        as i32)
                                        + dx)
                                        > 5
                                    {
                                        5
                                    } else {
                                        (self.i8(line + field::SceneLine_balloonColor) as i32) + dx
                                    }) as i8,
                                );
                            }
                            4 => {
                                self.put_i8(
                                    line + field::SceneLine_balloonStyle,
                                    (if ((self.i8(line + field::SceneLine_balloonStyle) as i32)
                                        + dx)
                                        < 0
                                    {
                                        0
                                    } else if ((self.i8(line + field::SceneLine_balloonStyle)
                                        as i32)
                                        + dx)
                                        > 3
                                    {
                                        3
                                    } else {
                                        (self.i8(line + field::SceneLine_balloonStyle) as i32) + dx
                                    }) as i8,
                                );
                            }
                            _ => {}
                        }
                        self.put_i32(editor + field::SceneEditor_adjust, 2);
                        self.playSound(23, 4095, 4095);
                    }
                    self.loadScenePortrait(editor, self.i8(line + field::SceneLine_speaker) as i32);
                    break 'cases4;
                }
                5 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_savedValue,
                            self.i32(editor + field::SceneEditor_line),
                        );
                        self.put_i32(editor + field::SceneEditor_step, 19);
                        self.playSound(79, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(84, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 1);
                        self.playSound(40, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_line,
                            if (self.i32(editor + field::SceneEditor_line) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_line) + dy)
                                > ((self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1)
                            {
                                (self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1
                            } else {
                                self.i32(editor + field::SceneEditor_line) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                19 => {
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if (self.i32(editor + field::SceneEditor_savedValue)
                            < self.i32(editor + field::SceneEditor_line))
                            || (self.i32(editor + field::SceneEditor_savedValue)
                                > (self.i32(editor + field::SceneEditor_line) + 1))
                        {
                            self.put_i32(editor + field::SceneEditor_timer, 0);
                            self.put_i32(editor + field::SceneEditor_step, 20);
                        } else {
                            self.put_i32(editor + field::SceneEditor_step, 5);
                        }
                        self.playSound(5, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 5);
                        self.playSound(5, 4095, 4095);
                    } else if dy != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_line,
                            if (self.i32(editor + field::SceneEditor_line) + dy) < 0 {
                                0
                            } else if (self.i32(editor + field::SceneEditor_line) + dy)
                                > ((self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1)
                            {
                                (self.i8((scenes + field::MissionScenes_count)
                                    + self.i32(editor + field::SceneEditor_scene) * 1)
                                    as i32)
                                    - 1
                            } else {
                                self.i32(editor + field::SceneEditor_line) + dy
                            },
                        );
                        self.put_i32(editor + field::SceneEditor_cursor, 2);
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases4;
                }
                20 => {
                    self.put_i32(
                        editor + field::SceneEditor_timer,
                        self.i32(editor + field::SceneEditor_timer).wrapping_add(1),
                    );
                    if self.i32(editor + field::SceneEditor_timer) > 18 {
                        lines4 = (scenes + field::MissionScenes_lines)
                            + self.i32(editor + field::SceneEditor_scene) * 18432;
                        self.memcpy(
                            saved,
                            ((scenes + field::MissionScenes_lines)
                                + self.i32(editor + field::SceneEditor_scene) * 18432)
                                + self.i32(editor + field::SceneEditor_savedValue) * 288,
                            288,
                        );
                        if self.i32(editor + field::SceneEditor_savedValue)
                            < self.i32(editor + field::SceneEditor_line)
                        {
                            i = self.i32(editor + field::SceneEditor_savedValue);
                            'cycle12: while i < self.i32(editor + field::SceneEditor_line) {
                                self.memcpy(lines4 + i * 288, lines4 + (i + 1) * 288, 288);
                                i = i.wrapping_add(1);
                            }
                        } else if self.i32(editor + field::SceneEditor_savedValue)
                            > (self.i32(editor + field::SceneEditor_line) + 1)
                        {
                            i = self.i32(editor + field::SceneEditor_savedValue);
                            'cycle13: while i > (self.i32(editor + field::SceneEditor_line) + 1) {
                                self.memcpy(lines4 + i * 288, lines4 + (i - 1) * 288, 288);
                                i = i.wrapping_sub(1);
                            }
                        }
                        self.memcpy(lines4 + i * 288, saved, 288);
                        self.put_i32(editor + field::SceneEditor_step, 5);
                    }
                    break 'cases4;
                }
                7 => {
                    self.put_i32(editor + field::SceneEditor_helpScroll, 0);
                    self.put_i32(editor + field::SceneEditor_step, 21);
                    choice4 = 21;
                    continue 'cases4;
                }
                21 => {
                    if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_step,
                            self.i32(editor + field::SceneEditor_savedValue),
                        );
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 16) != 0
                    {
                        self.put_i32(
                            editor + field::SceneEditor_helpScroll,
                            if (self.i32(editor + field::SceneEditor_helpScroll) - 8) > 0 {
                                self.i32(editor + field::SceneEditor_helpScroll) - 8
                            } else {
                                0
                            },
                        );
                    } else if ((self.u32(data::buttonsHeld) | self.u32(data::analogHeld)) & 64) != 0
                    {
                        self.put_i32(
                            editor + field::SceneEditor_helpScroll,
                            if (self.i32(editor + field::SceneEditor_helpScroll) + 8) < 144 {
                                self.i32(editor + field::SceneEditor_helpScroll) + 8
                            } else {
                                144
                            },
                        );
                    }
                    break 'cases4;
                }
                8 => {
                    self.startSaveTask(6, 0, editor + field::SceneEditor_loaded);
                    self.put_i32(editor + field::SceneEditor_speakerMenu, 1);
                    self.put_i32(editor + field::SceneEditor_step, 22);
                    choice4 = 22;
                    continue 'cases4;
                }
                22 => {
                    if self.i32(editor + field::SceneEditor_loaded) != 0 {
                        self.put_i32(
                            editor + field::SceneEditor_step,
                            self.i32(editor + field::SceneEditor_savedValue),
                        );
                    }
                    break 'cases4;
                }
                23 => {
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        editor + field::SceneEditor_step,
                        self.i32(editor + field::SceneEditor_step).wrapping_add(1),
                    );
                    self.stopMusic(1);
                    break 'cases4;
                }
                24 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(editor + field::SceneEditor_step, 25);
                    }
                    break 'cases4;
                }
                25 => {
                    self.freeTextureGroup(data::cutsceneTextures);
                    self.freeTexture(self.i32(data::cutsceneImages + field::TextureEntry_id));
                    self.freeTexture(138);
                    self.put_i32(self.i32(editor + field::SceneEditor_done), 2);
                    self.endTask(editor + field::SceneEditor_task);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawSceneEditor(editor);
    }
    pub(crate) fn loadScenePortrait(&self, editor: i32, mut speaker: i32) {
        let scenes: i32 = data::currentStage + field::MissionStage_scenes;
        if speaker >= 10 {
            self.freeTexture(138);
            self.put_i32(editor + field::SceneEditor_portrait, -1);
            return;
        }
        speaker = self.i8((scenes + field::MissionScenes_portrait) + speaker) as i32;
        if (speaker < 0) || (speaker >= 43) {
            return;
        }
        if (self.i32(editor + field::SceneEditor_portrait) != speaker)
            && (self.i32(editor + field::SceneEditor_portraitLoaded) != 0)
        {
            self.put_i32(editor + field::SceneEditor_portrait, speaker);
            self.freeTexture(138);
            self.loadTexture(
                138,
                data::cutsceneArchive,
                self.i32(
                    (data::cutsceneImages
                        + (self.i32(editor + field::SceneEditor_portrait) + 1) * 16)
                        + field::TextureEntry_offset,
                ),
                self.i32(
                    (data::cutsceneImages
                        + (self.i32(editor + field::SceneEditor_portrait) + 1) * 16)
                        + field::TextureEntry_size,
                ),
                0,
                editor + field::SceneEditor_portraitLoaded,
            );
        }
    }
    pub(crate) fn drawSceneLine(&self, task: i32, index: i32, top: i32, alpha: u32) {
        let locals = self.locals(32);
        let mut editor: i32 = 0;
        let mut scenes: i32 = 0;
        let mut line: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut width: i32 = 0;
        let mut blue: i32 = 0;
        let mut green: i32 = 0;
        let mut red: i32 = 0;
        let mut shadow: i32 = 0;
        let caption = locals.at(0);
        let sound = locals.at(16);
        let mut cue: i32 = 0;
        editor = task;
        scenes = data::currentStage + field::MissionStage_scenes;
        line = ((scenes + field::MissionScenes_lines)
            + self.i32(editor + field::SceneEditor_scene) * 18432)
            + index * 288;
        if self.i32(editor + field::SceneEditor_line) == index {
            self.bindTexture(80);
            if self.i32(editor + field::SceneEditor_field) == 0 {
                self.drawSprite(
                    132,
                    (top - 4) as i16,
                    0,
                    32,
                    32,
                    80,
                    144,
                    32,
                    32,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            }
            if self.i32(editor + field::SceneEditor_field) == 1 {
                self.drawSprite(
                    180,
                    (top - 4) as i16,
                    0,
                    32,
                    32,
                    80,
                    144,
                    32,
                    32,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            }
        }
        self.bindTexture(81);
        u = (index % 10) * 24;
        v = (index / 10) * 24;
        self.drawSprite(
            88,
            top as i16,
            0,
            24,
            24,
            u as u16,
            v as u16,
            24,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.setBlendMode(2);
        if self.i32(editor + field::SceneEditor_line) == index {
            self.drawSprite(
                88,
                top as i16,
                0,
                24,
                24,
                u as u16,
                v as u16,
                24,
                24,
                (alpha as u32).wrapping_shl(24) | 0x7e9f,
            );
        }
        self.setBlendMode(1);
        self.drawSprite(
            84,
            (top + 16) as i16,
            0,
            384,
            16,
            244,
            0,
            8,
            16,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        if self.i32(editor + field::SceneEditor_line) == index {
            self.drawSprite(
                84,
                (top + 16) as i16,
                0,
                384,
                16,
                244,
                16,
                8,
                16,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
        }
        self.setFontSize(20, 20);
        self.setFontColor((alpha as u8) as u32, 255, 255, 255);
        if (self.i8(line + field::SceneLine_speaker) as i32) == 10 {
            self.memset(caption, 0, 4);
            self.put_u16(caption + 0, 1457);
            self.put_u16(caption + 2, 282);
            self.drawCenteredText(148.0f32, (top + 12) as f32, caption, 2, 0, 0);
        } else if (self.i8(line + field::SceneLine_speaker) as i32) > 10 {
            self.memset(sound, 0, 4);
            self.put_u16(sound + 0, 844);
            self.put_u16(sound + 2, 2161);
            self.drawCenteredText(148.0f32, (top + 12) as f32, sound, 2, 0, 0);
        } else {
            self.drawCenteredText(
                148.0f32,
                (top + 12) as f32,
                (scenes + field::MissionScenes_name)
                    + (self.i8(line + field::SceneLine_speaker) as i32) * 16,
                if (self.u16(
                    (scenes + field::MissionScenes_nameLength)
                        + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                ) as i32)
                    > 3
                {
                    3
                } else {
                    self.u16(
                        (scenes + field::MissionScenes_nameLength)
                            + (self.i8(line + field::SceneLine_speaker) as i32) * 2,
                    ) as i32
                },
                0,
                0,
            );
        }
        self.bindTexture(81);
        if (self.i8(line + field::SceneLine_speaker) as i32) < 10 {
            u = ((self.i8(line + field::SceneLine_expression) as i32) % 5) * 24;
            v = ((self.i8(line + field::SceneLine_expression) as i32) / 5) * 24;
            self.drawSprite(
                184,
                top as i16,
                0,
                24,
                24,
                u as u16,
                (v + 176) as u16,
                24,
                24,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
        } else {
            self.drawSprite(
                184,
                top as i16,
                0,
                24,
                24,
                24,
                200,
                24,
                24,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
        }
        self.drawSprite(
            216,
            top as i16,
            0,
            248,
            24,
            0,
            232,
            248,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        if self.i32(editor + field::SceneEditor_line) == index {
            self.bindTexture(80);
            if self.i32(editor + field::SceneEditor_field) == 2 {
                self.drawSprite(
                    216,
                    (top - 4) as i16,
                    0,
                    32,
                    32,
                    80,
                    144,
                    32,
                    32,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            }
        }
        if (self.i8(line + field::SceneLine_speaker) as i32) < 11 {
            match self.i8(line + field::SceneLine_fontSize) as i32 {
                0 => {
                    x = 220;
                    y = top + 7;
                    self.setFontSize(10, 10);
                    width = 24;
                }
                1 => {
                    x = 220;
                    y = top + 4;
                    self.setFontSize(16, 16);
                    width = 15;
                }
                2 => {
                    x = 220;
                    y = top + 2;
                    self.setFontSize(20, 20);
                    width = 12;
                }
                _ => {}
            }
            match (self.i8(line + field::SceneLine_textColor) as i32) % 6 {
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
            self.setFontColor(
                255,
                (shadow as u8) as u32,
                (shadow as u8) as u32,
                (shadow as u8) as u32,
            );
            if (self.i8(line + field::SceneLine_textColor) as i32) >= 6 {
                self.drawText(
                    (x + 1) as f32,
                    (y + 1) as f32,
                    line + field::SceneLine_text,
                    if width < (self.u16(line + field::SceneLine_length) as i32) {
                        width
                    } else {
                        self.u16(line + field::SceneLine_length) as i32
                    },
                    0,
                    0,
                );
            }
            self.setFontColor(
                (alpha as u8) as u32,
                (blue as u8) as u32,
                (green as u8) as u32,
                (red as u8) as u32,
            );
            self.drawText(
                x as f32,
                y as f32,
                line + field::SceneLine_text,
                if width < (self.u16(line + field::SceneLine_length) as i32) {
                    width
                } else {
                    self.u16(line + field::SceneLine_length) as i32
                },
                0,
                0,
            );
        } else {
            cue = (self.i8(line + field::SceneLine_speaker) as i32) - 11;
            x = 220;
            y = top + 4;
            self.setFontSize(16, 16);
            width = 4;
            self.setFontColor((alpha as u8) as u32, 0, 0, 0);
            self.drawText(
                x as f32,
                y as f32,
                data::sceneCueNames + cue * 8,
                width,
                0,
                0,
            );
        }
    }
}
