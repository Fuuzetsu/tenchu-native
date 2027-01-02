use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkPause(&self) {
        if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
            return;
        }
        if ((self.u16(data::stageState) as i32) != 13)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            return;
        }
        if (self.u32(data::stageExitFlags) & 0x772f4) != 0 {
            return;
        }
        if (self.u32(data::stageExitFlags) & 8) != 0 {
            return;
        }
        if !(self.screenIsClear() != 0) {
            return;
        }
        if (self.u32(data::buttonsPressed) & 8) != 0 {
            {
                let place = data::pauseMenu + field::PauseMenu_paused;
                self.put_i32(place, self.i32(place) ^ 1);
            };
            self.resetPause();
            if (self.u32(data::missionRules) & 4) != 0 {
                return;
            }
            {
                let place = data::gameFlags;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            self.playSound(25, 4095, 4095);
        }
    }
    pub(crate) fn checkResume(&self) {
        if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
            return;
        }
        if ((self.u16(data::stageState) as i32) != 13)
            && ((self.u16(data::stageState) as i32) != 14)
        {
            return;
        }
        if (self.u32(data::stageExitFlags) & 0x772f4) != 0 {
            return;
        }
        if (self.u32(data::stageExitFlags) & 8) != 0 {
            return;
        }
        if !(self.screenIsClear() != 0) {
            return;
        }
        if (self.u32(data::buttonsPressed) & 8) != 0 {
            {
                let place = data::pauseMenu + field::PauseMenu_paused;
                self.put_i32(place, self.i32(place) ^ 1);
            };
            self.resetPause();
            if (self.u32(data::missionRules) & 4) != 0 {
                return;
            }
            {
                let place = data::gameFlags;
                self.put_u32(place, self.u32(place) ^ 0x80000000);
            };
            self.playSound(26, 4095, 4095);
        }
    }
    pub(crate) fn pauseIdle(&self) {}
    pub(crate) fn startPauseMenu(&self) {
        let mut control: i32 = 0;
        let mut display: i32 = 0;
        self.memset(data::pauseMenu, 0, 28);
        control = self.createTask(data::updatePause, 0, 72, 1, 2, data::pauseName, 0, 0, 0);
        self.put_u8((control + field::PauseControl_task) + field::Task_type, 1);
        self.put_i32(
            (control + field::PauseControl_task) + field::Task_alternate,
            data::updatePause,
        );
        self.put_i32(control + field::PauseControl_menu, data::pauseMenu);
        display = self.createTask(
            data::drawPause,
            0x61b3,
            68,
            1,
            2,
            data::pauseDisplayName,
            0,
            0,
            0,
        );
        self.put_i32(
            (display + field::PauseDisplay_task) + field::Task_alternate,
            data::drawPause,
        );
        self.put_i32(display + field::PauseDisplay_menu, data::pauseMenu);
    }
    pub(crate) fn closePauseMenu(&self) {
        self.put_i32(data::pauseMenu + field::PauseMenu_paused, 0);
        self.resetPause();
    }
    pub(crate) fn pauseTitle(&self) -> i32 {
        self.closePauseMenu();
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
        };
        self.put_u16(data::stageState, 22);
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x400000);
        };
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) | 2);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x10000000);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        self.stopMusic(1);
        1
    }
    pub(crate) fn pauseNetStop(&self) -> i32 {
        self.closePauseMenu();
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x400000);
        };
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) | 0x80000);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        self.stopMusic(1);
        1
    }
    pub(crate) fn pauseRestart(&self) -> i32 {
        self.closePauseMenu();
        self.requestRestart();
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
        };
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) | 64);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x10000000);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        self.stopMusic(1);
        1
    }
    pub(crate) fn pauseItemSelect(&self) -> i32 {
        self.closePauseMenu();
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
        };
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) | 32);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x10000000);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        self.stopMusic(1);
        1
    }
    pub(crate) fn pauseRestartCustom(&self) -> i32 {
        self.closePauseMenu();
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
        };
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) | 256);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        self.stopMusic(1);
        1
    }
    pub(crate) fn pauseConstruction(&self) -> i32 {
        self.closePauseMenu();
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
        };
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) | 128);
        };
        {
            let place = data::gameFlags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        self.stopMusic(1);
        1
    }
    pub(crate) fn updatePause(&self, task: i32) {
        let mut i: i32 = 0;
        let control: i32 = task;
        if !(self.i8(data::pauseInput) != 0) {
            return;
        }
        if !(self.i32(data::pauseEnabled) != 0) {
            return;
        }
        if !(self.i32(self.i32(control + field::PauseControl_menu) + field::PauseMenu_paused) != 0)
        {
            return;
        }
        let mut choice1 =
            self.i32(self.i32(control + field::PauseControl_menu) + field::PauseMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    i = 0;
                    'cycle2: while i < 1 {
                        self.put_f32(
                            (self.i32(control + field::PauseControl_menu) + field::PauseMenu_pulse)
                                + i * 4,
                            0.0f32,
                        );
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle3: while i < 4 {
                        self.put_i8(
                            (self.i32(control + field::PauseControl_menu)
                                + field::PauseMenu_itemState)
                                + i,
                            0,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_f32(
                        self.i32(control + field::PauseControl_menu) + field::PauseMenu_arrowOffset,
                        0.0f32,
                    );
                    {
                        let place =
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_step;
                        self.put_i32(place, self.i32(place).wrapping_add(1));
                    };
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.u32(data::missionRules) & (((1 | 2) | 16) as u32)) != 0 {
                        if (self.u32(data::buttonsRepeated) & 16) != 0 {
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor;
                                self.put_i32(place, self.i32(place).wrapping_sub(1));
                            };
                            self.playSound(21, 4095, 4095);
                        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor;
                                self.put_i32(place, self.i32(place).wrapping_add(1));
                            };
                            self.playSound(21, 4095, 4095);
                        }
                        if self.i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_cursor,
                        ) < 0
                        {
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor,
                                ((128 / 32) as u32).wrapping_sub(1) as i32,
                            );
                        } else if (self.i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_cursor,
                        ) as u32)
                            > ((128 / 32) as u32).wrapping_sub(1)
                        {
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor,
                                0,
                            );
                        }
                        if (self.u32(data::buttonsPressed) & 8192) != 0 {
                            self.playSound(22, 4095, 4095);
                            if !(self.i32(
                                (data::missionPause
                                    + self.i32(
                                        self.i32(control + field::PauseControl_menu)
                                            + field::PauseMenu_cursor,
                                    ) * 32)
                                    + field::PauseOption_select,
                            ) != 0)
                            {
                                {
                                    let place = data::pauseMenu + field::PauseMenu_paused;
                                    self.put_i32(place, self.i32(place) ^ 1);
                                };
                                self.resetPause();
                                if 1 != 0 {
                                    {
                                        let place = data::gameFlags;
                                        self.put_u32(place, self.u32(place) & !0x80000000);
                                    };
                                }
                                return;
                            }
                            self.put_i32(control + field::PauseControl_options, data::missionPause);
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_confirm,
                                1,
                            );
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_step;
                                self.put_i32(place, self.i32(place).wrapping_add(1));
                            };
                        }
                    } else if (self.u32(data::missionRules) & 4) != 0 {
                        if (self.u32(data::buttonsRepeated) & 16) != 0 {
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor;
                                self.put_i32(place, self.i32(place).wrapping_sub(1));
                            };
                            self.playSound(21, 4095, 4095);
                        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor;
                                self.put_i32(place, self.i32(place).wrapping_add(1));
                            };
                            self.playSound(21, 4095, 4095);
                        }
                        if self.i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_cursor,
                        ) < 0
                        {
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor,
                                ((64 / 32) as u32).wrapping_sub(1) as i32,
                            );
                        } else if (self.i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_cursor,
                        ) as u32)
                            > ((64 / 32) as u32).wrapping_sub(1)
                        {
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor,
                                0,
                            );
                        }
                        if (self.u32(data::buttonsPressed) & 8192) != 0 {
                            self.playSound(22, 4095, 4095);
                            if !(self.i32(
                                (data::networkPause
                                    + self.i32(
                                        self.i32(control + field::PauseControl_menu)
                                            + field::PauseMenu_cursor,
                                    ) * 32)
                                    + field::PauseOption_select,
                            ) != 0)
                            {
                                {
                                    let place = data::pauseMenu + field::PauseMenu_paused;
                                    self.put_i32(place, self.i32(place) ^ 1);
                                };
                                self.resetPause();
                                if 0 != 0 {
                                    {
                                        let place = data::gameFlags;
                                        self.put_u32(place, self.u32(place) & !0x80000000);
                                    };
                                }
                                return;
                            }
                            self.put_i32(control + field::PauseControl_options, data::networkPause);
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_confirm,
                                1,
                            );
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_step;
                                self.put_i32(place, self.i32(place).wrapping_add(1));
                            };
                        }
                    } else if (self.u32(data::missionRules) & 32) != 0 {
                        if (self.u32(data::buttonsRepeated) & 16) != 0 {
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor;
                                self.put_i32(place, self.i32(place).wrapping_sub(1));
                            };
                            self.playSound(21, 4095, 4095);
                        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor;
                                self.put_i32(place, self.i32(place).wrapping_add(1));
                            };
                            self.playSound(21, 4095, 4095);
                        }
                        if self.i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_cursor,
                        ) < 0
                        {
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor,
                                ((96 / 32) as u32).wrapping_sub(1) as i32,
                            );
                        } else if (self.i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_cursor,
                        ) as u32)
                            > ((96 / 32) as u32).wrapping_sub(1)
                        {
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_cursor,
                                0,
                            );
                        }
                        if (self.u32(data::buttonsPressed) & 8192) != 0 {
                            self.playSound(22, 4095, 4095);
                            if !(self.i32(
                                (data::customPause
                                    + self.i32(
                                        self.i32(control + field::PauseControl_menu)
                                            + field::PauseMenu_cursor,
                                    ) * 32)
                                    + field::PauseOption_select,
                            ) != 0)
                            {
                                {
                                    let place = data::pauseMenu + field::PauseMenu_paused;
                                    self.put_i32(place, self.i32(place) ^ 1);
                                };
                                self.resetPause();
                                if 1 != 0 {
                                    {
                                        let place = data::gameFlags;
                                        self.put_u32(place, self.u32(place) & !0x80000000);
                                    };
                                }
                                return;
                            }
                            self.put_i32(control + field::PauseControl_options, data::customPause);
                            self.put_i32(
                                self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_confirm,
                                1,
                            );
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_step;
                                self.put_i32(place, self.i32(place).wrapping_add(1));
                            };
                        }
                    }
                    break 'cases1;
                }
                2 => {
                    if (self.u32(data::buttonsRepeated) & 16) != 0 {
                        {
                            let place = self.i32(control + field::PauseControl_menu)
                                + field::PauseMenu_confirm;
                            self.put_i32(place, self.i32(place).wrapping_sub(1));
                        };
                        self.playSound(21, 4095, 4095);
                    } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                        {
                            let place = self.i32(control + field::PauseControl_menu)
                                + field::PauseMenu_confirm;
                            self.put_i32(place, self.i32(place).wrapping_add(1));
                        };
                        self.playSound(21, 4095, 4095);
                    }
                    if self.i32(
                        self.i32(control + field::PauseControl_menu) + field::PauseMenu_confirm,
                    ) < 0
                    {
                        self.put_i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_confirm,
                            1,
                        );
                    } else if self.i32(
                        self.i32(control + field::PauseControl_menu) + field::PauseMenu_confirm,
                    ) > 1
                    {
                        self.put_i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_confirm,
                            0,
                        );
                    }
                    if (self.u32(data::buttonsPressed) & 8192) != 0 {
                        if self.i32(
                            self.i32(control + field::PauseControl_menu) + field::PauseMenu_confirm,
                        ) == 0
                        {
                            self.dispatch(
                                self.i32(
                                    (self.i32(control + field::PauseControl_options)
                                        + self.i32(
                                            self.i32(control + field::PauseControl_menu)
                                                + field::PauseMenu_cursor,
                                        ) * 32)
                                        + field::PauseOption_select,
                                ),
                                &[],
                            );
                        } else {
                            {
                                let place = self.i32(control + field::PauseControl_menu)
                                    + field::PauseMenu_step;
                                self.put_i32(place, self.i32(place).wrapping_sub(1));
                            };
                        }
                        self.playSound(22, 4095, 4095);
                    } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                        self.playSound(84, 4095, 4095);
                        {
                            let place = self.i32(control + field::PauseControl_menu)
                                + field::PauseMenu_step;
                            self.put_i32(place, self.i32(place).wrapping_sub(1));
                        };
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn drawPause(&self, task: i32) {
        let display: i32 = task;
        if !(self.i32(data::pauseEnabled) != 0) {
            return;
        }
        if !(self.i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_paused) != 0)
        {
            return;
        }
        match self.i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_step) {
            1 => {
                if (self.u32(data::missionRules) & (((1 | 2) | 16) as u32)) != 0 {
                    if ((self.u32(data::missionRules) & 1) != 0)
                        || ((self.u32(data::missionRules) & 2) != 0)
                    {
                        self.setDepthMode(1, 0);
                        self.setBlendMode(1);
                        self.bindTexture(4);
                        self.drawSprite(-78, 18, 0, 480, 128, 0, 0, 480, 128, 0xff000000);
                        self.drawSprite(-80, 16, 0, 480, 128, 0, 0, 480, 128, 0xffffffff);
                    }
                    self.drawMissionPause(display);
                } else if (self.u32(data::missionRules) & 4) != 0 {
                    self.drawNetworkPause(display);
                } else if (self.u32(data::missionRules) & 32) != 0 {
                    self.drawCustomPause(display);
                }
            }
            2 => {
                self.drawPauseConfirmation(display);
            }
            _ => {}
        }
    }
    pub(crate) fn resetPause(&self) {
        let mut i: i32 = 0;
        self.put_i32(data::pauseMenu + field::PauseMenu_cursor, 0);
        self.put_i32(data::pauseMenu + field::PauseMenu_confirm, 0);
        self.put_i32(data::pauseMenu + field::PauseMenu_step, 0);
        i = 0;
        'cycle1: while i < 1 {
            self.put_f32((data::pauseMenu + field::PauseMenu_pulse) + i * 4, 0.0f32);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 4 {
            self.put_i8((data::pauseMenu + field::PauseMenu_itemState) + i, 0);
            i = i.wrapping_add(1);
        }
        self.put_f32(data::pauseMenu + field::PauseMenu_arrowOffset, 0.0f32);
    }
    pub(crate) fn drawMissionPause(&self, task: i32) {
        let display: i32 = task;
        let alpha: i8 = (if (255.0f32
            * self
                .f32((self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0)
                .sin())
            < 0.0f32
        {
            -(255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin())
        } else {
            255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin()
        }) as i8;
        self.put_f32(
            (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
            self.wrapAngle(
                (4.0f32 * 0.01745329238474369f32)
                    + self.f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    ),
            ),
        );
        self.put_f32(
            self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
            if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                < 0.0f32
            {
                4.0f32
            } else if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                > 4.0f32
            {
                0.0f32
            } else {
                0.25f32
                    + self.f32(
                        self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                    )
            },
        );
        self.bindTexture(15);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSprite(
            176,
            0,
            0,
            128,
            48,
            128,
            96,
            128,
            48,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSpriteList(data::missionPauseSprites, 0, 1, 0);
        self.drawSprite(
            208,
            (128 + (self
                .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_cursor)
                * 24)) as i16,
            0,
            64,
            24,
            0,
            32,
            64,
            24,
            0xffffffff,
        );
        self.drawSprite(
            272,
            ((128 - 24)
                + (self
                    .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_cursor)
                    * 24)) as i16,
            0,
            32,
            48,
            0,
            80,
            32,
            48,
            0xffffffff,
        );
        self.drawSprite(
            224,
            (112.0f32
                - self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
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
            (224.0f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
            0,
            32,
            16,
            64,
            16,
            32,
            16,
            0xffffffff,
        );
        self.drawSpriteList(data::missionPauseSprites, 1, 7, 0);
    }
    pub(crate) fn drawNetworkPause(&self, task: i32) {
        let display: i32 = task;
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let alpha: i8 = (if (255.0f32
            * self
                .f32((self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0)
                .sin())
            < 0.0f32
        {
            -(255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin())
        } else {
            255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin()
        }) as i8;
        self.put_f32(
            (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
            self.wrapAngle(
                (4.0f32 * 0.01745329238474369f32)
                    + self.f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    ),
            ),
        );
        self.put_f32(
            self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
            if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                < 0.0f32
            {
                4.0f32
            } else if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                > 4.0f32
            {
                0.0f32
            } else {
                0.25f32
                    + self.f32(
                        self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                    )
            },
        );
        self.bindTexture(15);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if (mode as i32) == 1 {
            self.drawSprite(
                176,
                0,
                0,
                128,
                48,
                0,
                144,
                128,
                48,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
        } else {
            self.drawSprite(
                176,
                0,
                0,
                128,
                48,
                128,
                144,
                128,
                48,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
        }
        self.drawSpriteList(data::networkPauseSprites, 0, 1, 0);
        self.drawSprite(
            208,
            (116 + (self
                .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_cursor)
                * 32)) as i16,
            0,
            64,
            24,
            0,
            32,
            64,
            24,
            0xffffffff,
        );
        self.drawSprite(
            272,
            ((116 - 24)
                + (self
                    .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_cursor)
                    * 32)) as i16,
            0,
            32,
            48,
            0,
            80,
            32,
            48,
            0xffffffff,
        );
        self.drawSprite(
            224,
            (100.0f32
                - self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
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
            (172.0f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
            0,
            32,
            16,
            64,
            16,
            32,
            16,
            0xffffffff,
        );
        self.drawSpriteList(data::networkPauseSprites, 1, 5, 0);
    }
    pub(crate) fn drawCustomPause(&self, task: i32) {
        let display: i32 = task;
        let alpha: i8 = (if (255.0f32
            * self
                .f32((self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0)
                .sin())
            < 0.0f32
        {
            -(255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin())
        } else {
            255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin()
        }) as i8;
        self.put_f32(
            (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
            self.wrapAngle(
                (4.0f32 * 0.01745329238474369f32)
                    + self.f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    ),
            ),
        );
        self.put_f32(
            self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
            if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                < 0.0f32
            {
                4.0f32
            } else if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                > 4.0f32
            {
                0.0f32
            } else {
                0.25f32
                    + self.f32(
                        self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                    )
            },
        );
        self.bindTexture(15);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSpriteList(data::customPauseSprites, 0, 2, 0);
        self.drawSprite(
            208,
            (108 + (self
                .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_cursor)
                * 24)) as i16,
            0,
            64,
            24,
            0,
            32,
            64,
            24,
            0xffffffff,
        );
        self.drawSprite(
            272,
            ((108 - 24)
                + (self
                    .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_cursor)
                    * 24)) as i16,
            0,
            32,
            48,
            0,
            80,
            32,
            48,
            0xffffffff,
        );
        self.drawSprite(
            224,
            (92.0f32
                - self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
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
            (180.0f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
            0,
            32,
            16,
            64,
            16,
            32,
            16,
            0xffffffff,
        );
        self.drawSpriteList(data::customPauseSprites, 2, 7, 0);
    }
    pub(crate) fn drawPauseConfirmation(&self, task: i32) {
        let locals = self.locals(48);
        let mut alpha: i8 = 0;
        let mut display: i32 = 0;
        let mut mode: i8 = 0;
        let header = locals.at(0);
        display = task;
        mode = self.i8(data::currentStage + field::MissionStage_gameMode);
        self.memset(header, 0, 48);
        self.put_f32(header + 0, 128.0f32);
        self.put_f32(header + 4, 96.0f32);
        self.put_f32(header + 8, 128.0f32);
        self.put_f32(header + 12, 48.0f32);
        self.put_f32(header + 16, 0.0f32);
        self.put_f32(header + 20, 144.0f32);
        self.put_f32(header + 24, 128.0f32);
        self.put_f32(header + 28, 48.0f32);
        self.put_f32(header + 32, 128.0f32);
        self.put_f32(header + 36, 144.0f32);
        self.put_f32(header + 40, 128.0f32);
        self.put_f32(header + 44, 48.0f32);
        alpha = (if (255.0f32
            * self
                .f32((self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0)
                .sin())
            < 0.0f32
        {
            -(255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin())
        } else {
            255.0f32
                * self
                    .f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    )
                    .sin()
        }) as i8;
        self.put_f32(
            (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
            self.wrapAngle(
                (4.0f32 * 0.01745329238474369f32)
                    + self.f32(
                        (self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_pulse) + 0,
                    ),
            ),
        );
        self.put_f32(
            self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
            if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                < 0.0f32
            {
                4.0f32
            } else if (0.25f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                ))
                > 4.0f32
            {
                0.0f32
            } else {
                0.25f32
                    + self.f32(
                        self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                    )
            },
        );
        self.bindTexture(15);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if (self.u32(data::missionRules) & 4) != 0 {
            if (mode as i32) == 1 {
                self.drawSprite(
                    176,
                    0,
                    0,
                    128,
                    48,
                    self.f32((header + 16) + 0) as u16,
                    self.f32((header + 16) + 4) as u16,
                    self.f32((header + 16) + 8) as u16,
                    self.f32((header + 16) + 12) as u16,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            } else if (mode as i32) == 2 {
                self.drawSprite(
                    176,
                    0,
                    0,
                    128,
                    48,
                    self.f32((header + 32) + 0) as u16,
                    self.f32((header + 32) + 4) as u16,
                    self.f32((header + 32) + 8) as u16,
                    self.f32((header + 32) + 12) as u16,
                    (alpha as u32).wrapping_shl(24) | 0xffffff,
                );
            }
        } else {
            self.drawSprite(
                176,
                0,
                0,
                128,
                48,
                self.f32((header + 0) + 0) as u16,
                self.f32((header + 0) + 4) as u16,
                self.f32((header + 0) + 8) as u16,
                self.f32((header + 0) + 12) as u16,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
        }
        self.drawSpriteList(data::confirmSprites, 0, 2, 0);
        self.drawSprite(
            208,
            (152 + (self
                .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_confirm)
                * 32)) as i16,
            0,
            64,
            24,
            0,
            32,
            64,
            24,
            0xffffffff,
        );
        self.drawSprite(
            272,
            ((152 - 24)
                + (self
                    .i32(self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_confirm)
                    * 32)) as i16,
            0,
            32,
            48,
            0,
            80,
            32,
            48,
            0xffffffff,
        );
        self.drawSprite(
            224,
            (136.0f32
                - self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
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
            (208.0f32
                + self.f32(
                    self.i32(display + field::PauseDisplay_menu) + field::PauseMenu_arrowOffset,
                )) as i16,
            0,
            32,
            16,
            64,
            16,
            32,
            16,
            0xffffffff,
        );
        self.drawSpriteList(data::confirmSprites, 2, 6, 0);
    }
}
