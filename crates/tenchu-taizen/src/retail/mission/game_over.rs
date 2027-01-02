use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startGameOver(&self) {
        let screen: i32 = self.createTask(
            data::updateGameOver,
            0x61b3,
            136,
            1,
            2,
            data::gameOverName,
            data::cleanupGameOver,
            data::cleanupGameOver,
            0,
        );
        self.put_i32(data::gameOver, screen);
        self.put_i32(screen + field::GameOver_rightAlpha, 0);
        self.put_i32(screen + field::GameOver_leftAlpha, -256);
        self.put_i32(screen + field::GameOver_backgroundAlpha, 0);
    }
    pub(crate) fn updateGameOver(&self, task: i32) {
        let locals = self.locals(144);
        let mut screen: i32 = 0;
        let portraits = locals.at(0);
        let mut pressed: u32 = 0;
        let mut player: i32 = 0;
        let mut map: i8 = 0;
        let mut type_: i8 = 0;
        screen = task;
        self.memset(portraits, 0, 132);
        self.put_i32(portraits + 0, 2);
        self.put_i32(portraits + 4, 2);
        self.put_i32(portraits + 8, 0);
        self.put_i32(portraits + 12, 1);
        self.put_i32(portraits + 16, 1);
        self.put_i32(portraits + 20, 1);
        self.put_i32(portraits + 24, 0);
        self.put_i32(portraits + 28, 1);
        self.put_i32(portraits + 32, 2);
        self.put_i32(portraits + 36, 1);
        self.put_i32(portraits + 40, 0);
        self.put_i32(portraits + 44, 0);
        self.put_i32(portraits + 48, 0);
        self.put_i32(portraits + 52, 0);
        self.put_i32(portraits + 56, 2);
        self.put_i32(portraits + 60, 1);
        self.put_i32(portraits + 64, 1);
        self.put_i32(portraits + 68, 0);
        self.put_i32(portraits + 72, 2);
        self.put_i32(portraits + 76, 0);
        self.put_i32(portraits + 80, 2);
        self.put_i32(portraits + 84, 0);
        self.put_i32(portraits + 88, 1);
        self.put_i32(portraits + 92, 0);
        self.put_i32(portraits + 96, 2);
        self.put_i32(portraits + 100, 0);
        self.put_i32(portraits + 104, 0);
        self.put_i32(portraits + 108, 1);
        self.put_i32(portraits + 112, 0);
        self.put_i32(portraits + 116, 2);
        self.put_i32(portraits + 120, 0);
        self.put_i32(portraits + 124, 3);
        self.put_i32(portraits + 128, 3);
        map = self.i8(data::currentStage + field::MissionStage_mapMode);
        type_ = self.i8(data::currentStage + field::MissionStage_missionType);
        pressed = self.u32(data::buttonsPressed);
        if !((self.u32(data::stageExitFlags) & 8) != 0) {
            return;
        }
        let mut choice1 = self.i32(screen + field::GameOver_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i32(screen + field::GameOver_display, 2);
                    self.requestFade(5, 0x40000000);
                    if !((self.u32(data::missionRules) & 32) != 0) {
                        {
                            let place = data::gameFlags;
                            self.put_u32(place, self.u32(place) | 0x1000000);
                        };
                    }
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !((self.u32(data::missionRules) & 32) != 0) {
                        self.put_i32(screen + field::GameOver_artReady, 0);
                        self.loadTexture(
                            282,
                            data::gameOverArchive,
                            0,
                            0x10800,
                            0,
                            screen + field::GameOver_artReady,
                        );
                    } else {
                        self.put_i32(screen + field::GameOver_artReady, 1);
                    }
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if !(self.i32(screen + field::GameOver_artReady) != 0) {
                        return;
                    }
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    if !((self.u32(data::missionRules) & 32) != 0) {
                        self.startMusic(data::gameOverTrack, 1);
                        self.put_i32(screen + field::GameOver_portraitReady, 0);
                        if self.i32(
                            portraits
                                + (self.u16(
                                    self.i32(self.i32(data::primaryPlayer) + field::Actor_profile)
                                        + field::ActorProfile_id,
                                ) as i32)
                                    * 4,
                        ) == 0
                        {
                            self.loadTexture(
                                283,
                                data::gameOverArchive,
                                0x10800,
                                0x10800,
                                0,
                                screen + field::GameOver_portraitReady,
                            );
                        } else if self.i32(
                            portraits
                                + (self.u16(
                                    self.i32(self.i32(data::primaryPlayer) + field::Actor_profile)
                                        + field::ActorProfile_id,
                                ) as i32)
                                    * 4,
                        ) == 1
                        {
                            self.loadTexture(
                                283,
                                data::gameOverArchive,
                                0x21000,
                                0x10800,
                                0,
                                screen + field::GameOver_portraitReady,
                            );
                        } else if self.i32(
                            portraits
                                + (self.u16(
                                    self.i32(self.i32(data::primaryPlayer) + field::Actor_profile)
                                        + field::ActorProfile_id,
                                ) as i32)
                                    * 4,
                        ) == 2
                        {
                            self.loadTexture(
                                283,
                                data::gameOverArchive,
                                0x31800,
                                0x10800,
                                0,
                                screen + field::GameOver_portraitReady,
                            );
                        } else if self.i32(
                            portraits
                                + (self.u16(
                                    self.i32(self.i32(data::primaryPlayer) + field::Actor_profile)
                                        + field::ActorProfile_id,
                                ) as i32)
                                    * 4,
                        ) == 3
                        {
                            self.loadTexture(
                                283,
                                data::gameOverArchive,
                                0x42000,
                                0x10800,
                                0,
                                screen + field::GameOver_portraitReady,
                            );
                        }
                    } else {
                        self.put_i32(screen + field::GameOver_portraitReady, 1);
                    }
                    self.put_u16(data::stageState, 17);
                    if !((self.u32(data::missionRules) & 4) != 0) {
                        self.setActorControl(0);
                    }
                    self.setPlayerControl(0, self.i32(data::localPlayerSlot) as u32);
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if !(self.i32(screen + field::GameOver_portraitReady) != 0) {
                        return;
                    }
                    if !((self.u32(data::missionRules) & 32) != 0) {
                        self.requestFade(5, 0x20000000);
                    }
                    if ((self.u32(data::missionRules) & 4) != 0)
                        || ((self.u32(data::missionRules) & 32) != 0)
                    {
                        self.put_i32(screen + field::GameOver_display, 2);
                    } else {
                        'cycle2: loop {
                            if (self.i16(data::difficulty) as i32) == 0 {
                                if ((((type_ as i32) == 3) || ((type_ as i32) == 4))
                                    || ((type_ as i32) == 10))
                                    || ((type_ as i32) == 11)
                                {
                                    if self.targetCanResetInPlace() != 0 {
                                        self.put_i32(screen + field::GameOver_display, 1);
                                    } else if self.actorDeathState(
                                        self.i32(
                                            data::players + self.i32(data::localPlayerSlot) * 4,
                                        ),
                                    ) == 2
                                    {
                                        self.put_i32(screen + field::GameOver_display, 1);
                                    } else {
                                        self.put_i32(screen + field::GameOver_display, 0);
                                    }
                                } else if self.actorDeathState(
                                    self.i32(data::players + self.i32(data::localPlayerSlot) * 4),
                                ) == 2
                                {
                                    self.put_i32(screen + field::GameOver_display, 1);
                                } else {
                                    self.put_i32(screen + field::GameOver_display, 0);
                                }
                            } else {
                                self.put_i32(screen + field::GameOver_display, 0);
                            }
                            if !(0 != 0) {
                                break 'cycle2;
                            }
                        }
                    }
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                6 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    if (self.u32(data::missionRules) & 4) != 0 {
                        self.put_i32(screen + field::GameOver_step, 10);
                    } else if (self.u32(data::missionRules) & (((1 | 2) | 16) as u32)) != 0 {
                        self.createEffect(113, 0, 0, 0, 0);
                        'cycle3: loop {
                            if (self.i16(data::difficulty) as i32) == 0 {
                                if ((((type_ as i32) == 3) || ((type_ as i32) == 4))
                                    || ((type_ as i32) == 10))
                                    || ((type_ as i32) == 11)
                                {
                                    if self.targetCanResetInPlace() != 0 {
                                        self.put_i32(screen + field::GameOver_step, 50);
                                    } else if self.actorDeathState(
                                        self.i32(
                                            data::players + self.i32(data::localPlayerSlot) * 4,
                                        ),
                                    ) == 2
                                    {
                                        self.put_i32(screen + field::GameOver_step, 50);
                                    } else {
                                        self.put_i32(screen + field::GameOver_step, 60);
                                    }
                                } else if self.actorDeathState(
                                    self.i32(data::players + self.i32(data::localPlayerSlot) * 4),
                                ) == 2
                                {
                                    self.put_i32(screen + field::GameOver_step, 50);
                                } else {
                                    self.put_i32(screen + field::GameOver_step, 60);
                                }
                            } else {
                                self.put_i32(screen + field::GameOver_step, 60);
                            }
                            if !(0 != 0) {
                                break 'cycle3;
                            }
                        }
                    } else {
                        {
                            let place = data::stageExitFlags;
                            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
                        };
                        self.put_u16(data::stageState, 16);
                        {
                            let place = data::stageExitFlags;
                            self.put_u32(place, self.u32(place) | 128);
                        };
                        self.put_i32(screen + field::GameOver_step, 200);
                    }
                    break 'cases1;
                }
                10 => {
                    self.stopMusic(1);
                    self.freeTexture(282);
                    self.freeTexture(283);
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                11 => {
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                12 => {
                    break 'cases1;
                }
                50 => {
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    choice1 = 51;
                    continue 'cases1;
                }
                51 => {
                    if (pressed & self.u32(data::confirmButton)) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32(screen + field::GameOver_step, 300);
                    }
                    if (pressed & self.u32(data::cancelButton)) != 0 {
                        self.playSound(84, 4095, 4095);
                        self.put_i32(screen + field::GameOver_display, 0);
                        self.put_i32(screen + field::GameOver_step, 60);
                    }
                    break 'cases1;
                }
                60 => {
                    {
                        let place = screen + field::GameOver_rightAlpha;
                        self.put_i32(place, self.i32(place) + 3);
                    };
                    {
                        let place = screen + field::GameOver_leftAlpha;
                        self.put_i32(place, self.i32(place) + 3);
                    };
                    if (pressed & (self.u32(data::confirmButton) | 8)) != 0 {
                        self.put_i32(screen + field::GameOver_rightAlpha, 255);
                        self.put_i32(screen + field::GameOver_leftAlpha, 255);
                        self.put_i32(screen + field::GameOver_showButtons, 1);
                        self.put_i32(screen + field::GameOver_step, 100);
                    }
                    if {
                        let place = screen + field::GameOver_revealTime;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_add(1));
                        prior_value
                    } > 180
                    {
                        self.put_i32(screen + field::GameOver_showButtons, 1);
                        self.put_i32(screen + field::GameOver_step, 100);
                    }
                    break 'cases1;
                }
                100 => {
                    if (pressed & 8) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32(screen + field::GameOver_step, 200);
                        {
                            let place = data::stageExitFlags;
                            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
                        };
                        self.put_u16(data::stageState, 6);
                        {
                            let place = data::stageExitFlags;
                            self.put_u32(place, self.u32(place) | 32);
                        };
                    }
                    if (pressed & self.u32(data::cancelButton)) != 0 {
                        self.playSound(22, 4095, 4095);
                        self.put_i32(screen + field::GameOver_step, 200);
                        {
                            let place = data::stageExitFlags;
                            self.put_u32(place, self.u32(place) & ((!0x772f4) as u32));
                        };
                        self.put_u16(data::stageState, 1);
                        {
                            let place = data::stageExitFlags;
                            self.put_u32(place, self.u32(place) | 512);
                        };
                    }
                    break 'cases1;
                }
                200 => {
                    self.requestFade(5, 0x40000000);
                    if !((self.u32(data::missionRules) & 32) != 0) {
                        self.stopEffectsById(113);
                    }
                    self.stopMusic(1);
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                201 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    if !((self.u32(data::missionRules) & 32) != 0) {
                        self.freeTexture(282);
                        self.freeTexture(283);
                    }
                    self.setMissionControl(1);
                    self.endTask(task);
                    self.put_i32(data::gameOver, 0);
                    break 'cases1;
                }
                300 => {
                    self.requestFade(5, 0x40000000);
                    if (self.u32(data::missionRules) & 4) != 0 {
                        self.setPlayerControl(0, self.i32(data::localPlayerSlot) as u32);
                    } else {
                        self.setMissionControl(0);
                    }
                    self.stopMusic(1);
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                301 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    self.recordRetry(self.i32(data::localPlayerSlot));
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    if (self.u32(data::missionRules) & 32) != 0 {
                        self.put_u16(data::stageState, 14);
                    } else {
                        self.put_u16(data::stageState, 13);
                    }
                    player = self.i32(data::players + self.i32(data::localPlayerSlot) * 4);
                    if self.actorDeathState(player) != 1 {
                        self.resetPlayerAt(
                            player,
                            (player + 80) + field::Actor_collisionCenter,
                            self.f32((player + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                    }
                    if ((((type_ as i32) == 3) || ((type_ as i32) == 4)) || ((type_ as i32) == 10))
                        || ((type_ as i32) == 11)
                    {
                        self.resetDefeatedTarget();
                    }
                    self.put_i32(screen + field::GameOver_display, 2);
                    self.stopEffectsById(113);
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    choice1 = 302;
                    continue 'cases1;
                }
                302 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    self.startMusic(self.i32(data::resumeByMap + (map as i32) * 4), 0);
                    self.freeTexture(282);
                    self.freeTexture(283);
                    self.put_i32(
                        screen + field::GameOver_step,
                        self.i32(screen + field::GameOver_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                303 => {
                    self.setMissionControl(1);
                    self.put_u32(data::stageExitFlags, 0);
                    self.put_i32(screen + field::GameOver_step, 0);
                    return;
                }
                _ => {}
            }
            break;
        }
        if self.i32(screen + field::GameOver_display) == 0 {
            self.drawGameOver(screen);
        } else if self.i32(screen + field::GameOver_display) == 1 {
            self.drawRetryPrompt(screen);
        }
    }
    pub(crate) fn drawGameOver(&self, screen: i32) {
        let mut right: i32 = 0;
        let mut left: i32 = 0;
        let mut vertices: i32 = 0;
        let mut rightColor: u32 = 0;
        let mut leftColor: u32 = 0;
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.put_i32(
            screen + field::GameOver_backgroundAlpha,
            if (self.i32(screen + field::GameOver_backgroundAlpha) + 32) < 0 {
                0
            } else if (self.i32(screen + field::GameOver_backgroundAlpha) + 32) > 128 {
                128
            } else {
                self.i32(screen + field::GameOver_backgroundAlpha) + 32
            },
        );
        self.drawRectangle(
            0,
            0,
            0,
            480,
            272,
            self.i32(screen + field::GameOver_backgroundAlpha)
                .wrapping_shl(24) as u32,
        );
        self.drawSpriteList(data::gameOverArt, 0, 1, 0);
        if self.i32(screen + field::GameOver_showButtons) != 0 {
            self.drawSpriteList(data::gameOverArt, 1, 5, 0);
        }
        self.setBlendMode(2);
        self.bindTexture(283);
        right = if self.i32(screen + field::GameOver_rightAlpha) < 0 {
            0
        } else if self.i32(screen + field::GameOver_rightAlpha) > 255 {
            255
        } else {
            self.i32(screen + field::GameOver_rightAlpha)
        };
        left = if self.i32(screen + field::GameOver_leftAlpha) < 0 {
            0
        } else if self.i32(screen + field::GameOver_leftAlpha) > 255 {
            255
        } else {
            self.i32(screen + field::GameOver_leftAlpha)
        };
        vertices = self.spriteVertices();
        self.sceGuShadeModel(1);
        rightColor = ((right as i32).wrapping_shl(24) | 0xffffff) as u32;
        leftColor = ((left as i32).wrapping_shl(24) | 0xffffff) as u32;
        self.setSpriteVertex(
            {
                let prior_value = vertices;
                vertices = prior_value.wrapping_add(16);
                prior_value
            },
            0,
            0,
            leftColor,
            112,
            0,
            0,
        );
        self.setSpriteVertex(
            {
                let prior_value = vertices;
                vertices = prior_value.wrapping_add(16);
                prior_value
            },
            208,
            0,
            rightColor,
            320,
            0,
            0,
        );
        self.setSpriteVertex(
            {
                let prior_value = vertices;
                vertices = prior_value.wrapping_add(16);
                prior_value
            },
            0,
            224,
            leftColor,
            112,
            224,
            0,
        );
        self.setSpriteVertex(
            {
                let prior_value = vertices;
                vertices = prior_value.wrapping_add(16);
                prior_value
            },
            208,
            224,
            rightColor,
            320,
            224,
            0,
        );
        self.drawSpriteQuad();
        self.sceGuShadeModel(0);
    }
    pub(crate) fn drawRetryPrompt(&self, screen: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSpriteList(data::retryArt, 0, 5, 0);
    }
    pub(crate) fn cleanupGameOver(&self, task: i32) -> i32 {
        self.stopEffectsById(113);
        self.endTask(task);
        self.put_i32(data::gameOver, 0);
        1
    }
    pub(crate) fn stopGameOver(&self) {
        if self.i32(data::gameOver) != 0 {
            self.stopEffectsById(113);
            self.endTask(self.i32(data::gameOver) + field::GameOver_task);
        }
        self.put_i32(data::gameOver, 0);
    }
}
