use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn requestRestart(&self) {
        self.put_i32(data::restarting, 1);
    }
    pub(crate) fn startMissionGame(&self, nextScreen: i32) {
        let mut game: i32 = 0;
        if (self.u32(data::missionRules) & 1) != 0 {
            game = self.createTask(
                data::updateMissionGame,
                -32756,
                228,
                1,
                2,
                data::storyName,
                data::cleanupMissionGame,
                data::cleanupMissionGame,
                0,
            );
        } else if (self.u32(data::missionRules) & 2) != 0 {
            game = self.createTask(
                data::updateMissionGame,
                -32756,
                228,
                1,
                2,
                data::assignmentName,
                data::cleanupMissionGame,
                data::cleanupMissionGame,
                0,
            );
        } else if (self.u32(data::missionRules) & 4) != 0 {
            game = self.createTask(
                data::updateNetworkGame,
                -32756,
                228,
                1,
                2,
                data::networkGameName,
                data::cleanupMissionGame,
                data::cleanupMissionGame,
                0,
            );
        } else if (self.u32(data::missionRules) & 16) != 0 {
            game = self.createTask(
                data::updateChallengeGame,
                -32756,
                228,
                1,
                2,
                data::challengeName,
                data::cleanupMissionGame,
                data::cleanupMissionGame,
                0,
            );
        } else if (self.u32(data::missionRules) & 32) != 0 {
            game = self.createTask(
                data::updateCustomGame,
                -32756,
                228,
                1,
                2,
                data::customGameName,
                0,
                0,
                0,
            );
        }
        self.put_i16(
            game + field::MissionGame_step,
            self.put_i16(game + field::MissionGame_previousStep, 4),
        );
        if (self.u32(data::missionRules) & 1) != 0 {
            if self.i32(data::restarting) != 0 {
                self.put_i16(
                    game + field::MissionGame_step,
                    self.put_i16(game + field::MissionGame_previousStep, 4),
                );
            } else {
                self.put_i16(
                    game + field::MissionGame_step,
                    self.put_i16(game + field::MissionGame_previousStep, 0),
                );
            }
        } else if (self.u32(data::missionRules) & 2) != 0 {
            self.put_i16(
                game + field::MissionGame_step,
                self.put_i16(game + field::MissionGame_previousStep, 4),
            );
        }
        self.put_i32(data::restarting, 0);
        self.put_i16(
            game + field::MissionGame_substep,
            self.put_i16(game + field::MissionGame_previousSubstep, 0),
        );
        self.put_i32(game + field::MissionGame_nextScreen, nextScreen);
        self.put_i8(
            (game + field::MissionGame_flags) + 0,
            self.put_i8(
                (game + field::MissionGame_flags) + 1,
                self.put_i8(
                    (game + field::MissionGame_flags) + 2,
                    self.put_i8((game + field::MissionGame_flags) + 3, 0),
                ),
            ),
        );
        self.put_i8(game + field::MissionGame_status, 0);
        self.memset(game + field::MissionGame_players, 0, 16);
        self.put_i16(game + field::MissionGame_timer, 0);
        self.put_i16(game + field::MissionGame_reserved66, 0);
        self.memset(game + field::MissionGame_loadedModels, 0, 83);
        self.put_i16(game + field::MissionGame_networkExit, -1);
    }
    pub(crate) fn storyMovie(&self, ending: i32) -> i32 {
        let mission: i32 = self.i8(data::currentStage + field::MissionStage_storyMission) as i32;
        if !((self.u32(data::missionRules) & 1) != 0) {
            return 0;
        }
        if !(ending != 0) {
            match mission {
                0 => {
                    return 2;
                }
                8 => {
                    return 4;
                }
                16 => {
                    return 6;
                }
                24 => {
                    return 8;
                }
                32 => {
                    return 10;
                }
                _ => {}
            }
        } else if (self.u32(data::stageExitFlags) & 0x772f4) == 4 {
            match mission {
                7 => {
                    return 3;
                }
                15 => {
                    return 5;
                }
                23 => {
                    return 7;
                }
                31 => {
                    return 9;
                }
                39 => {
                    return 11;
                }
                _ => {}
            }
        }
        0
    }
    pub(crate) fn cleanupMissionGame(&self, task: i32) -> i32 {
        let mut slot: u32 = 0;
        let mut i: i32 = 0;
        let game: i32 = task;
        self.closePauseMenu();
        {
            let place = data::stageExitFlags;
            self.put_u32(place, self.u32(place) | 1);
        };
        slot = 0;
        'cycle1: while slot < self.u32(data::playerCount) {
            if ((self.u32(data::missionRules) & 1) != 0)
                || ((self.u32(data::missionRules) & 2) != 0)
            {
                if (self.u32(data::stageExitFlags) & 0x772f4) != 64 {
                    self.restoreSelectedItems(
                        self.getPlayerCharacter(slot as i32),
                        data::selectedItems + (slot as i32) * 18,
                    );
                }
            }
            self.clearAilments(self.i32(
                ((game + field::MissionGame_players) + (slot as i32) * 8)
                    + field::MissionPlayer_actor,
            ));
            self.queuePlayerRemoval(self.i32(
                ((game + field::MissionGame_players) + (slot as i32) * 8)
                    + field::MissionPlayer_actor,
            ));
            slot = slot.wrapping_add(1);
        }
        self.selectExitScreen(self.i32(game + field::MissionGame_nextScreen));
        self.releaseMissionSounds();
        self.stopFootprints();
        self.stopItems();
        self.stopEnemyManager();
        self.releaseTerrain();
        self.releaseMapDrawing();
        if (self.u32(data::stageExitFlags) & 0x772f4) != 64 {
            self.freeMapAssets();
        }
        i = 0;
        'cycle2: while i < 83 {
            if self.u8((game + field::MissionGame_loadedModels) + i) != 0 {
                self.releaseModelResource(i);
            }
            i = i.wrapping_add(1);
        }
        self.stopGameOver();
        self.requestFade(5, 0x40000000);
        self.endTask(game + field::MissionGame_task);
        1
    }
    pub(crate) fn selectExitScreen(&self, nextScreen: i32) {
        if (self.u32(data::stageExitFlags) & 0x772f4) == 4 {
            self.put_u16(data::stageState, 18);
            self.put_i32(nextScreen, 15);
        } else if (self.u32(data::stageExitFlags) & 512) != 0 {
            self.put_u16(data::stageState, 1);
            self.put_i32(nextScreen, 1);
        } else if (self.u32(data::stageExitFlags) & 0x772f4) == 16 {
            self.put_u16(data::stageState, 7);
            self.put_i32(nextScreen, 9);
        } else if (self.u32(data::stageExitFlags) & 0x772f4) == 32 {
            self.put_u16(data::stageState, 6);
            self.put_i32(nextScreen, 10);
        } else if (self.u32(data::stageExitFlags) & 0x772f4) == 64 {
            self.put_i32(nextScreen, 3);
        } else if (self.u32(data::stageExitFlags) & 2) != 0 {
            self.put_u16(data::stageState, 1);
            self.put_i32(nextScreen, 2);
        } else if (self.u32(data::stageExitFlags) & 0x20000) != 0 {
            self.put_u16(data::stageState, 1);
            self.put_i32(nextScreen, 12);
        } else if (self.u32(data::stageExitFlags) & 0x40000) != 0 {
            self.put_u16(data::stageState, 1);
            self.put_i32(nextScreen, 13);
        } else if (self.u32(data::stageExitFlags) & 0x772f4) != 0 {
            {
                let place = data::missionRules;
                self.put_u32(place, self.u32(place) | 8);
            };
        }
    }
}
