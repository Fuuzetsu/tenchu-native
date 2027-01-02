use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cursorVector(&self, v: i32, x: f32, y: f32, z: f32, w: f32) {
        self.put_f32(v + field::Vec4_x, x);
        self.put_f32(v + field::Vec4_y, y);
        self.put_f32(v + field::Vec4_z, z);
        self.put_f32(v + field::Vec4_w, w);
    }
    pub(crate) fn addCursorMove(&self, dst: i32, src: i32) {
        let move_: i32 = dst;
        let axis: i32 = src;
        self.put_f32(move_, self.f32(move_) + self.f32(axis));
        self.put_f32(move_ + 8, self.f32(move_ + 8) + self.f32(axis + 8));
    }
    pub(crate) fn updateMapEditor(&self, task: i32) {
        let locals = self.locals(656);
        let mut stickPressed: u32 = 0;
        let mut stick: u32 = 0;
        let mut held: u32 = 0;
        let mut i: i32 = 0;
        let mut direction: i32 = 0;
        let mut actor: i32 = 0;
        let mut changed: i32 = 0;
        let mut pressed: u32 = 0;
        let mut repeat: u32 = 0;
        let mut editor: i32 = 0;
        let mut variants: i32 = 0;
        let mut shape: i32 = 0;
        let mut result: i32 = 0;
        let mut result2: i32 = 0;
        let mut id: i32 = 0;
        let mut inserted: i32 = 0;
        let delta = locals.at(0);
        let move_ = locals.at(16);
        let left = locals.at(32);
        let right = locals.at(48);
        let down = locals.at(64);
        let up = locals.at(80);
        let base = locals.at(96);
        let turn = locals.at(160);
        let mut last: i32 = 0;
        let mut last2: i32 = 0;
        let mut facing: i32 = 0;
        let mut turnType: i32 = 0;
        let mut count: i32 = 0;
        let mut step: i32 = 0;
        let mut step2: i32 = 0;
        let mut step3: i32 = 0;
        let layer = locals.at(224);
        let z = locals.at(240);
        let x = locals.at(256);
        let mut result3: i32 = 0;
        let mut partner: i32 = 0;
        let mut layer2: u32 = 0;
        let mut z2: u32 = 0;
        let mut x2: u32 = 0;
        let mut direction2: i8 = 0;
        let mut result4: i32 = 0;
        let mut previous: i32 = 0;
        let mut count2: i32 = 0;
        let mut last3: i32 = 0;
        let mut route: i32 = 0;
        let mut facing2: i32 = 0;
        let mut step4: i32 = 0;
        let mut cmd: i32 = 0;
        let mut angle: i32 = 0;
        let move_2 = locals.at(272);
        let left2 = locals.at(288);
        let right2 = locals.at(304);
        let down2 = locals.at(320);
        let up2 = locals.at(336);
        let base2 = locals.at(352);
        let turn2 = locals.at(416);
        let mut variants2: i32 = 0;
        let mut shape2: i32 = 0;
        let mut target: i32 = 0;
        let mut target2: i32 = 0;
        let mut object: i32 = 0;
        let mut tile: i32 = 0;
        let mut object2: i32 = 0;
        let mut object3: i32 = 0;
        let mut object4: i32 = 0;
        let mut direction3: i32 = 0;
        let mut result5: i32 = 0;
        let mut result6: i32 = 0;
        let mut result7: i32 = 0;
        let mut result8: i32 = 0;
        let mut index: i32 = 0;
        let mut preview: i32 = 0;
        let mut angle2: i32 = 0;
        let mut object5: i32 = 0;
        let mut object6: i32 = 0;
        let mut data: i32 = 0;
        let mut model: i32 = 0;
        let mut icon: i32 = 0;
        let up3 = locals.at(480);
        let eye = locals.at(496);
        let focus = locals.at(512);
        let base3 = locals.at(528);
        let pitch = locals.at(592);
        let mut z3: f32 = 0.0f32;
        let mut x3: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut position: i32 = 0;
        let mut position2: i32 = 0;
        editor = task;
        held = self.u32(data::buttonsHeld);
        pressed = self.u32(data::buttonsPressed);
        repeat = self.u32(data::digitalRepeat);
        stick = self.u32(data::analogHeld);
        stickPressed = self.u32(data::analogPressed);
        let mut choice1 = self.i32(editor + field::MapEditor_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(editor + field::MapEditor_menuOpen, 0);
                    self.put_i32(editor + field::MapEditor_command, 0);
                    self.put_i32(editor + field::MapEditor_category, 3);
                    self.put_i32(editor + field::MapEditor_x, 2);
                    self.put_i32(editor + field::MapEditor_z, 2);
                    self.put_i32(editor + field::MapEditor_rotation, 0);
                    self.put_i32(editor + field::MapEditor_direction, 0);
                    self.put_i32(editor + field::MapEditor_variant, 0);
                    self.put_i32(editor + field::MapEditor_layer, 1);
                    self.put_i32(editor + field::MapEditor_paletteOpen, 0);
                    self.put_i32(
                        editor + field::MapEditor_selected,
                        (editor + field::MapEditor_selection)
                            + (if self.i32(editor + field::MapEditor_category) == 3 {
                                self.i32(editor + field::MapEditor_category)
                                    + self.i32(editor + field::MapEditor_layer)
                            } else {
                                self.i32(editor + field::MapEditor_category)
                            }) * 4,
                    );
                    self.put_i32(editor + field::MapEditor_objectSelected, 0);
                    self.put_i32(editor + field::MapEditor_object, -1);
                    self.put_i32(editor + field::MapEditor_commandTimer, 0);
                    self.put_f32(editor + field::MapEditor_commandSlide, 0.0f32);
                    self.put_f32(editor + field::MapEditor_arrowSlide, 0.0f32);
                    self.put_i32(editor + field::MapEditor_visibleChoices, 0);
                    self.put_i32(editor + field::MapEditor_choiceSlide, 48);
                    self.put_i32(editor + field::MapEditor_cursorYaw, 0);
                    self.put_i32(editor + field::MapEditor_itemPulse, 0);
                    self.put_i32(editor + field::MapEditor_highlight, 0);
                    self.put_i32(editor + field::MapEditor_dimming, 0);
                    self.put_i32(editor + field::MapEditor_cursorBrightness, 255);
                    self.put_i32(editor + field::MapEditor_cursorDimming, 1);
                    self.put_i32(editor + field::MapEditor_editingRoute, 0);
                    self.put_i32(editor + field::MapEditor_hasPlacement, 0);
                    self.put_i32(editor + field::MapEditor_actionMenu, 0);
                    self.put_i32(editor + field::MapEditor_extendingRoute, 0);
                    self.put_i32(editor + field::MapEditor_placement, -1);
                    self.put_i32(editor + field::MapEditor_routeStep, -1);
                    self.put_i32(editor + field::MapEditor_routeMode, 0);
                    self.put_i32(editor + field::MapEditor_routeAction, 0);
                    self.put_i32(editor + field::MapEditor_hasItem, 0);
                    self.put_i32(
                        (editor + field::MapEditor_selection) + 0,
                        self.put_i32(
                            (editor + field::MapEditor_selection) + 4,
                            self.put_i32(
                                (editor + field::MapEditor_selection) + 8,
                                self.put_i32(
                                    (editor + field::MapEditor_selection) + 12,
                                    self.put_i32(
                                        (editor + field::MapEditor_selection) + 16,
                                        self.put_i32(
                                            (editor + field::MapEditor_selection) + 20,
                                            self.put_i32(
                                                (editor + field::MapEditor_selection) + 24,
                                                1,
                                            ),
                                        ),
                                    ),
                                ),
                            ),
                        ),
                    );
                    self.put_i32(editor + field::MapEditor_cameraDistance, 1000);
                    self.put_i32(editor + field::MapEditor_cameraAngle, 0);
                    self.put_i32(editor + field::MapEditor_cameraPitch, 3);
                    self.put_i32(
                        editor + field::MapEditor_viewAngle,
                        self.i32(editor + field::MapEditor_cameraAngle),
                    );
                    i = 0;
                    'cycle2: while i < 102 {
                        self.memset((editor + field::MapEditor_markers) + i * 18, 0, 18);
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(editor + field::MapEditor_markerCount, 0);
                    self.put_i32(editor + field::MapEditor_water, 0);
                    self.startWater();
                    self.put_i32(editor + field::MapEditor_mapMode, 0);
                    self.put_i32(editor + field::MapEditor_miniMapMode, 0);
                    self.put_i32(editor + field::MapEditor_prompt, 0);
                    self.showTileHighlight();
                    self.moveTileHighlight(
                        self.i32(editor + field::MapEditor_layer),
                        self.i32(editor + field::MapEditor_z),
                        self.i32(editor + field::MapEditor_x),
                    );
                    self.setTileHighlightColor(
                        (((self
                            .i32(editor + field::MapEditor_highlight)
                            .wrapping_shl(16)
                            | 0xff0000)
                            | self
                                .i32(editor + field::MapEditor_highlight)
                                .wrapping_shl(8))
                            | 255) as u32,
                    );
                    self.initDoors();
                    self.startPitfalls();
                    self.put_u32(data::stageExitFlags, 0);
                    self.startMiniMap(
                        editor + field::MapEditor_miniMapMode,
                        editor + field::MapEditor_layer,
                    );
                    self.setMapDrawing(0);
                    self.setRepeatRate(0, 15, 2);
                    self.put_i32(editor + field::MapEditor_step, 1);
                    break 'cases1;
                }
                1 => {
                    if self.i32(editor + field::MapEditor_dimming) != 0 {
                        {
                            let place = editor + field::MapEditor_highlight;
                            self.put_i32(place, self.i32(place) - 12);
                        };
                        if self.i32(editor + field::MapEditor_highlight) < 0 {
                            self.put_i32(editor + field::MapEditor_highlight, 0);
                            self.put_i32(
                                editor + field::MapEditor_dimming,
                                1 - self.i32(editor + field::MapEditor_dimming),
                            );
                        }
                    } else {
                        {
                            let place = editor + field::MapEditor_highlight;
                            self.put_i32(place, self.i32(place) + 12);
                        };
                        if self.i32(editor + field::MapEditor_highlight) > 255 {
                            self.put_i32(editor + field::MapEditor_highlight, 255);
                            self.put_i32(
                                editor + field::MapEditor_dimming,
                                1 - self.i32(editor + field::MapEditor_dimming),
                            );
                        }
                    }
                    self.setTileHighlightColor(
                        (((self
                            .i32(editor + field::MapEditor_highlight)
                            .wrapping_shl(16) as u32)
                            | 0xff000000)
                            | (self
                                .i32(editor + field::MapEditor_highlight)
                                .wrapping_shl(8) as u32))
                            | 255,
                    );
                    if !(self.i32(editor + field::MapEditor_editingRoute) != 0)
                        && ((pressed & 1) != 0)
                    {
                        self.put_i32(
                            editor + field::MapEditor_menuOpen,
                            1 - self.i32(editor + field::MapEditor_menuOpen),
                        );
                        if self.i32(editor + field::MapEditor_menuOpen) == 0 {
                            self.playSound(26, 4095, 4095);
                        } else if self.i32(editor + field::MapEditor_menuOpen) == 1 {
                            self.playSound(25, 4095, 4095);
                        }
                        break 'cases1;
                    }
                    if (self.i32(data::mapError) != -1) && (pressed != 0) {
                        self.put_i32(data::mapError, -1);
                        self.put_i32(data::mapErrorTimer, 30);
                    }
                    if ((pressed & 8) != 0) && !(self.i32(editor + field::MapEditor_menuOpen) != 0)
                    {
                        self.put_i32(
                            editor + field::MapEditor_mapMode,
                            self.i32(editor + field::MapEditor_mapMode).wrapping_add(1),
                        );
                        if self.i32(editor + field::MapEditor_mapMode) >= 3 {
                            self.put_i32(editor + field::MapEditor_mapMode, 0);
                        }
                        if self.i32(editor + field::MapEditor_mapMode) == 0 {
                            self.put_i32(editor + field::MapEditor_miniMapMode, 0);
                        } else {
                            self.put_i32(editor + field::MapEditor_miniMapMode, 2);
                        }
                        self.playSound(44, 4095, 4095);
                    }
                    if self.i32(editor + field::MapEditor_menuOpen) == 1 {
                        if (repeat & 16) != 0 {
                            self.put_i32(
                                editor + field::MapEditor_command,
                                self.i32(editor + field::MapEditor_command).wrapping_sub(1),
                            );
                            self.playSound(21, 4095, 4095);
                            self.put_i32(editor + field::MapEditor_commandTimer, 2);
                        }
                        if (repeat & 64) != 0 {
                            self.put_i32(
                                editor + field::MapEditor_command,
                                self.i32(editor + field::MapEditor_command).wrapping_add(1),
                            );
                            self.playSound(21, 4095, 4095);
                            self.put_i32(editor + field::MapEditor_commandTimer, 2);
                        }
                        if self.i32(editor + field::MapEditor_command) < 0 {
                            self.put_i32(editor + field::MapEditor_command, 6);
                        }
                        if self.i32(editor + field::MapEditor_command) >= 7 {
                            self.put_i32(editor + field::MapEditor_command, 0);
                        }
                        if (pressed & 8192) != 0 {
                            if self.i32(editor + field::MapEditor_command) <= 0 {
                                self.put_i32(
                                    editor + field::MapEditor_menuOpen,
                                    1 - self.i32(editor + field::MapEditor_menuOpen),
                                );
                                self.playSound(22, 4095, 4095);
                            } else if self.i32(editor + field::MapEditor_command) == 6 {
                                self.put_i32(editor + field::MapEditor_answer, 1);
                                self.put_i32(editor + field::MapEditor_answerTimer, 0);
                                self.put_f32(editor + field::MapEditor_answerSlide, 0.0f32);
                                self.playSound(22, 4095, 4095);
                                self.put_i32(editor + field::MapEditor_prompt, 1);
                                self.put_i32(editor + field::MapEditor_step, 17);
                            } else if self.i32(editor + field::MapEditor_command) == 5 {
                                self.playSound(22, 4095, 4095);
                                self.saveStageMap(data::stageMap);
                                self.put_i32(editor + field::MapEditor_result, 0);
                                self.startSaveTask(6, 0, editor + field::MapEditor_result);
                                self.put_i32(editor + field::MapEditor_step, 2);
                            } else if self.i32(editor + field::MapEditor_command) == 3 {
                                self.requestFade(5, 0x40000000);
                                self.stopMusic(1);
                                self.playSound(22, 4095, 4095);
                                self.hideTileHighlight();
                                self.put_i32(editor + field::MapEditor_reserved4C, 0);
                                self.put_i32(editor + field::MapEditor_step, 9);
                            } else if self.i32(editor + field::MapEditor_command) == 1 {
                                if self.i8(data::currentStage + field::MissionStage_gameMode) != 0 {
                                    self.playSound(27, 4095, 4095);
                                } else {
                                    self.saveStageMap(data::stageMap);
                                    self.requestFade(5, 0x40000000);
                                    self.stopMusic(1);
                                    self.playSound(22, 4095, 4095);
                                    self.hideTileHighlight();
                                    self.put_i32(editor + field::MapEditor_step, 3);
                                }
                            } else if self.i32(editor + field::MapEditor_command) == 2 {
                                self.saveStageMap(data::stageMap);
                                self.requestFade(5, 0x40000000);
                                self.stopMusic(1);
                                self.playSound(22, 4095, 4095);
                                self.put_i32(editor + field::MapEditor_step, 16);
                            } else if self.i32(editor + field::MapEditor_command) == 4 {
                                self.requestFade(5, 0x40000000);
                                self.stopMusic(1);
                                self.playSound(22, 4095, 4095);
                                self.hideTileHighlight();
                                self.put_i32(editor + field::MapEditor_step, 6);
                            }
                        }
                        break 'cases1;
                    }
                    if ((held & 256) != 0)
                        && !(self.i32(editor + field::MapEditor_editingRoute) != 0)
                    {
                        changed = 0;
                        self.put_i32(editor + field::MapEditor_paletteOpen, 1);
                        if (pressed & 256) != 0 {
                            self.put_i32(editor + field::MapEditor_visibleChoices, 1);
                            self.playSound(44, 4095, 4095);
                        }
                        if (pressed & 16) != 0 {
                            self.put_i32(
                                editor + field::MapEditor_category,
                                self.i32(editor + field::MapEditor_category).wrapping_sub(1),
                            );
                            changed = 1;
                        }
                        if (pressed & 64) != 0 {
                            self.put_i32(
                                editor + field::MapEditor_category,
                                self.i32(editor + field::MapEditor_category).wrapping_add(1),
                            );
                            changed = 1;
                        }
                        if self.i32(editor + field::MapEditor_category) > 3 {
                            self.put_i32(editor + field::MapEditor_category, 0);
                        }
                        if self.i32(editor + field::MapEditor_category) < 0 {
                            self.put_i32(editor + field::MapEditor_category, 3);
                        }
                        if changed != 0 {
                            self.playSound(43, 4095, 4095);
                            self.put_i32(
                                editor + field::MapEditor_selected,
                                (editor + field::MapEditor_selection)
                                    + (if self.i32(editor + field::MapEditor_category) == 3 {
                                        self.i32(editor + field::MapEditor_category)
                                            + self.i32(editor + field::MapEditor_layer)
                                    } else {
                                        self.i32(editor + field::MapEditor_category)
                                    }) * 4,
                            );
                            self.put_i32(editor + field::MapEditor_rotation, 0);
                            if self.i32(editor + field::MapEditor_category) == 1 {
                                self.put_i32(
                                    editor + field::MapEditor_hasPlacement,
                                    (self.placementAt(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    ) > 0) as i32,
                                );
                            } else {
                                self.put_i32(editor + field::MapEditor_hasPlacement, 0);
                            }
                        }
                        changed = 0;
                        if (repeat & 32) != 0 {
                            {
                                let place = self.i32(editor + field::MapEditor_selected);
                                self.put_i32(place, self.i32(place).wrapping_add(1));
                            };
                            changed = 1;
                            self.playSound(42, 4095, 4095);
                        }
                        if (repeat & 128) != 0 {
                            {
                                let place = self.i32(editor + field::MapEditor_selected);
                                self.put_i32(place, self.i32(place).wrapping_sub(1));
                            };
                            changed = 1;
                            self.playSound(42, 4095, 4095);
                        }
                        if self.i32(self.i32(editor + field::MapEditor_selected)) <= 0 {
                            self.put_i32(
                                self.i32(editor + field::MapEditor_selected),
                                self.i8((data::stageMap + field::MapData_selectionLimits)
                                    + (if self.i32(editor + field::MapEditor_category) == 3 {
                                        self.i32(editor + field::MapEditor_category)
                                            + self.i32(editor + field::MapEditor_layer)
                                    } else {
                                        self.i32(editor + field::MapEditor_category)
                                    }) * 1) as i32,
                            );
                        }
                        if self.i32(self.i32(editor + field::MapEditor_selected))
                            > (self.i8((data::stageMap + field::MapData_selectionLimits)
                                + (if self.i32(editor + field::MapEditor_category) == 3 {
                                    self.i32(editor + field::MapEditor_category)
                                        + self.i32(editor + field::MapEditor_layer)
                                } else {
                                    self.i32(editor + field::MapEditor_category)
                                }) * 1) as i32)
                        {
                            self.put_i32(self.i32(editor + field::MapEditor_selected), 1);
                        }
                        if (pressed & 0x8000) != 0 {
                            self.put_i32(
                                editor + field::MapEditor_rotation,
                                self.i32(editor + field::MapEditor_rotation).wrapping_sub(1),
                            );
                        }
                        if self.i32(editor + field::MapEditor_rotation) < 0 {
                            self.put_i32(editor + field::MapEditor_rotation, 3);
                        }
                        if self.i32(editor + field::MapEditor_rotation) >= 4 {
                            self.put_i32(editor + field::MapEditor_rotation, 0);
                        }
                        if (changed != 0) && (self.i32(editor + field::MapEditor_category) == 3) {
                            variants = self.i8((self.i32(data::tileInfo)
                                + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                    as i32)
                                    + self.i32(self.i32(editor + field::MapEditor_selected)))
                                    * 16)
                                + field::TileInfo_variants)
                                as i32;
                            shape = self.u8((self.i32(data::tileInfo)
                                + ((self.i8((data::stageMap + field::MapData_tileStarts)
                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                    as i32)
                                    + self.i32(self.i32(editor + field::MapEditor_selected)))
                                    * 16)
                                + field::TileInfo_shape) as i32;
                            if (variants != 1) && (shape == 10) {
                                self.put_i32(editor + field::MapEditor_variant, variants - 1);
                            } else {
                                self.put_i32(editor + field::MapEditor_variant, 0);
                            }
                        }
                        if (pressed & 8192) != 0 {
                            result = self.applyMapSelection(editor, 0);
                            if self.i32(editor + field::MapEditor_category) == 2 {
                                if !(result != 0) {
                                    self.playSound(50, 4095, 4095);
                                } else {
                                    self.playSound(81, 4095, 4095);
                                }
                            } else if (result & 1054) != 0 {
                                self.playSound(81, 4095, 4095);
                            } else {
                                self.playSound(50, 4095, 4095);
                            }
                        }
                        if (pressed & 4096) != 0 {
                            result2 = self.applyMapSelection(editor, 3);
                            if self.i32(editor + field::MapEditor_category) == 2 {
                                if result2 == 2 {
                                    self.playSound(49, 4095, 4095);
                                } else if result2 == 1 {
                                    self.playSound(23, 4095, 4095);
                                }
                            } else if (result2 & 1054) != 0 {
                                self.playSound(81, 4095, 4095);
                            } else {
                                self.playSound(50, 4095, 4095);
                            }
                        }
                        if (pressed & 0x4000) != 0 {
                            self.eraseMapSelection(editor);
                            if self.i32(data::mapError) != -1 {
                                self.playSound(50, 4095, 4095);
                            } else {
                                self.playSound(49, 4095, 4095);
                            }
                        }
                        if self.i32(editor + field::MapEditor_category) == 2 {
                            self.put_i32(
                                editor + field::MapEditor_hasItem,
                                if self.hasItemPlacement(
                                    self.i32(editor + field::MapEditor_layer),
                                    self.i32(editor + field::MapEditor_z),
                                    self.i32(editor + field::MapEditor_x),
                                ) > 0
                                {
                                    1
                                } else {
                                    0
                                },
                            );
                        } else {
                            self.put_i32(editor + field::MapEditor_hasItem, 0);
                        }
                    } else {
                        changed = 0;
                        self.put_i32(editor + field::MapEditor_paletteOpen, 0);
                        self.put_i32(editor + field::MapEditor_reservedD0, 0);
                        if self.i32(editor + field::MapEditor_editingRoute) != 0 {
                            if (held & 256) != 0 {
                                self.put_i32(editor + field::MapEditor_actionMenu, 1);
                                if (pressed & 256) != 0 {
                                    self.playSound(44, 4095, 4095);
                                }
                                if (repeat & 0x8000) != 0 {
                                    if self.insertRouteCommand(
                                        self.i32(editor + field::MapEditor_placement),
                                        self.i32(editor + field::MapEditor_routeStep),
                                        4,
                                        1,
                                    ) != 0
                                    {
                                        self.put_i32(
                                            editor + field::MapEditor_routeStep,
                                            self.i32(editor + field::MapEditor_routeStep)
                                                .wrapping_add(1),
                                        );
                                        self.playSound(81, 4095, 4095);
                                    }
                                }
                                actor = (self.i32(data::mapData) + field::MapData_placements)
                                    + self.i32(editor + field::MapEditor_placement) * 432;
                                id = self.i32(
                                    data::specialCharacters
                                        + ((self.u8(actor + field::Placement_active) as i32) - 1)
                                            * 4,
                                );
                                if (id == 84) || (id == 134) {
                                    if (pressed & ((16 | 64) as u32)) != 0 {
                                        if self.i32(editor + field::MapEditor_routeAction) == 0 {
                                            self.put_i32(editor + field::MapEditor_routeAction, 2);
                                        } else if self.i32(editor + field::MapEditor_routeAction)
                                            == 2
                                        {
                                            self.put_i32(editor + field::MapEditor_routeAction, 0);
                                        }
                                        self.put_i32(editor + field::MapEditor_commandTimer, 2);
                                        self.playSound(21, 4095, 4095);
                                    }
                                } else if (id == 85) || (id == 135) {
                                    if (pressed & ((16 | 64) as u32)) != 0 {
                                        self.put_i32(editor + field::MapEditor_routeAction, 0);
                                        self.put_i32(editor + field::MapEditor_commandTimer, 2);
                                        self.playSound(21, 4095, 4095);
                                    }
                                } else {
                                    if (pressed & 16) != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_routeAction,
                                            self.i32(editor + field::MapEditor_routeAction)
                                                .wrapping_sub(1),
                                        );
                                        self.put_i32(editor + field::MapEditor_commandTimer, 2);
                                        self.playSound(21, 4095, 4095);
                                    }
                                    if (pressed & 64) != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_routeAction,
                                            self.i32(editor + field::MapEditor_routeAction)
                                                .wrapping_add(1),
                                        );
                                        self.put_i32(editor + field::MapEditor_commandTimer, 2);
                                        self.playSound(21, 4095, 4095);
                                    }
                                    self.put_i32(
                                        editor + field::MapEditor_routeAction,
                                        if self.i32(editor + field::MapEditor_routeAction) < 0 {
                                            self.i32(editor + field::MapEditor_routeAction) + 4
                                        } else if self.i32(editor + field::MapEditor_routeAction)
                                            > 3
                                        {
                                            self.i32(editor + field::MapEditor_routeAction) - 4
                                        } else {
                                            self.i32(editor + field::MapEditor_routeAction)
                                        },
                                    );
                                }
                                if (pressed & 8192) != 0 {
                                    inserted = 0;
                                    if self.i32(editor + field::MapEditor_routeAction) == 1 {
                                        inserted = self.insertRouteCommand(
                                            self.i32(editor + field::MapEditor_placement),
                                            self.i32(editor + field::MapEditor_routeStep),
                                            3,
                                            0,
                                        );
                                    } else if self.i32(editor + field::MapEditor_routeAction) == 0 {
                                        inserted = self.insertRouteCommand(
                                            self.i32(editor + field::MapEditor_placement),
                                            self.i32(editor + field::MapEditor_routeStep),
                                            4,
                                            1,
                                        );
                                    } else if self.i32(editor + field::MapEditor_routeAction) == 3 {
                                        inserted = self.insertRouteCommand(
                                            self.i32(editor + field::MapEditor_placement),
                                            self.i32(editor + field::MapEditor_routeStep),
                                            5,
                                            0,
                                        );
                                    } else if self.i32(editor + field::MapEditor_routeAction) == 2 {
                                        inserted = self.insertRouteCommand(
                                            self.i32(editor + field::MapEditor_placement),
                                            self.i32(editor + field::MapEditor_routeStep),
                                            6,
                                            0,
                                        );
                                    }
                                    if inserted != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_routeStep,
                                            self.i32(editor + field::MapEditor_routeStep)
                                                .wrapping_add(1),
                                        );
                                        self.playSound(81, 4095, 4095);
                                    }
                                }
                            } else {
                                self.put_i32(editor + field::MapEditor_actionMenu, 0);
                                if (pressed & 4096) != 0 {
                                    self.playSound(44, 4095, 4095);
                                    if self.i32(editor + field::MapEditor_routeMode) == 0 {
                                        self.put_i32(editor + field::MapEditor_routeMode, 1);
                                    } else if self.i32(editor + field::MapEditor_routeMode) == 1 {
                                        self.put_i32(editor + field::MapEditor_routeMode, 0);
                                    }
                                }
                                if self.i32(editor + field::MapEditor_routeMode) == 0 {
                                    if (repeat & 0x8000) != 0 {
                                        if self.insertRouteCommand(
                                            self.i32(editor + field::MapEditor_placement),
                                            self.i32(editor + field::MapEditor_routeStep),
                                            4,
                                            1,
                                        ) != 0
                                        {
                                            self.put_i32(
                                                editor + field::MapEditor_routeStep,
                                                self.i32(editor + field::MapEditor_routeStep)
                                                    .wrapping_add(1),
                                            );
                                            self.playSound(81, 4095, 4095);
                                        }
                                    }
                                    if self.i32(editor + field::MapEditor_extendingRoute) == 1 {
                                        direction =
                                            self.i32(editor + field::MapEditor_cameraAngle) + 90;
                                        self.clearBytes(delta, 8);
                                        if direction > 0 {
                                            'cycle3: while direction > 360 {
                                                direction = direction - 360;
                                            }
                                        } else {
                                            'cycle4: while direction < -360 {
                                                direction = direction + 360;
                                            }
                                        }
                                        if (direction % 90) != 0 {
                                            if ((direction - 30) % 90) == 0 {
                                                direction = direction - 30;
                                            } else if ((direction + 30) % 90) == 0 {
                                                direction = direction + 30;
                                            } else {
                                                direction = 0
                                            }
                                        }
                                        self.cursorVector(
                                            (base + field::Matrix_column) + 0,
                                            1.0f32,
                                            0.0f32,
                                            0.0f32,
                                            0.0f32,
                                        );
                                        self.cursorVector(
                                            (base + field::Matrix_column) + 16,
                                            0.0f32,
                                            1.0f32,
                                            0.0f32,
                                            0.0f32,
                                        );
                                        self.cursorVector(
                                            (base + field::Matrix_column) + 32,
                                            0.0f32,
                                            0.0f32,
                                            1.0f32,
                                            0.0f32,
                                        );
                                        self.cursorVector(
                                            (base + field::Matrix_column) + 48,
                                            0.0f32,
                                            0.0f32,
                                            0.0f32,
                                            1.0f32,
                                        );
                                        self.rotateMatrixY(
                                            turn,
                                            base,
                                            0.01745329238474369f32 * ((-direction) as f32),
                                        );
                                        self.loadTransform(turn);
                                        self.cursorVector(up, 0.0f32, 0.0f32, 1.0f32, 0.0f32);
                                        self.cursorVector(down, 0.0f32, 0.0f32, -1.0f32, 0.0f32);
                                        self.cursorVector(right, 1.0f32, 0.0f32, 0.0f32, 0.0f32);
                                        self.cursorVector(left, -1.0f32, 0.0f32, 0.0f32, 0.0f32);
                                        self.transformInPlace(up);
                                        self.transformInPlace(down);
                                        self.transformInPlace(right);
                                        self.transformInPlace(left);
                                        self.zeroVector(move_);
                                        if (repeat & 16) != 0 {
                                            self.addCursorMove(move_, up);
                                            changed = 1;
                                        }
                                        if (repeat & 64) != 0 {
                                            self.addCursorMove(move_, down);
                                            changed = 1;
                                        }
                                        if (repeat & 32) != 0 {
                                            self.addCursorMove(move_, right);
                                            changed = 1;
                                        }
                                        if (repeat & 128) != 0 {
                                            self.addCursorMove(move_, left);
                                            changed = 1;
                                        }
                                        {
                                            let place = delta + 0;
                                            self.put_i32(
                                                place,
                                                ((self.i32(place) as f32)
                                                    + self.f32(move_ + field::Vec4_x))
                                                    as i32,
                                            );
                                        };
                                        {
                                            let place = delta + 4;
                                            self.put_i32(
                                                place,
                                                ((self.i32(place) as f32)
                                                    + self.f32(move_ + field::Vec4_z))
                                                    as i32,
                                            );
                                        };
                                        direction = -1;
                                        if self.i32(delta + 4) == -1 {
                                            direction = 0;
                                        } else if self.i32(delta + 0) == -1 {
                                            direction = 1;
                                        } else if self.i32(delta + 4) == 1 {
                                            direction = 2;
                                        } else if self.i32(delta + 0) == 1 {
                                            direction = 3;
                                        }
                                        if direction >= 0 {
                                            if direction
                                                == self.i32(editor + field::MapEditor_routeFacing)
                                            {
                                                if direction == 0 {
                                                    self.put_i32(
                                                        editor + field::MapEditor_z,
                                                        self.i32(editor + field::MapEditor_z)
                                                            .wrapping_sub(1),
                                                    );
                                                }
                                                if direction == 1 {
                                                    self.put_i32(
                                                        editor + field::MapEditor_x,
                                                        self.i32(editor + field::MapEditor_x)
                                                            .wrapping_sub(1),
                                                    );
                                                }
                                                if direction == 2 {
                                                    self.put_i32(
                                                        editor + field::MapEditor_z,
                                                        self.i32(editor + field::MapEditor_z)
                                                            .wrapping_add(1),
                                                    );
                                                }
                                                if direction == 3 {
                                                    self.put_i32(
                                                        editor + field::MapEditor_x,
                                                        self.i32(editor + field::MapEditor_x)
                                                            .wrapping_add(1),
                                                    );
                                                }
                                                if self.i32(editor + field::MapEditor_z) < 0 {
                                                    self.put_i32(editor + field::MapEditor_z, 0);
                                                    self.playSound(50, 4095, 4095);
                                                } else if self.i32(editor + field::MapEditor_z)
                                                    >= (self
                                                        .u8(data::stageMap + field::MapData_depth)
                                                        as i32)
                                                {
                                                    self.put_i32(
                                                        editor + field::MapEditor_z,
                                                        (self
                                                            .u8(data::stageMap
                                                                + field::MapData_depth)
                                                            as i32)
                                                            - 1,
                                                    );
                                                    self.playSound(50, 4095, 4095);
                                                } else if self.i32(editor + field::MapEditor_x) < 0
                                                {
                                                    self.put_i32(editor + field::MapEditor_x, 0);
                                                    self.playSound(50, 4095, 4095);
                                                } else if self.i32(editor + field::MapEditor_x)
                                                    >= (self
                                                        .u8(data::stageMap + field::MapData_width)
                                                        as i32)
                                                {
                                                    self.put_i32(
                                                        editor + field::MapEditor_x,
                                                        (self
                                                            .u8(data::stageMap
                                                                + field::MapData_width)
                                                            as i32)
                                                            - 1,
                                                    );
                                                    self.playSound(50, 4095, 4095);
                                                } else if self.appendRouteCommand(
                                                    self.i32(editor + field::MapEditor_placement),
                                                    1,
                                                    direction,
                                                ) != 0
                                                {
                                                    self.put_i32(
                                                        editor + field::MapEditor_routeStep,
                                                        self.i32(
                                                            editor + field::MapEditor_routeStep,
                                                        )
                                                        .wrapping_add(1),
                                                    );
                                                    self.playSound(81, 4095, 4095);
                                                } else {
                                                    self.getRoutePosition(
                                                        self.i32(
                                                            editor + field::MapEditor_placement,
                                                        ),
                                                        self.i32(
                                                            editor + field::MapEditor_routeStep,
                                                        ),
                                                        editor + field::MapEditor_layer,
                                                        editor + field::MapEditor_z,
                                                        editor + field::MapEditor_x,
                                                    );
                                                    self.playSound(50, 4095, 4095);
                                                }
                                                if changed != 0 {
                                                    last =
                                                        self.lastRouteMove(self.i32(
                                                            editor + field::MapEditor_placement,
                                                        ));
                                                    if last != 0 {
                                                        self.put_i32(
                                                            editor + field::MapEditor_routeFacing,
                                                            self.i8(last
                                                                + field::RouteCommand_direction)
                                                                as i32,
                                                        );
                                                        self.getRoutePosition(
                                                            self.i32(
                                                                editor + field::MapEditor_placement,
                                                            ),
                                                            self.i32(
                                                                editor + field::MapEditor_routeStep,
                                                            ),
                                                            editor + field::MapEditor_layer,
                                                            editor + field::MapEditor_z,
                                                            editor + field::MapEditor_x,
                                                        );
                                                        self.moveTileHighlight(
                                                            self.i32(
                                                                editor + field::MapEditor_layer,
                                                            ),
                                                            self.i32(editor + field::MapEditor_z),
                                                            self.i32(editor + field::MapEditor_x),
                                                        );
                                                    }
                                                }
                                            } else {
                                                last2 = self.lastRouteCommand(
                                                    self.i32(editor + field::MapEditor_placement),
                                                );
                                                if (last2 != 0)
                                                    && (((self
                                                        .i8(last2 + field::RouteCommand_action)
                                                        as i32)
                                                        == 2)
                                                        || ((self
                                                            .i8(last2 + field::RouteCommand_action)
                                                            as i32)
                                                            == 7))
                                                {
                                                    count =
                                                        self.popRouteCommand(self.i32(
                                                            editor + field::MapEditor_placement,
                                                        ));
                                                    if self.i32(editor + field::MapEditor_routeStep)
                                                        >= count
                                                    {
                                                        self.put_i32(
                                                            editor + field::MapEditor_routeStep,
                                                            count - 1,
                                                        );
                                                    }
                                                }
                                                facing = self.routeDirection(
                                                    self.i32(editor + field::MapEditor_placement),
                                                );
                                                if (direction != facing)
                                                    && ((direction % 2) == (facing % 2))
                                                {
                                                    if facing
                                                        == self.i32(
                                                            editor + field::MapEditor_routeFacing,
                                                        )
                                                    {
                                                        turnType = 0;
                                                    } else if facing
                                                        == (if (self.i32(
                                                            editor + field::MapEditor_routeFacing,
                                                        ) + 1)
                                                            < 0
                                                        {
                                                            (self.i32(
                                                                editor
                                                                    + field::MapEditor_routeFacing,
                                                            ) + 1)
                                                                + 4
                                                        } else if (self.i32(
                                                            editor + field::MapEditor_routeFacing,
                                                        ) + 1)
                                                            > 3
                                                        {
                                                            (self.i32(
                                                                editor
                                                                    + field::MapEditor_routeFacing,
                                                            ) + 1)
                                                                - 4
                                                        } else {
                                                            self.i32(
                                                                editor
                                                                    + field::MapEditor_routeFacing,
                                                            ) + 1
                                                        })
                                                    {
                                                        turnType = 1;
                                                    } else {
                                                        turnType = 2
                                                    }
                                                    if self.appendRouteCommand(
                                                        self.i32(
                                                            editor + field::MapEditor_placement,
                                                        ),
                                                        2,
                                                        turnType,
                                                    ) != 0
                                                    {
                                                        self.put_i32(
                                                            editor + field::MapEditor_routeStep,
                                                            self.i32(
                                                                editor + field::MapEditor_routeStep,
                                                            )
                                                            .wrapping_add(1),
                                                        );
                                                    }
                                                    self.playSound(81, 4095, 4095);
                                                } else if direction != facing {
                                                    if facing
                                                        == (if (direction + 1) < 0 {
                                                            (direction + 1) + 4
                                                        } else if (direction + 1) > 3 {
                                                            (direction + 1) - 4
                                                        } else {
                                                            direction + 1
                                                        })
                                                    {
                                                        turnType = 1;
                                                    } else if facing
                                                        == (if (direction - 1) < 0 {
                                                            (direction - 1) + 4
                                                        } else if (direction - 1) > 3 {
                                                            (direction - 1) - 4
                                                        } else {
                                                            direction - 1
                                                        })
                                                    {
                                                        turnType = 2;
                                                    }
                                                    if self.appendRouteCommand(
                                                        self.i32(
                                                            editor + field::MapEditor_placement,
                                                        ),
                                                        7,
                                                        turnType,
                                                    ) != 0
                                                    {
                                                        self.put_i32(
                                                            editor + field::MapEditor_routeStep,
                                                            self.i32(
                                                                editor + field::MapEditor_routeStep,
                                                            )
                                                            .wrapping_add(1),
                                                        );
                                                    }
                                                    self.playSound(81, 4095, 4095);
                                                }
                                                self.put_i32(
                                                    editor + field::MapEditor_routeFacing,
                                                    direction,
                                                );
                                            }
                                        }
                                    } else {
                                        actor = (self.i32(data::mapData)
                                            + field::MapData_placements)
                                            + self.i32(editor + field::MapEditor_placement) * 432;
                                        if !(self.i8(actor + field::Placement_routeLength) != 0) {
                                            self.put_i32(
                                                editor + field::MapEditor_routeFacing,
                                                self.i8(actor + field::Placement_direction) as i32,
                                            );
                                            self.put_i32(
                                                editor + field::MapEditor_extendingRoute,
                                                1,
                                            );
                                        } else {
                                            self.put_i32(
                                                editor + field::MapEditor_extendingRoute,
                                                1,
                                            );
                                            self.put_i32(
                                                editor + field::MapEditor_routeFacing,
                                                self.routeDirection(
                                                    self.i32(editor + field::MapEditor_placement),
                                                ),
                                            );
                                            self.put_i32(
                                                editor + field::MapEditor_routeStep,
                                                (self.i8(actor + field::Placement_routeLength)
                                                    as i32)
                                                    - 1,
                                            );
                                            self.getRoutePosition(
                                                self.i32(editor + field::MapEditor_placement),
                                                self.i32(editor + field::MapEditor_routeStep),
                                                editor + field::MapEditor_layer,
                                                editor + field::MapEditor_z,
                                                editor + field::MapEditor_x,
                                            );
                                            self.moveTileHighlight(
                                                self.i32(editor + field::MapEditor_layer),
                                                self.i32(editor + field::MapEditor_z),
                                                self.i32(editor + field::MapEditor_x),
                                            );
                                        }
                                    }
                                } else if (self.i32(editor + field::MapEditor_routeMode) == 1)
                                    || (self.i32(editor + field::MapEditor_routeMode) == 2)
                                {
                                    if ((pressed & 0x8000) != 0)
                                        && (self.i32(editor + field::MapEditor_routeMode) == 1)
                                    {
                                        if self.insertRouteCommand(
                                            self.i32(editor + field::MapEditor_placement),
                                            self.i32(editor + field::MapEditor_routeStep),
                                            1,
                                            0,
                                        ) != 0
                                        {
                                            step = self.getRouteCommand(
                                                self.i32(editor + field::MapEditor_placement),
                                                self.i32(editor + field::MapEditor_routeStep),
                                            );
                                            if step != 0 {
                                                self.put_i32(
                                                    editor + field::MapEditor_routeFacing,
                                                    self.i8(step + field::RouteCommand_direction)
                                                        as i32,
                                                );
                                                self.getRoutePosition(
                                                    self.i32(editor + field::MapEditor_placement),
                                                    self.i32(editor + field::MapEditor_routeStep),
                                                    editor + field::MapEditor_layer,
                                                    editor + field::MapEditor_z,
                                                    editor + field::MapEditor_x,
                                                );
                                                self.moveTileHighlight(
                                                    self.i32(editor + field::MapEditor_layer),
                                                    self.i32(editor + field::MapEditor_z),
                                                    self.i32(editor + field::MapEditor_x),
                                                );
                                            }
                                            self.playSound(81, 4095, 4095);
                                        } else {
                                            self.playSound(50, 4095, 4095);
                                        }
                                    }
                                    self.put_i32(editor + field::MapEditor_extendingRoute, 0);
                                    changed = 0;
                                    if (repeat & 64) != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_routeStep,
                                            self.i32(editor + field::MapEditor_routeStep)
                                                .wrapping_sub(1),
                                        );
                                        changed = 1;
                                    }
                                    if (repeat & 16) != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_routeStep,
                                            self.i32(editor + field::MapEditor_routeStep)
                                                .wrapping_add(1),
                                        );
                                        changed = 1;
                                    }
                                    actor = (self.i32(data::mapData) + field::MapData_placements)
                                        + self.i32(editor + field::MapEditor_placement) * 432;
                                    if self.i32(editor + field::MapEditor_routeStep) < -1 {
                                        self.put_i32(editor + field::MapEditor_routeStep, -1);
                                    }
                                    if self.i32(editor + field::MapEditor_routeStep)
                                        >= (self.i8(actor + field::Placement_routeLength) as i32)
                                    {
                                        self.put_i32(
                                            editor + field::MapEditor_routeStep,
                                            (self.i8(actor + field::Placement_routeLength) as i32)
                                                - 1,
                                        );
                                    }
                                    if !(changed != 0) {
                                        if (pressed & 128) != 0 {
                                            i = self.i32(editor + field::MapEditor_routeStep) - 1;
                                            'cycle5: while i >= 0 {
                                                step2 = self.getRouteCommand(
                                                    self.i32(editor + field::MapEditor_placement),
                                                    i,
                                                );
                                                if ((self.i8(step2 + field::RouteCommand_action)
                                                    as i32)
                                                    >= 3)
                                                    && ((self.i8(step2 + field::RouteCommand_action)
                                                        as i32)
                                                        <= 6)
                                                {
                                                    self.put_i32(
                                                        editor + field::MapEditor_routeStep,
                                                        i,
                                                    );
                                                    changed = 1;
                                                    break 'cycle5;
                                                }
                                                i = i.wrapping_sub(1);
                                            }
                                            if i < 0 {
                                                self.put_i32(
                                                    editor + field::MapEditor_routeStep,
                                                    0,
                                                );
                                                changed = 1;
                                            }
                                        } else if (pressed & 32) != 0 {
                                            i = self.i32(editor + field::MapEditor_routeStep) + 1;
                                            'cycle6: while i
                                                < (self.i8(actor + field::Placement_routeLength)
                                                    as i32)
                                            {
                                                step3 = self.getRouteCommand(
                                                    self.i32(editor + field::MapEditor_placement),
                                                    i,
                                                );
                                                if ((self.i8(step3 + field::RouteCommand_action)
                                                    as i32)
                                                    >= 3)
                                                    && ((self.i8(step3 + field::RouteCommand_action)
                                                        as i32)
                                                        <= 6)
                                                {
                                                    self.put_i32(
                                                        editor + field::MapEditor_routeStep,
                                                        i,
                                                    );
                                                    changed = 1;
                                                    break 'cycle6;
                                                }
                                                i = i.wrapping_add(1);
                                            }
                                            if i >= (self.i8(actor + field::Placement_routeLength)
                                                as i32)
                                            {
                                                self.put_i32(
                                                    editor + field::MapEditor_routeStep,
                                                    (self.i8(actor + field::Placement_routeLength)
                                                        as i32)
                                                        - 1,
                                                );
                                                changed = 1;
                                            }
                                        }
                                    }
                                    if changed != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_routeFacing,
                                            self.routeDirection(
                                                self.i32(editor + field::MapEditor_placement),
                                            ),
                                        );
                                        self.getRoutePosition(
                                            self.i32(editor + field::MapEditor_placement),
                                            self.i32(editor + field::MapEditor_routeStep),
                                            editor + field::MapEditor_layer,
                                            editor + field::MapEditor_z,
                                            editor + field::MapEditor_x,
                                        );
                                        self.moveTileHighlight(
                                            self.i32(editor + field::MapEditor_layer),
                                            self.i32(editor + field::MapEditor_z),
                                            self.i32(editor + field::MapEditor_x),
                                        );
                                        self.playSound(27, 4095, 4095);
                                    }
                                }
                            }
                            if !((held & 256) != 0) && ((pressed & 8192) != 0) {
                                actor = (self.i32(data::mapData) + field::MapData_placements)
                                    + self.i32(editor + field::MapEditor_placement) * 432;
                                if (self.i8(actor + field::Placement_linkFlags) as i32) == 1 {
                                    if self.lastRouteMove(
                                        self.i32(editor + field::MapEditor_placement),
                                    ) != 0
                                    {
                                        self.getRoutePosition(
                                            self.i32(editor + field::MapEditor_placement),
                                            (self.i8(actor + field::Placement_routeLength) as i32)
                                                - 1,
                                            layer,
                                            z,
                                            x,
                                        );
                                        result3 = self.addPlacement(
                                            self.i32(layer),
                                            self.i32(z),
                                            self.i32(x),
                                            self.u8(((self.i32(data::mapData)
                                                + field::MapData_placements)
                                                + (self.i8(actor + field::Placement_linkedPlacement)
                                                    as i32)
                                                    * 432)
                                                + field::Placement_active)
                                                as u32,
                                            self.normalizeRotation(
                                                (self.i8(actor + field::Placement_direction)
                                                    as i32)
                                                    + 2,
                                            ) as i8,
                                            self.u16(
                                                ((self.i32(data::mapData)
                                                    + field::MapData_placements)
                                                    + (self
                                                        .i8(actor
                                                            + field::Placement_linkedPlacement)
                                                        as i32)
                                                        * 432)
                                                    + field::Placement_flags,
                                            ),
                                        );
                                        if (result3 == 1) || (result3 == 64) {
                                            self.put_i32(data::mapError, 0);
                                            self.put_i32(data::mapErrorTimer, 30);
                                            break 'cases1;
                                        }
                                    } else {
                                        partner = (self.i32(data::mapData)
                                            + field::MapData_placements)
                                            + (self.i8(actor + field::Placement_linkedPlacement)
                                                as i32)
                                                * 432;
                                        layer2 = self.u8(actor + field::Placement_layer) as u32;
                                        direction2 = self.normalizeRotation(
                                            self.i8(actor + field::Placement_direction) as i32,
                                        )
                                            as i8;
                                        i = 0;
                                        'cycle7: while i < 4 {
                                            x2 = self.u8(actor + field::Placement_x) as u32;
                                            z2 = self.u8(actor + field::Placement_z) as u32;
                                            if (direction2 as i32) == 0 {
                                                z2 = z2.wrapping_sub(1);
                                            }
                                            if (direction2 as i32) == 1 {
                                                x2 = x2.wrapping_sub(1);
                                            }
                                            if (direction2 as i32) == 2 {
                                                z2 = z2.wrapping_add(1);
                                            }
                                            if (direction2 as i32) == 3 {
                                                x2 = x2.wrapping_add(1);
                                            }
                                            if (x2
                                                < (self
                                                    .u8(self.i32(data::mapData)
                                                        + field::MapData_width)
                                                    as u32))
                                                && (z2
                                                    < (self.u8(self.i32(data::mapData)
                                                        + field::MapData_depth)
                                                        as u32))
                                            {
                                                result4 = self.addPlacement(
                                                    layer2 as i32,
                                                    z2 as i32,
                                                    x2 as i32,
                                                    self.u8(partner + field::Placement_active)
                                                        as u32,
                                                    self.normalizeRotation(
                                                        (self.i8(actor + field::Placement_direction)
                                                            as i32)
                                                            + 2,
                                                    )
                                                        as i8,
                                                    self.u16(partner + field::Placement_flags),
                                                );
                                                if result4 == 2 {
                                                    self.put_i32(data::mapError, -1);
                                                    self.put_i32(data::mapErrorTimer, 30);
                                                    break 'cycle7;
                                                }
                                                if (z2
                                                    == (self.u8(partner + field::Placement_z)
                                                        as u32))
                                                    && (x2
                                                        == (self.u8(partner + field::Placement_x)
                                                            as u32))
                                                {
                                                    self.put_i32(data::mapError, -1);
                                                    self.put_i32(data::mapErrorTimer, 30);
                                                    break 'cycle7;
                                                }
                                            }
                                            {
                                                i = i.wrapping_add(1);
                                                {
                                                    let prior_value = direction2;
                                                    direction2 = prior_value.wrapping_add(1);
                                                }
                                            };
                                        }
                                    }
                                }
                                self.put_i32(
                                    editor + field::MapEditor_layer,
                                    self.u8(((self.i32(data::mapData) + field::MapData_placements)
                                        + self.i32(editor + field::MapEditor_placement) * 432)
                                        + field::Placement_layer)
                                        as i32,
                                );
                                self.put_i32(
                                    editor + field::MapEditor_z,
                                    self.u8(((self.i32(data::mapData) + field::MapData_placements)
                                        + self.i32(editor + field::MapEditor_placement) * 432)
                                        + field::Placement_z)
                                        as i32,
                                );
                                self.put_i32(
                                    editor + field::MapEditor_x,
                                    self.u8(((self.i32(data::mapData) + field::MapData_placements)
                                        + self.i32(editor + field::MapEditor_placement) * 432)
                                        + field::Placement_x)
                                        as i32,
                                );
                                self.moveTileHighlight(
                                    self.i32(editor + field::MapEditor_layer),
                                    self.i32(editor + field::MapEditor_z),
                                    self.i32(editor + field::MapEditor_x),
                                );
                                self.put_i32(editor + field::MapEditor_routeStep, 0);
                                self.put_i32(editor + field::MapEditor_routeMode, 0);
                                self.put_i32(editor + field::MapEditor_extendingRoute, 0);
                                self.put_i32(editor + field::MapEditor_editingRoute, 0);
                                self.put_i32(editor + field::MapEditor_placement, -1);
                                self.playSound(22, 4095, 4095);
                                break 'cases1;
                            }
                            if ((repeat & 0x4000) != 0)
                                && (self.getRouteCommand(
                                    self.i32(editor + field::MapEditor_placement),
                                    self.i32(editor + field::MapEditor_routeStep),
                                ) != 0)
                            {
                                previous = self.i32(editor + field::MapEditor_routeStep) - 1;
                                count2 = self.deleteRouteCommand(
                                    self.i32(editor + field::MapEditor_placement),
                                    self.i32(editor + field::MapEditor_routeStep),
                                );
                                if self.i32(editor + field::MapEditor_routeStep) >= count2 {
                                    self.put_i32(editor + field::MapEditor_routeStep, count2 - 1);
                                }
                                last3 = self.lastRouteCommand(
                                    self.i32(editor + field::MapEditor_placement),
                                );
                                if (last3 != 0)
                                    && ((self.i8(last3 + field::RouteCommand_action) as i32) == 7)
                                {
                                    count2 = self.deleteRouteCommand(
                                        self.i32(editor + field::MapEditor_placement),
                                        previous,
                                    );
                                    if self.i32(editor + field::MapEditor_routeStep) >= count2 {
                                        self.put_i32(
                                            editor + field::MapEditor_routeStep,
                                            count2 - 1,
                                        );
                                    }
                                }
                                if self.i32(editor + field::MapEditor_routeStep) < 0 {
                                    actor = (self.i32(data::mapData) + field::MapData_placements)
                                        + self.i32(editor + field::MapEditor_placement) * 432;
                                    self.put_i32(
                                        editor + field::MapEditor_layer,
                                        self.u8(actor + field::Placement_layer) as i32,
                                    );
                                    self.put_i32(
                                        editor + field::MapEditor_z,
                                        self.u8(actor + field::Placement_z) as i32,
                                    );
                                    self.put_i32(
                                        editor + field::MapEditor_x,
                                        self.u8(actor + field::Placement_x) as i32,
                                    );
                                    self.put_i32(
                                        editor + field::MapEditor_routeFacing,
                                        self.i8(actor + field::Placement_direction) as i32,
                                    );
                                    self.moveTileHighlight(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    );
                                } else {
                                    route = (self.i32(data::mapData) + field::MapData_placements)
                                        + self.i32(editor + field::MapEditor_placement) * 432;
                                    step4 = self.i32(editor + field::MapEditor_routeStep) - 1;
                                    'cycle8: while step4 >= 0 {
                                        if (self.i8(((route + field::Placement_route) + step4 * 4)
                                            + field::RouteCommand_action)
                                            as i32)
                                            == 1
                                        {
                                            break 'cycle8;
                                        }
                                        step4 = step4.wrapping_sub(1);
                                    }
                                    if step4 >= 0 {
                                        facing2 = self
                                            .i8(((route + field::Placement_route) + step4 * 4)
                                                + field::RouteCommand_direction)
                                            as i32;
                                    } else {
                                        facing2 =
                                            self.u8(route + field::Placement_startDirection) as i32;
                                        step4 = 0;
                                    }
                                    'cycle9: while step4
                                        < self.i32(editor + field::MapEditor_routeStep)
                                    {
                                        cmd = (route + field::Placement_route) + step4 * 4;
                                        if (self.i8(cmd + field::RouteCommand_action) as i32) == 2 {
                                            facing2 = if (facing2 + 2) < 0 {
                                                (facing2 + 2) + 4
                                            } else if (facing2 + 2) > 3 {
                                                (facing2 + 2) - 4
                                            } else {
                                                facing2 + 2
                                            };
                                        } else if (self.i8(cmd + field::RouteCommand_action) as i32)
                                            == 7
                                        {
                                            if (self.i8(cmd + field::RouteCommand_direction) as i32)
                                                == 1
                                            {
                                                facing2 = if (facing2 - 1) < 0 {
                                                    (facing2 - 1) + 4
                                                } else if (facing2 - 1) > 3 {
                                                    (facing2 - 1) - 4
                                                } else {
                                                    facing2 - 1
                                                };
                                            } else {
                                                facing2 = if (facing2 + 1) < 0 {
                                                    (facing2 + 1) + 4
                                                } else if (facing2 + 1) > 3 {
                                                    (facing2 + 1) - 4
                                                } else {
                                                    facing2 + 1
                                                }
                                            }
                                        }
                                        step4 = step4.wrapping_add(1);
                                    }
                                    self.put_i32(editor + field::MapEditor_routeFacing, facing2);
                                    self.getRoutePosition(
                                        self.i32(editor + field::MapEditor_placement),
                                        self.i32(editor + field::MapEditor_routeStep),
                                        editor + field::MapEditor_layer,
                                        editor + field::MapEditor_z,
                                        editor + field::MapEditor_x,
                                    );
                                    self.moveTileHighlight(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    );
                                }
                                self.playSound(49, 4095, 4095);
                            }
                        } else {
                            angle = self.i32(editor + field::MapEditor_cameraAngle) + 90;
                            if angle > 0 {
                                'cycle10: while angle > 360 {
                                    angle = angle - 360;
                                }
                            } else {
                                'cycle11: while angle < -360 {
                                    angle = angle + 360;
                                }
                            }
                            if (angle % 90) != 0 {
                                if ((angle - 30) % 90) == 0 {
                                    angle = angle - 30;
                                } else if ((angle + 30) % 90) == 0 {
                                    angle = angle + 30;
                                } else {
                                    angle = 0
                                }
                            }
                            self.cursorVector(
                                (base2 + field::Matrix_column) + 0,
                                1.0f32,
                                0.0f32,
                                0.0f32,
                                0.0f32,
                            );
                            self.cursorVector(
                                (base2 + field::Matrix_column) + 16,
                                0.0f32,
                                1.0f32,
                                0.0f32,
                                0.0f32,
                            );
                            self.cursorVector(
                                (base2 + field::Matrix_column) + 32,
                                0.0f32,
                                0.0f32,
                                1.0f32,
                                0.0f32,
                            );
                            self.cursorVector(
                                (base2 + field::Matrix_column) + 48,
                                0.0f32,
                                0.0f32,
                                0.0f32,
                                1.0f32,
                            );
                            self.rotateMatrixY(
                                turn2,
                                base2,
                                0.01745329238474369f32
                                    * ((if angle == 0 { 0 } else { -angle }) as f32),
                            );
                            self.loadTransform(turn2);
                            self.cursorVector(up2, 0.0f32, 0.0f32, 1.0f32, 0.0f32);
                            self.cursorVector(down2, 0.0f32, 0.0f32, -1.0f32, 0.0f32);
                            self.cursorVector(right2, 1.0f32, 0.0f32, 0.0f32, 0.0f32);
                            self.cursorVector(left2, -1.0f32, 0.0f32, 0.0f32, 0.0f32);
                            self.transformInPlace(up2);
                            self.transformInPlace(down2);
                            self.transformInPlace(right2);
                            self.transformInPlace(left2);
                            self.zeroVector(move_2);
                            if (held & 512) != 0 {
                                if (!((held & 8192) != 0) && !((held & 4096) != 0))
                                    && !((held & 0x4000) != 0)
                                {
                                    if (pressed & 16) != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_layer,
                                            self.i32(editor + field::MapEditor_layer)
                                                .wrapping_add(1),
                                        );
                                        self.put_i32(editor + field::MapEditor_variant, 0);
                                        changed = 1;
                                        self.playSound(43, 4095, 4095);
                                    }
                                    if (pressed & 64) != 0 {
                                        self.put_i32(
                                            editor + field::MapEditor_layer,
                                            self.i32(editor + field::MapEditor_layer)
                                                .wrapping_sub(1),
                                        );
                                        self.put_i32(editor + field::MapEditor_variant, 0);
                                        changed = 1;
                                        self.playSound(43, 4095, 4095);
                                    }
                                    if self.i32(editor + field::MapEditor_layer) < 0 {
                                        self.put_i32(editor + field::MapEditor_layer, 0);
                                    }
                                    if self.i32(editor + field::MapEditor_layer)
                                        >= (self.u8(self.i32(data::mapData) + field::MapData_layers)
                                            as i32)
                                    {
                                        self.put_i32(
                                            editor + field::MapEditor_layer,
                                            (self
                                                .u8(self.i32(data::mapData) + field::MapData_layers)
                                                as i32)
                                                - 1,
                                        );
                                    }
                                    if self.i32(editor + field::MapEditor_category) == 3 {
                                        variants2 = self.i8((self.i32(data::tileInfo)
                                            + ((self
                                                .i8((data::stageMap + field::MapData_tileStarts)
                                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                                as i32)
                                                + self.i32(
                                                    self.i32(editor + field::MapEditor_selected),
                                                ))
                                                * 16)
                                            + field::TileInfo_variants)
                                            as i32;
                                        shape2 = self.u8((self.i32(data::tileInfo)
                                            + ((self
                                                .i8((data::stageMap + field::MapData_tileStarts)
                                                    + self.i32(editor + field::MapEditor_layer) * 1)
                                                as i32)
                                                + self.i32(
                                                    self.i32(editor + field::MapEditor_selected),
                                                ))
                                                * 16)
                                            + field::TileInfo_shape)
                                            as i32;
                                        if (variants2 != 1) && (shape2 == 10) {
                                            self.put_i32(
                                                editor + field::MapEditor_variant,
                                                variants2 - 1,
                                            );
                                        } else {
                                            self.put_i32(editor + field::MapEditor_variant, 0);
                                        }
                                    }
                                    self.put_i32(
                                        editor + field::MapEditor_selected,
                                        (editor + field::MapEditor_selection)
                                            + (if self.i32(editor + field::MapEditor_category) == 3
                                            {
                                                self.i32(editor + field::MapEditor_category)
                                                    + self.i32(editor + field::MapEditor_layer)
                                            } else {
                                                self.i32(editor + field::MapEditor_category)
                                            }) * 4,
                                    );
                                    if self.i32(editor + field::MapEditor_category) == 1 {
                                        if (pressed & 32) != 0 {
                                            self.put_i32(
                                                editor + field::MapEditor_placement,
                                                self.adjacentPlacement(
                                                    self.i32(editor + field::MapEditor_layer),
                                                    self.i32(editor + field::MapEditor_z),
                                                    self.i32(editor + field::MapEditor_x),
                                                    1,
                                                ),
                                            );
                                            if self.i32(editor + field::MapEditor_placement) != -1 {
                                                target = (self.i32(data::mapData)
                                                    + field::MapData_placements)
                                                    + self.i32(editor + field::MapEditor_placement)
                                                        * 432;
                                                self.put_i32(
                                                    editor + field::MapEditor_layer,
                                                    self.u8(target + field::Placement_layer) as i32,
                                                );
                                                self.put_i32(
                                                    editor + field::MapEditor_x,
                                                    self.u8(target + field::Placement_x) as i32,
                                                );
                                                self.put_i32(
                                                    editor + field::MapEditor_z,
                                                    self.u8(target + field::Placement_z) as i32,
                                                );
                                                self.moveTileHighlight(
                                                    self.i32(editor + field::MapEditor_layer),
                                                    self.i32(editor + field::MapEditor_z),
                                                    self.i32(editor + field::MapEditor_x),
                                                );
                                                changed = 1;
                                            }
                                        }
                                        if (pressed & 128) != 0 {
                                            self.put_i32(
                                                editor + field::MapEditor_placement,
                                                self.adjacentPlacement(
                                                    self.i32(editor + field::MapEditor_layer),
                                                    self.i32(editor + field::MapEditor_z),
                                                    self.i32(editor + field::MapEditor_x),
                                                    -1,
                                                ),
                                            );
                                            if self.i32(editor + field::MapEditor_placement) != -1 {
                                                target2 = (self.i32(data::mapData)
                                                    + field::MapData_placements)
                                                    + self.i32(editor + field::MapEditor_placement)
                                                        * 432;
                                                self.put_i32(
                                                    editor + field::MapEditor_layer,
                                                    self.u8(target2 + field::Placement_layer)
                                                        as i32,
                                                );
                                                self.put_i32(
                                                    editor + field::MapEditor_x,
                                                    self.u8(target2 + field::Placement_x) as i32,
                                                );
                                                self.put_i32(
                                                    editor + field::MapEditor_z,
                                                    self.u8(target2 + field::Placement_z) as i32,
                                                );
                                                self.moveTileHighlight(
                                                    self.i32(editor + field::MapEditor_layer),
                                                    self.i32(editor + field::MapEditor_z),
                                                    self.i32(editor + field::MapEditor_x),
                                                );
                                                changed = 1;
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (repeat & 16) != 0 {
                                    self.addCursorMove(move_2, up2);
                                    changed = 1;
                                }
                                if (repeat & 64) != 0 {
                                    self.addCursorMove(move_2, down2);
                                    changed = 1;
                                }
                                if (repeat & 32) != 0 {
                                    self.addCursorMove(move_2, right2);
                                    changed = 1;
                                }
                                if (repeat & 128) != 0 {
                                    self.addCursorMove(move_2, left2);
                                    changed = 1;
                                }
                            }
                            if changed != 0 {
                                {
                                    let place = editor + field::MapEditor_x;
                                    self.put_i32(
                                        place,
                                        ((self.i32(place) as f32)
                                            + (0.25f32 + self.f32(move_2 + field::Vec4_x)))
                                            as i32,
                                    );
                                };
                                {
                                    let place = editor + field::MapEditor_z;
                                    self.put_i32(
                                        place,
                                        ((self.i32(place) as f32)
                                            + (0.25f32 + self.f32(move_2 + field::Vec4_z)))
                                            as i32,
                                    );
                                };
                                if self.i32(editor + field::MapEditor_z) < 0 {
                                    self.put_i32(editor + field::MapEditor_z, 0);
                                }
                                if self.i32(editor + field::MapEditor_z)
                                    >= (self.u8(data::stageMap + field::MapData_depth) as i32)
                                {
                                    self.put_i32(
                                        editor + field::MapEditor_z,
                                        (self.u8(data::stageMap + field::MapData_depth) as i32) - 1,
                                    );
                                }
                                if self.i32(editor + field::MapEditor_x) < 0 {
                                    self.put_i32(editor + field::MapEditor_x, 0);
                                }
                                if self.i32(editor + field::MapEditor_x)
                                    >= (self.u8(data::stageMap + field::MapData_width) as i32)
                                {
                                    self.put_i32(
                                        editor + field::MapEditor_x,
                                        (self.u8(data::stageMap + field::MapData_width) as i32) - 1,
                                    );
                                }
                                self.moveTileHighlight(
                                    self.i32(editor + field::MapEditor_layer),
                                    self.i32(editor + field::MapEditor_z),
                                    self.i32(editor + field::MapEditor_x),
                                );
                                self.playSound(27, 4095, 4095);
                            }
                            if self.i32(editor + field::MapEditor_object) >= 0 {
                                object = self.i32(
                                    (self.i32(data::mapData) + field::MapData_indexedObjects)
                                        + self.i32(editor + field::MapEditor_object) * 4,
                                );
                                self.put_i8(object + field::MapObject_translucent, 0);
                                self.invalidateObjectParts(object);
                            }
                            self.put_i32(editor + field::MapEditor_objectSelected, 0);
                            self.put_i32(editor + field::MapEditor_object, -1);
                            if self.i32(editor + field::MapEditor_category) == 0 {
                                tile = (self.i32(data::mapData) + field::MapData_tiles)
                                    + ((self.i32(editor + field::MapEditor_x) as u32).wrapping_add(
                                        (self
                                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                                            .wrapping_mul(
                                                self.i32(editor + field::MapEditor_layer) as u32
                                            ) as u32)
                                            .wrapping_add(
                                                ((self
                                                    .u8(self.i32(data::mapData)
                                                        + field::MapData_width)
                                                    as i32)
                                                    * self.i32(editor + field::MapEditor_z))
                                                    as u32,
                                            ),
                                    ) as i32)
                                        * 44;
                                if self.i8(tile + field::MapTile_objectIndex) != 0 {
                                    if (self.i32(editor + field::MapEditor_objectSelected) != 1)
                                        || ((self.i8(tile + field::MapTile_objectIndex) as i32)
                                            != self.i32(editor + field::MapEditor_object))
                                    {
                                        self.put_i32(editor + field::MapEditor_objectSelected, 1);
                                        self.put_i32(
                                            editor + field::MapEditor_object,
                                            self.i8(tile + field::MapTile_objectIndex) as i32,
                                        );
                                        object2 = self.i32(
                                            (self.i32(data::mapData)
                                                + field::MapData_indexedObjects)
                                                + (self.i8(tile + field::MapTile_objectIndex)
                                                    as i32)
                                                    * 4,
                                        );
                                        self.put_i8(object2 + field::MapObject_translucent, 1);
                                        self.invalidateObjectParts(object2);
                                    }
                                } else {
                                    if self.i32(editor + field::MapEditor_object) >= 0 {
                                        object3 = self.i32(
                                            (self.i32(data::mapData)
                                                + field::MapData_indexedObjects)
                                                + self.i32(editor + field::MapEditor_object) * 4,
                                        );
                                        self.put_i8(object3 + field::MapObject_translucent, 0);
                                        self.invalidateObjectParts(object3);
                                    }
                                    self.put_i32(editor + field::MapEditor_objectSelected, 0);
                                    self.put_i32(editor + field::MapEditor_object, -1);
                                }
                            } else {
                                if self.i32(editor + field::MapEditor_object) >= 0 {
                                    object4 = self.i32(
                                        (self.i32(data::mapData) + field::MapData_indexedObjects)
                                            + self.i32(editor + field::MapEditor_object) * 4,
                                    );
                                    self.put_i8(object4 + field::MapObject_translucent, 0);
                                    self.invalidateObjectParts(object4);
                                }
                                self.put_i32(editor + field::MapEditor_objectSelected, 0);
                                self.put_i32(editor + field::MapEditor_object, -1);
                            }
                            if self.i32(editor + field::MapEditor_category) == 1 {
                                self.put_i32(
                                    editor + field::MapEditor_hasPlacement,
                                    if self.placementAt(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    ) > 0
                                    {
                                        1
                                    } else {
                                        0
                                    },
                                );
                            }
                            if self.i32(editor + field::MapEditor_category) == 2 {
                                self.put_i32(
                                    editor + field::MapEditor_hasItem,
                                    if self.hasItemPlacement(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    ) > 0
                                    {
                                        1
                                    } else {
                                        0
                                    },
                                );
                            } else {
                                self.put_i32(editor + field::MapEditor_hasItem, 0);
                            }
                            if (pressed & 0x8000) != 0 {
                                if self.i32(editor + field::MapEditor_category) == 3 {
                                    if !(((self.i8(data::currentStage + field::MissionStage_mapMode)
                                        as i32)
                                        == 6)
                                        && !(self.i32(editor + field::MapEditor_layer) != 0))
                                        && (self.i32(editor + field::MapEditor_layer) > 0)
                                    {
                                        self.rotateMapTile(
                                            self.i32(editor + field::MapEditor_layer),
                                            self.i32(editor + field::MapEditor_z),
                                            self.i32(editor + field::MapEditor_x),
                                            -1,
                                        );
                                    }
                                } else if self.i32(editor + field::MapEditor_category) == 0 {
                                    self.rotateMapObjects(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                        -1,
                                    );
                                } else if self.i32(editor + field::MapEditor_category) == 1 {
                                    direction3 = self.rotatePlacement(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                        1,
                                    );
                                    if direction3 != -1 {
                                        self.put_i32(
                                            editor + field::MapEditor_direction,
                                            direction3,
                                        );
                                    }
                                }
                            }
                            if !((held & 512) != 0) {
                                if (pressed & 0x4000) != 0 {
                                    self.eraseMapSelection(editor);
                                    if self.i32(data::mapError) != -1 {
                                        self.playSound(50, 4095, 4095);
                                    } else {
                                        self.playSound(49, 4095, 4095);
                                    }
                                } else if ((held & 0x4000) != 0) && (changed != 0) {
                                    self.eraseMapSelection(editor);
                                    if self.i32(data::mapError) != -1 {
                                        self.playSound(50, 4095, 4095);
                                    } else {
                                        self.playSound(49, 4095, 4095);
                                    }
                                }
                            }
                            if (pressed & 8192) != 0 {
                                if (self.i32(editor + field::MapEditor_hasPlacement) == 1)
                                    && (self.canEditPatrol(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    ) != 0)
                                {
                                    self.put_i32(editor + field::MapEditor_editingRoute, 1);
                                    self.put_i32(editor + field::MapEditor_routeAction, 0);
                                    self.put_i32(editor + field::MapEditor_routeTimer, 0);
                                    self.put_i32(editor + field::MapEditor_routeReverse, 0);
                                    self.put_i32(
                                        editor + field::MapEditor_placement,
                                        self.findPlacement(
                                            self.i32(editor + field::MapEditor_layer),
                                            self.i32(editor + field::MapEditor_z),
                                            self.i32(editor + field::MapEditor_x),
                                        ),
                                    );
                                    self.playSound(22, 4095, 4095);
                                    self.put_i32(
                                        editor + field::MapEditor_routeFacing,
                                        self.routeDirection(
                                            self.i32(editor + field::MapEditor_placement),
                                        ),
                                    );
                                    actor = (self.i32(data::mapData) + field::MapData_placements)
                                        + self.i32(editor + field::MapEditor_placement) * 432;
                                    self.put_i32(
                                        editor + field::MapEditor_routeStep,
                                        (self.i8(actor + field::Placement_routeLength) as i32) - 1,
                                    );
                                    self.getRoutePosition(
                                        self.i32(editor + field::MapEditor_placement),
                                        self.i32(editor + field::MapEditor_routeStep),
                                        editor + field::MapEditor_layer,
                                        editor + field::MapEditor_z,
                                        editor + field::MapEditor_x,
                                    );
                                    self.moveTileHighlight(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    );
                                } else if (self.i32(editor + field::MapEditor_hasPlacement) == 1)
                                    && !(self.canEditPatrol(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    ) != 0)
                                {
                                    self.put_i32(data::mapError, 4);
                                    self.put_i32(data::mapErrorTimer, 30);
                                } else {
                                    result5 = self.applyMapSelection(editor, 1);
                                    if self.i32(editor + field::MapEditor_category) == 2 {
                                        if !(result5 != 0) {
                                            self.playSound(50, 4095, 4095);
                                        } else {
                                            self.playSound(81, 4095, 4095);
                                        }
                                    } else if (result5 & 1054) != 0 {
                                        self.playSound(81, 4095, 4095);
                                    } else {
                                        self.playSound(50, 4095, 4095);
                                    }
                                }
                            } else if ((held & 8192) != 0) && (changed != 0) {
                                result6 = self.applyMapSelection(editor, 0);
                                if self.i32(editor + field::MapEditor_category) == 2 {
                                    if !(result6 != 0) {
                                        self.playSound(50, 4095, 4095);
                                    } else {
                                        self.playSound(81, 4095, 4095);
                                    }
                                } else if (result6 & 1054) != 0 {
                                    self.playSound(81, 4095, 4095);
                                } else {
                                    self.playSound(50, 4095, 4095);
                                }
                            }
                            if (pressed & 4096) != 0 {
                                result7 = self.applyMapSelection(editor, 2);
                                if self.i32(editor + field::MapEditor_category) == 2 {
                                    if result7 == 2 {
                                        self.playSound(49, 4095, 4095);
                                    } else if result7 == 1 {
                                        self.playSound(23, 4095, 4095);
                                    }
                                } else if (result7 & 1054) != 0 {
                                    self.playSound(81, 4095, 4095);
                                } else {
                                    self.playSound(50, 4095, 4095);
                                }
                            } else if ((held & 4096) != 0) && (changed != 0) {
                                result8 = self.applyMapSelection(editor, 2);
                                if self.i32(editor + field::MapEditor_category) == 2 {
                                    if result8 == 2 {
                                        self.playSound(49, 4095, 4095);
                                    } else if result8 == 1 {
                                        self.playSound(23, 4095, 4095);
                                    }
                                } else if (result8 & 1054) != 0 {
                                    self.playSound(81, 4095, 4095);
                                } else {
                                    self.playSound(50, 4095, 4095);
                                }
                            }
                            if (self.i32(editor + field::MapEditor_category) == 1)
                                && (self.i32(editor + field::MapEditor_hasPlacement) != 0)
                            {
                                index = self.findPlacement(
                                    self.i32(editor + field::MapEditor_layer),
                                    self.i32(editor + field::MapEditor_z),
                                    self.i32(editor + field::MapEditor_x),
                                );
                                preview = (self.i32(data::mapData) + field::MapData_placements)
                                    + index * 432;
                                if (self.i8(preview + field::Placement_routeLength) as i32) > 0 {
                                    self.put_i32(
                                        editor + field::MapEditor_routeTimer,
                                        self.i32(editor + field::MapEditor_routeTimer)
                                            .wrapping_add(1),
                                    );
                                    if self.i32(editor + field::MapEditor_routeTimer) >= 30 {
                                        self.put_i32(editor + field::MapEditor_routeTimer, 0);
                                        if !(self.i32(editor + field::MapEditor_routeReverse) != 0)
                                        {
                                            self.put_i32(
                                                editor + field::MapEditor_routeStep,
                                                self.i32(editor + field::MapEditor_routeStep)
                                                    .wrapping_add(1),
                                            );
                                        } else {
                                            self.put_i32(
                                                editor + field::MapEditor_routeStep,
                                                self.i32(editor + field::MapEditor_routeStep)
                                                    .wrapping_sub(1),
                                            );
                                        }
                                        if self.i32(editor + field::MapEditor_routeStep)
                                            >= (self.i8(preview + field::Placement_routeLength)
                                                as i32)
                                        {
                                            if self.routeEndsAway(index) != 0 {
                                                self.put_i32(
                                                    editor + field::MapEditor_routeStep,
                                                    (self.i8(preview + field::Placement_routeLength)
                                                        as i32)
                                                        - 1,
                                                );
                                                self.put_i32(
                                                    editor + field::MapEditor_routeReverse,
                                                    1 - self.i32(
                                                        editor + field::MapEditor_routeReverse,
                                                    ),
                                                );
                                            } else {
                                                self.put_i32(
                                                    editor + field::MapEditor_routeStep,
                                                    0,
                                                );
                                            }
                                        }
                                        if self.i32(editor + field::MapEditor_routeStep) < 0 {
                                            self.put_i32(editor + field::MapEditor_routeStep, 0);
                                            self.put_i32(
                                                editor + field::MapEditor_routeReverse,
                                                1 - self
                                                    .i32(editor + field::MapEditor_routeReverse),
                                            );
                                        }
                                    }
                                } else {
                                    self.put_i32(editor + field::MapEditor_routeStep, -1);
                                    self.put_i32(editor + field::MapEditor_routeTimer, 0);
                                    self.put_i32(editor + field::MapEditor_routeReverse, 0);
                                }
                            } else {
                                self.put_i32(editor + field::MapEditor_routeStep, -1);
                                self.put_i32(editor + field::MapEditor_routeTimer, 0);
                                self.put_i32(editor + field::MapEditor_routeReverse, 0);
                            }
                            if self.i32(editor + field::MapEditor_category) == 2 {
                                self.put_i32(
                                    editor + field::MapEditor_hasItem,
                                    if self.hasItemPlacement(
                                        self.i32(editor + field::MapEditor_layer),
                                        self.i32(editor + field::MapEditor_z),
                                        self.i32(editor + field::MapEditor_x),
                                    ) > 0
                                    {
                                        1
                                    } else {
                                        0
                                    },
                                );
                            } else {
                                self.put_i32(editor + field::MapEditor_hasItem, 0);
                            }
                        }
                    }
                    if self.i32(editor + field::MapEditor_cameraAngle)
                        == self.i32(editor + field::MapEditor_viewAngle)
                    {
                        if (stick & 32) != 0 {
                            {
                                let place = editor + field::MapEditor_cameraAngle;
                                self.put_i32(place, self.i32(place) + 30);
                            };
                            if (stickPressed & 32) != 0 {
                                self.playSound(43, 4095, 4095);
                            }
                        }
                        if (stick & 128) != 0 {
                            {
                                let place = editor + field::MapEditor_cameraAngle;
                                self.put_i32(place, self.i32(place) - 30);
                            };
                            if (stickPressed & 128) != 0 {
                                self.playSound(43, 4095, 4095);
                            }
                        }
                    }
                    if (held & 512) != 0 {
                        if !(self.i32(editor + field::MapEditor_editingRoute) != 0)
                            && ((pressed & 0x4000) != 0)
                        {
                            angle2 = self.i32(editor + field::MapEditor_viewAngle);
                            if angle2 > 0 {
                                'cycle12: while angle2 > 180 {
                                    angle2 = angle2 - 360;
                                }
                            } else {
                                'cycle13: while angle2 < -180 {
                                    angle2 = angle2 + 360;
                                }
                            }
                            self.put_i32(editor + field::MapEditor_cameraAngle, 0);
                            self.put_i32(editor + field::MapEditor_viewAngle, angle2);
                        }
                        if (stick & 16) != 0 {
                            {
                                let place = editor + field::MapEditor_cameraDistance;
                                self.put_i32(place, self.i32(place) - 30);
                            };
                        }
                        if (stick & 64) != 0 {
                            {
                                let place = editor + field::MapEditor_cameraDistance;
                                self.put_i32(place, self.i32(place) + 30);
                            };
                        }
                        if self.i32(editor + field::MapEditor_cameraDistance) < 100 {
                            self.put_i32(editor + field::MapEditor_cameraDistance, 100);
                        }
                        if self.i32(editor + field::MapEditor_cameraDistance) > 2000 {
                            self.put_i32(editor + field::MapEditor_cameraDistance, 2000);
                        }
                    } else {
                        if (stick & 16) != 0 {
                            self.put_i32(
                                editor + field::MapEditor_cameraPitch,
                                self.i32(editor + field::MapEditor_cameraPitch)
                                    .wrapping_sub(1),
                            );
                            if (stickPressed & 16) != 0 {
                                self.playSound(43, 4095, 4095);
                            }
                        }
                        if (stick & 64) != 0 {
                            self.put_i32(
                                editor + field::MapEditor_cameraPitch,
                                self.i32(editor + field::MapEditor_cameraPitch)
                                    .wrapping_add(1),
                            );
                            if (stickPressed & 64) != 0 {
                                self.playSound(43, 4095, 4095);
                            }
                        }
                        if self.i32(editor + field::MapEditor_cameraPitch) < 3 {
                            self.put_i32(editor + field::MapEditor_cameraPitch, 3);
                        }
                        if self.i32(editor + field::MapEditor_cameraPitch) > 85 {
                            self.put_i32(editor + field::MapEditor_cameraPitch, 85);
                        }
                    }
                    break 'cases1;
                }
                2 => {
                    if self.i32(editor + field::MapEditor_result) != 0 {
                        self.put_i32(editor + field::MapEditor_step, 1);
                    }
                    break 'cases1;
                }
                3 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(data::waterEnabled, 0);
                        self.put_i32(editor + field::MapEditor_result, 0);
                        self.startSceneEditor(editor + field::MapEditor_result);
                        self.put_i32(editor + field::MapEditor_step, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.i32(editor + field::MapEditor_result) != 2 {
                        return;
                    }
                    self.startMusic(data::mapEditorTrack, 0);
                    self.showTileHighlight();
                    self.put_i32(data::waterEnabled, 1);
                    self.requestFade(5, 0x20000000);
                    self.put_i32(editor + field::MapEditor_step, 5);
                    return;
                }
                5 => {
                    if !(self.fadeFinished() != 0) {
                        return;
                    }
                    self.put_i32(editor + field::MapEditor_step, 1);
                    return;
                }
                6 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(data::waterEnabled, 0);
                        self.put_i32(editor + field::MapEditor_mapMode, 0);
                        self.put_i32(editor + field::MapEditor_miniMapMode, 0);
                        self.put_i32(editor + field::MapEditor_result, 0);
                        self.startEditorHelp(editor + field::MapEditor_result);
                        self.put_i32(editor + field::MapEditor_step, 7);
                    }
                    break 'cases1;
                }
                7 => {
                    if !(self.i32(editor + field::MapEditor_result) != 0) {
                        return;
                    }
                    self.startMusic(data::mapEditorTrack, 0);
                    self.showTileHighlight();
                    self.put_i32(data::waterEnabled, 1);
                    self.requestFade(5, 0x20000000);
                    self.put_i32(editor + field::MapEditor_step, 8);
                    return;
                }
                8 => {
                    if !(self.fadeFinished() != 0) {
                        return;
                    }
                    self.put_i32(editor + field::MapEditor_step, 1);
                    return;
                }
                9 => {
                    if self.fadeFinished() != 0 {
                        if self.i32(editor + field::MapEditor_object) >= 0 {
                            object5 = self.i32(
                                (self.i32(data::mapData) + field::MapData_indexedObjects)
                                    + self.i32(editor + field::MapEditor_object) * 4,
                            );
                            self.put_i8(object5 + field::MapObject_translucent, 0);
                            self.invalidateObjectParts(object5);
                        }
                        self.geFogRange(
                            self.f32(data::shortFogRange),
                            self.f32(data::shortFogRange + 4),
                            0xff000000,
                        );
                        self.put_f32(data::mapDrawDistance, self.f32(data::shortFogRange + 4));
                        self.stopMiniMap();
                        if !(self.i8(data::currentStage + field::MissionStage_character) != 0) {
                            self.setPlayerCharacter(0, 2);
                        } else {
                            self.setPlayerCharacter(
                                0,
                                (self.i8(data::currentStage + field::MissionStage_character)
                                    as i32)
                                    - 1,
                            );
                        }
                        if self.i8(data::currentStage + field::MissionStage_gameMode) != 0 {
                            self.setPlayerCharacter(1, 1);
                        }
                        self.gameFree(self.i32(editor + field::MapEditor_modelData));
                        i = 0;
                        'cycle14: while i < self.i32(editor + field::MapEditor_nextIcon) {
                            self.freeTexture(853 + i);
                            i = i.wrapping_add(1);
                        }
                        self.freeTextureGroup(data::mapEditorTextures);
                        i = 0;
                        'cycle15: while i <= 43 {
                            self.freeTexture(
                                self.i32((data::cutsceneImages + i * 16) + field::TextureEntry_id),
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_i32(editor + field::MapEditor_result, 0);
                        self.put_u32(data::missionRules, 0);
                        {
                            let place = data::missionRules;
                            self.put_u32(place, self.u32(place) | 32);
                        };
                        self.startMissionGame(editor + field::MapEditor_result);
                        self.setMapDrawing(1);
                        self.put_i32(editor + field::MapEditor_step, 10);
                    }
                    break 'cases1;
                }
                10 => {
                    if !(self.i32(editor + field::MapEditor_result) != 0) {
                        return;
                    }
                    self.put_i32(editor + field::MapEditor_step, 24);
                    return;
                }
                11 => {
                    if self.i32(editor + field::MapEditor_object) >= 0 {
                        object6 = self.i32(
                            (self.i32(data::mapData) + field::MapData_indexedObjects)
                                + self.i32(editor + field::MapEditor_object) * 4,
                        );
                        self.put_i8(object6 + field::MapObject_translucent, 1);
                        self.invalidateObjectParts(object6);
                    }
                    self.geFogRange(
                        self.f32(data::longFogRange),
                        self.f32(data::longFogRange + 4),
                        0xff000000,
                    );
                    self.put_f32(data::mapDrawDistance, self.f32(data::longFogRange + 4));
                    self.put_u32(data::stageExitFlags, 0);
                    i = 0;
                    'cycle16: while i < 4096 {
                        self.put_i8(
                            ((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                                + field::MapTile_miniMapDirty,
                            1,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(editor + field::MapEditor_mapMode, 0);
                    self.put_i32(editor + field::MapEditor_miniMapMode, 0);
                    self.startMiniMap(
                        editor + field::MapEditor_miniMapMode,
                        editor + field::MapEditor_layer,
                    );
                    self.resetPitfalls();
                    self.resetDoors();
                    self.setupMapDrawing();
                    self.clearObjectGroups();
                    self.invalidateMapObjects();
                    self.put_i32(data::waterEnabled, 1);
                    self.put_i32(editor + field::MapEditor_step, 12);
                    break 'cases1;
                }
                12 => {
                    self.put_i32(editor + field::MapEditor_step, 13);
                    break 'cases1;
                }
                13 => {
                    self.put_i32(editor + field::MapEditor_step, 14);
                    break 'cases1;
                }
                14 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.startMusic(data::mapEditorTrack, 0);
                    self.requestFade(5, 0x20000000);
                    self.put_i32(editor + field::MapEditor_step, 15);
                    choice1 = 15;
                    continue 'cases1;
                }
                15 => {
                    if self.fadeFinished() != 0 {
                        self.showTileHighlight();
                        self.setMapDrawing(0);
                        self.put_u32(data::missionRules, 0);
                        {
                            let place = data::missionRules;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.put_i32(editor + field::MapEditor_step, 1);
                    }
                    break 'cases1;
                }
                16 => {
                    if !(self.fadeFinished() != 0) {
                        return;
                    }
                    self.stopWater();
                    self.destroyDoors();
                    self.stopPitfalls();
                    self.stopMiniMap();
                    i = 0;
                    'cycle17: while i < 4096 {
                        self.put_i8(
                            ((self.i32(data::mapData) + field::MapData_tiles) + i * 44)
                                + field::MapTile_miniMapDirty,
                            1,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(editor + field::MapEditor_leaving, 1);
                    self.put_i32(self.i32(editor + field::MapEditor_next), 7);
                    self.put_i32(editor + field::MapEditor_step, 23);
                    return;
                }
                17 => {
                    if (pressed & 8192) != 0 {
                        if !(self.i32(editor + field::MapEditor_answer) != 0) {
                            self.playSound(22, 4095, 4095);
                            self.put_i32(editor + field::MapEditor_answer, 0);
                            self.put_i32(editor + field::MapEditor_answerTimer, 0);
                            self.put_i32(editor + field::MapEditor_prompt, 2);
                            self.put_i32(editor + field::MapEditor_step, 18);
                        } else {
                            self.playSound(84, 4095, 4095);
                            self.put_i32(editor + field::MapEditor_prompt, 0);
                            self.put_i32(editor + field::MapEditor_step, 1);
                        }
                    } else if (pressed & 0x4000) != 0 {
                        self.playSound(84, 4095, 4095);
                        self.put_i32(editor + field::MapEditor_prompt, 0);
                        self.put_i32(editor + field::MapEditor_step, 1);
                    } else if (pressed & ((16 | 64) as u32)) != 0 {
                        self.put_i32(editor + field::MapEditor_answerTimer, 2);
                        self.put_i32(
                            editor + field::MapEditor_answer,
                            1 - self.i32(editor + field::MapEditor_answer),
                        );
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                18 => {
                    if (pressed & 8192) != 0 {
                        if !(self.i32(editor + field::MapEditor_answer) != 0) {
                            self.playSound(22, 4095, 4095);
                            self.put_i32(editor + field::MapEditor_step, 19);
                        } else {
                            self.playSound(84, 4095, 4095);
                            self.put_i32(editor + field::MapEditor_step, 21);
                        }
                    } else if (pressed & 0x4000) != 0 {
                        self.playSound(84, 4095, 4095);
                        self.put_i32(editor + field::MapEditor_step, 21);
                    } else if (pressed & ((16 | 64) as u32)) != 0 {
                        self.put_i32(editor + field::MapEditor_answerTimer, 2);
                        self.put_i32(
                            editor + field::MapEditor_answer,
                            1 - self.i32(editor + field::MapEditor_answer),
                        );
                        self.playSound(21, 4095, 4095);
                    }
                    break 'cases1;
                }
                19 => {
                    self.saveStageMap(data::stageMap);
                    self.put_i32(editor + field::MapEditor_result, 0);
                    self.startSaveTask(6, 0, editor + field::MapEditor_result);
                    self.put_i32(editor + field::MapEditor_step, 20);
                    break 'cases1;
                }
                20 => {
                    if self.i32(editor + field::MapEditor_result) != 0 {
                        if self.i32(editor + field::MapEditor_result) == 1 {
                            self.put_i32(editor + field::MapEditor_step, 21);
                        } else {
                            self.put_i32(editor + field::MapEditor_prompt, 0);
                            self.put_i32(editor + field::MapEditor_answer, 1);
                            self.put_i32(editor + field::MapEditor_step, 1);
                        }
                    }
                    break 'cases1;
                }
                21 => {
                    self.requestFade(5, 0x40000000);
                    self.stopMusic(1);
                    self.put_i32(editor + field::MapEditor_reserved4C, 0);
                    self.put_i32(editor + field::MapEditor_step, 22);
                    break 'cases1;
                }
                22 => {
                    if !(self.fadeFinished() != 0) {
                        return;
                    }
                    self.stopWater();
                    self.destroyDoors();
                    self.stopPitfalls();
                    self.stopMiniMap();
                    self.put_i32(self.i32(editor + field::MapEditor_next), 4);
                    self.put_i32(editor + field::MapEditor_step, 23);
                    return;
                }
                23 => {
                    self.hideTileHighlight();
                    self.freeMapAssets();
                    self.gameFree(self.i32(editor + field::MapEditor_modelData));
                    i = 0;
                    'cycle18: while i < self.i32(editor + field::MapEditor_nextIcon) {
                        self.freeTexture(853 + i);
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(editor + field::MapEditor_nextIcon, 0);
                    self.freeTextureGroup(data::mapEditorTextures);
                    self.releaseMapDrawing();
                    self.endTask(task);
                    return;
                }
                24 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.resetMapCommands();
                    self.put_i32(data::waterEnabled, 0);
                    self.put_i32(editor + field::MapEditor_result, 0);
                    self.put_i32(
                        editor + field::MapEditor_modelData,
                        self.gameAlloc(0x8000, 1),
                    );
                    self.put_i32(editor + field::MapEditor_step, 25);
                    return;
                }
                25 => {
                    if 0 >= self.requestRead(
                        data::editorModelFile,
                        self.i32(editor + field::MapEditor_modelData),
                        0,
                        0x8000,
                        editor + field::MapEditor_result,
                    ) {
                        return;
                    }
                    self.put_i32(editor + field::MapEditor_step, 26);
                    return;
                }
                26 => {
                    if !(self.i32(editor + field::MapEditor_result) != 0) {
                        return;
                    }
                    i = 0;
                    'cycle19: while i < 18 {
                        data = self.i32(editor + field::MapEditor_modelData)
                            + self
                                .i32((data::editorModelEntries + i * 8) + field::ModelEntry_offset)
                                * 1;
                        model = (editor + field::MapEditor_models) + i * 12;
                        self.linkModel(model, data);
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(editor + field::MapEditor_step, 27);
                    return;
                }
                27 => {
                    self.put_i32(editor + field::MapEditor_result, 0);
                    self.loadTextureGroup(
                        data::mapEditorTextures,
                        data::mapEditorArchive,
                        editor + field::MapEditor_result,
                    );
                    self.put_i32(editor + field::MapEditor_step, 28);
                    return;
                }
                28 => {
                    if !(self.i32(editor + field::MapEditor_result) != 0) {
                        return;
                    }
                    if (((self.i8(data::currentStage + field::MissionStage_missionType) as i32)
                        == 4)
                        || ((self.i8(data::currentStage + field::MissionStage_missionType) as i32)
                            == 14))
                        || ((self.i8(data::currentStage + field::MissionStage_missionType) as i32)
                            == 13)
                    {
                        self.put_i32(
                            editor + field::MapEditor_iconCount,
                            (self
                                .i8((self.i32(data::mapData) + 278200)
                                    + field::MapData_characterCount)
                                as i32)
                                + 1,
                        );
                    } else {
                        self.put_i32(
                            editor + field::MapEditor_iconCount,
                            self.i8(
                                (self.i32(data::mapData) + 278200) + field::MapData_characterCount
                            ) as i32,
                        );
                    }
                    self.put_i32(editor + field::MapEditor_nextIcon, 0);
                    self.put_i32(editor + field::MapEditor_step, 29);
                    return;
                }
                29 => {
                    self.put_i32(editor + field::MapEditor_result, 0);
                    i = self.i32(
                        data::specialCharacters + self.i32(editor + field::MapEditor_nextIcon) * 4,
                    );
                    if i == -1 {
                        if self.i32(editor + field::MapEditor_nextIcon) == 0 {
                            i = 2;
                        } else {
                            i = 1
                        }
                    }
                    i = self.i32(data::editorCharacterIndex + i * 4);
                    icon = data::editorCharacterIcons + i * 16;
                    self.loadTexture(
                        853 + self.i32(editor + field::MapEditor_nextIcon),
                        data::mapEditorArchive,
                        self.i32(icon + field::TextureEntry_offset),
                        self.i32(icon + field::TextureEntry_size),
                        0,
                        editor + field::MapEditor_result,
                    );
                    self.put_i32(editor + field::MapEditor_step, 30);
                    return;
                    choice1 = 30;
                    continue 'cases1;
                }
                30 => {
                    if !(self.i32(editor + field::MapEditor_result) != 0) {
                        return;
                    }
                    self.put_i32(
                        editor + field::MapEditor_nextIcon,
                        self.i32(editor + field::MapEditor_nextIcon).wrapping_add(1),
                    );
                    if self.i32(editor + field::MapEditor_nextIcon)
                        < self.i32(editor + field::MapEditor_iconCount)
                    {
                        self.put_i32(editor + field::MapEditor_step, 29);
                    } else {
                        self.put_i32(editor + field::MapEditor_step, 11);
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        self.memset(up3, 0, 12);
        self.put_f32(up3 + 0, 0.0f32);
        self.put_f32(up3 + 4, 1.0f32);
        self.put_f32(up3 + 8, 0.0f32);
        if self.i32(editor + field::MapEditor_cameraAngle)
            > self.i32(editor + field::MapEditor_viewAngle)
        {
            {
                let place = editor + field::MapEditor_viewAngle;
                self.put_i32(place, self.i32(place) + 5);
            };
        }
        if self.i32(editor + field::MapEditor_cameraAngle)
            < self.i32(editor + field::MapEditor_viewAngle)
        {
            {
                let place = editor + field::MapEditor_viewAngle;
                self.put_i32(place, self.i32(place) - 5);
            };
        }
        x3 = 200.0f32 * (self.i32(editor + field::MapEditor_x) as f32);
        y = self.i16(
            (data::stageMap + field::MapData_layerHeights)
                + self.i32(editor + field::MapEditor_layer) * 2,
        ) as f32;
        z3 = -200.0f32 * (self.i32(editor + field::MapEditor_z) as f32);
        self.cursorVector(focus, x3, y, z3, 1.0f32);
        self.put_f32(
            eye + field::Vec4_x,
            self.put_f32(eye + field::Vec4_z, 0.0f32),
        );
        self.put_f32(
            eye + field::Vec4_y,
            self.i32(editor + field::MapEditor_cameraDistance) as f32,
        );
        self.put_f32(eye + field::Vec4_w, 0.0f32);
        self.cursorVector(
            (base3 + field::Matrix_column) + 0,
            1.0f32,
            0.0f32,
            0.0f32,
            0.0f32,
        );
        self.cursorVector(
            (base3 + field::Matrix_column) + 16,
            0.0f32,
            1.0f32,
            0.0f32,
            0.0f32,
        );
        self.cursorVector(
            (base3 + field::Matrix_column) + 32,
            0.0f32,
            0.0f32,
            1.0f32,
            0.0f32,
        );
        self.cursorVector(
            (base3 + field::Matrix_column) + 48,
            0.0f32,
            0.0f32,
            0.0f32,
            1.0f32,
        );
        self.rotateMatrixX(
            pitch,
            base3,
            (3.1415927410125732f32 * (self.i32(editor + field::MapEditor_cameraPitch) as f32))
                / 180.0f32,
        );
        self.rotateMatrixY(
            base3,
            pitch,
            self.wrapAngle(
                (3.1415927410125732f32
                    * ((self.i32(editor + field::MapEditor_viewAngle) + 90) as f32))
                    / 180.0f32,
            ),
        );
        self.loadTransform(base3);
        self.transformVector(eye, eye);
        position = eye;
        self.accumulateVector(position, focus);
        {
            let place = eye + field::Vec4_y;
            self.put_f32(place, self.f32(place) * -1.0f32);
        };
        {
            let place = eye + field::Vec4_z;
            self.put_f32(place, self.f32(place) * -1.0f32);
        };
        {
            let place = focus + field::Vec4_y;
            self.put_f32(place, self.f32(place) * -1.0f32);
        };
        {
            let place = focus + field::Vec4_z;
            self.put_f32(place, self.f32(place) * -1.0f32);
        };
        position2 = self.i32(data::mapView) + field::ActorView_eye;
        self.storeVector(position2, eye);
        position2 = self.i32(data::mapView) + field::ActorView_lookAt;
        self.storeVector(position2, focus);
        self.put_f32(
            self.i32(data::mapView) + field::ActorView_distance,
            self.distanceForFov(60.0f32),
        );
        self.drawMapEditor(editor);
    }
}
