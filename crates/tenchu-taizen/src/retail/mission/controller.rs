use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startMissionController(&self) {
        self.put_i32(
            data::controller,
            self.createTask(
                data::updateMissionController,
                150,
                76,
                1,
                2,
                data::controllerName,
                data::cleanupMissionController,
                data::cleanupMissionController,
                0,
            ),
        );
    }
    pub(crate) fn updateMissionController(&self, task: i32) {
        let mut i: u32 = 0;
        let state: i32 = task;
        let type_: i8 = self.i8(data::currentStage + field::MissionStage_missionType);
        let map: i8 = self.i8(data::currentStage + field::MissionStage_mapMode);
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let useScenes: u32 = self.u32(data::missionRules) & ((1 | 8) as u32);
        let scenes: i32 = data::currentStage + field::MissionStage_scenes;
        if self.checkMissionFailure(state, type_ as i32) != 0 {
            if (mode as i32) == 0 {
                {
                    let place = data::stageExitFlags;
                    self.put_u32(place, self.u32(place) | 8);
                };
                return;
            } else if (mode as i32) == 1 {
                if ((self.u32(data::missionRules) & 32) != 0)
                    && (self.missionResult(self.i32(data::localPlayerSlot)) == 2)
                {
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 8);
                    };
                }
                if (self.resolveMissionDraw() != 0)
                    && (self.i32(state + field::MissionController_step) < 12)
                {
                    self.put_i32(state + field::MissionController_step, 12);
                }
            } else if ((mode as i32) == 2) && (self.i32(state + field::MissionController_step) < 12)
            {
                i = 0;
                'cycle1: while i < self.u32(data::playerCount) {
                    self.setPlayerControl(0, i);
                    self.setMissionResult(i as i32, 2);
                    i = i.wrapping_add(1);
                }
                self.put_i32(state + field::MissionController_step, 12);
            }
        }
        if (((mode as i32) == 1) && (self.resolveMissionDraw() != 0))
            && (self.i32(state + field::MissionController_step) < 12)
        {
            self.put_i32(state + field::MissionController_step, 12);
        }
        match self.i32(state + field::MissionController_step) {
            0 => {
                self.put_i32(state + field::MissionController_step, 1);
            }
            1 => {
                if !((self.u32(data::missionRules) & ((2 | 4) as u32)) != 0) {
                    self.stopAllVoices();
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i32(
                        state + field::MissionController_step,
                        self.i32(state + field::MissionController_step)
                            .wrapping_add(1),
                    );
                } else {
                    self.put_i32(state + field::MissionController_transition, 2);
                    self.put_i32(state + field::MissionController_step, 3);
                }
            }
            2 => {
                if self.fadeFinished() != 0 {
                    if !(self.i8((scenes + field::MissionScenes_skip) + 0) != 0) && (useScenes != 0)
                    {
                        self.put_i32(state + field::MissionController_transition, 0);
                        self.startCutscene(0, state + field::MissionController_transition);
                        {
                            let place = data::sceneFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                        };
                        self.stopMusic(1);
                    } else {
                        self.put_i32(state + field::MissionController_transition, 2);
                    }
                    self.put_i32(
                        state + field::MissionController_step,
                        self.i32(state + field::MissionController_step)
                            .wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.i32(state + field::MissionController_transition) == 2 {
                    self.requestFade(15, 0x20000000);
                    {
                        let place = data::sceneFlags;
                        self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
                    };
                    if !((self.u32(data::missionRules) & 4) != 0) {
                        self.setMissionControl(1);
                    }
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    if (self.u32(data::missionRules) & 32) != 0 {
                        self.put_u16(data::stageState, 14);
                    } else if !((self.u32(data::missionRules) & 4) != 0) {
                        self.put_u16(data::stageState, 13);
                    }
                    self.put_i32(state + field::MissionController_step, 4);
                    self.stopMusic(1);
                    self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                }
            }
            4 => match type_ as i32 {
                0 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if (mode as i32) == 0 {
                        if self.missionTargetTriggered() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winByDetection() != 0 {
                            self.put_i32(state + field::MissionController_step, 5);
                        }
                    } else if ((mode as i32) == 2) && (self.teamDetectionCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                1 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if (mode as i32) == 0 {
                        if self.finishPlayerDefeat() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winByFinalHit() != 0 {
                            self.put_i32(state + field::MissionController_step, 5);
                        }
                    } else if ((mode as i32) == 2) && (self.teamPlayerDefeatCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                2 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if (mode as i32) == 0 {
                        if self.allEnemiesDefeated() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winBySurvival() != 0 {
                            self.put_i32(state + field::MissionController_step, 5);
                        }
                    } else if ((mode as i32) == 2) && (self.teamEnemyDefeatCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                3 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.targetsInRange() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                4 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.escortReady() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                5 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.deliverItemToTarget() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                6 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if (mode as i32) == 0 {
                        if self.collectedThreeItems() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winByCollection() != 0 {
                            self.put_i32(state + field::MissionController_step, 5);
                        }
                    } else if ((mode as i32) == 2) && (self.teamCollectionCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                7 => {
                    if self.missionTargetReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.finishTargetDefeat() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                8 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    } else if self.missionFlagReached() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                9 => {
                    if self.meetPlayerAtFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                }
                10 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.escortInRangeAtFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                11 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.secondEscortReady() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                12 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.deliverItemToFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                13 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                    if self.dismissEscortAtFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                14 => {
                    if self.escortAtSecondFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                }
                15 => {
                    if self.replaceDefeatedTarget() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                }
                16 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    } else if self.reachedFlagAfterDefeat() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                17 => {
                    if self.meetPlayerAtFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    }
                }
                18 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    } else if self.missionFlagReached() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                19 => {
                    if self.missionPlayerReaction() != 0 {
                        self.put_i32(state + field::MissionController_step, 6);
                    } else if self.missionFlagReached() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                _ => {}
            },
            5 => {}
            6 => {
                if !((self.u32(data::missionRules) & 4) != 0) {
                    self.stopAllVoices();
                    self.setMissionControl(0);
                    self.requestFade(30, 0x40000000);
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i32(
                        state + field::MissionController_step,
                        self.i32(state + field::MissionController_step)
                            .wrapping_add(1),
                    );
                } else {
                    self.stopMusic(1);
                    self.startMusic(data::battleTrack, 0);
                    self.put_i32(state + field::MissionController_step, 11);
                }
            }
            7 => {
                if self.fadeFinished() != 0 {
                    if !(self.i8((scenes + field::MissionScenes_skip) + 1) != 0) && (useScenes != 0)
                    {
                        self.put_i32(state + field::MissionController_transition, 0);
                        self.startCutscene(1, state + field::MissionController_transition);
                        {
                            let place = data::sceneFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                        };
                        self.stopMusic(1);
                    } else {
                        self.put_i32(state + field::MissionController_transition, 2);
                    }
                    self.put_i32(
                        state + field::MissionController_step,
                        self.i32(state + field::MissionController_step)
                            .wrapping_add(1),
                    );
                }
            }
            8 => {
                if self.i32(state + field::MissionController_transition) == 2 {
                    self.requestFade(15, 0x20000000);
                    {
                        let place = data::sceneFlags;
                        self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
                    };
                    self.setMissionControl(1);
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i32(state + field::MissionController_step, 11);
                    self.stopMusic(1);
                    self.startMusic(data::battleTrack, 0);
                }
            }
            11 => {
                match type_ as i32 {
                    0 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 11 | 12 | 13 | 16 | 18 | 19 => {}
                    7 => {
                        self.swapMissionActors();
                    }
                    9 => {
                        self.markMissionPlayer();
                    }
                    14 => {
                        self.replaceMissionTarget();
                    }
                    15 => {
                        self.markMissionPlayer();
                    }
                    17 => {
                        self.markMissionPlayer();
                    }
                    _ => {}
                }
                self.put_i32(state + field::MissionController_step, 9);
            }
            9 => match type_ as i32 {
                0 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if (mode as i32) == 0 {
                        if self.missionTargetTriggered() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winByDetection() != 0 {
                            self.put_i32(state + field::MissionController_step, 10);
                        }
                    } else if ((mode as i32) == 2) && (self.teamDetectionCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                1 => {
                    if (mode as i32) == 0 {
                        if self.finishPlayerDefeat() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winByFinalHit() != 0 {
                            self.put_i32(state + field::MissionController_step, 10);
                        }
                    } else if ((mode as i32) == 2) && (self.teamPlayerDefeatCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                2 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if (mode as i32) == 0 {
                        if self.allEnemiesDefeated() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winBySurvival() != 0 {
                            self.put_i32(state + field::MissionController_step, 10);
                        }
                    } else if ((mode as i32) == 2) && (self.teamEnemyDefeatCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                3 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.targetsInRange() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                4 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.escortReady() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                5 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.deliverItemToTarget() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                6 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if (mode as i32) == 0 {
                        if self.collectedThreeItems() != 0 {
                            self.put_i32(state + field::MissionController_step, 12);
                        }
                    } else if (mode as i32) == 1 {
                        if self.winByCollection() != 0 {
                            self.put_i32(state + field::MissionController_step, 10);
                        }
                    } else if ((mode as i32) == 2) && (self.teamCollectionCheck() != 0) {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                7 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.finishTargetDefeat() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                8 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.missionFlagReached() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                9 => {
                    if self.finishPlayerDefeat() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                10 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.escortInRangeAtFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                11 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.secondEscortReady() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                12 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.deliverItemToFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                13 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.dismissEscortAtFlag() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                14 => {
                    if self.finishPlayerDefeat() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                15 => {
                    if self.finishSpawnedPlayerDefeat() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                16 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.reachedFlagAfterDefeat() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                17 => {
                    if self.missionPlayerWeakened() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                18 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.missionFlagReached() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                19 => {
                    if (self.missionPlayerDefeated() != 0)
                        && !(self.i32(state + field::MissionController_musicChanged) != 0)
                    {
                        self.stopMusic(1);
                        self.startMusic(self.i32(data::mapTracks + (map as i32) * 4), 0);
                        self.put_i32(state + field::MissionController_musicChanged, 1);
                    }
                    if self.missionFlagReached() != 0 {
                        self.put_i32(state + field::MissionController_step, 12);
                    }
                }
                _ => {}
            },
            10 => {}
            12 => {
                self.stopMissionClock();
                self.clearPlayerAilments(type_ as i32);
                {
                    let place = data::combatFlags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.setMissionControl(0);
                self.requestFade(30, 0x40000000);
                if !((self.u32(data::missionRules) & 4) != 0) {
                    self.stopAllVoices();
                    self.put_i32(
                        state + field::MissionController_step,
                        self.i32(state + field::MissionController_step)
                            .wrapping_add(1),
                    );
                } else {
                    self.put_i32(state + field::MissionController_transition, 2);
                    self.put_i32(state + field::MissionController_step, 14);
                }
            }
            13 => {
                if self.fadeFinished() != 0 {
                    if !(self.i8((scenes + field::MissionScenes_skip) + 2) != 0) && (useScenes != 0)
                    {
                        self.put_i32(state + field::MissionController_transition, 0);
                        self.startCutscene(2, state + field::MissionController_transition);
                        {
                            let place = data::sceneFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                        };
                        self.stopMusic(1);
                    } else {
                        self.put_i32(state + field::MissionController_transition, 2);
                    }
                    self.put_i32(
                        state + field::MissionController_step,
                        self.i32(state + field::MissionController_step)
                            .wrapping_add(1),
                    );
                }
            }
            14 => {
                if self.i32(state + field::MissionController_transition) == 2 {
                    {
                        let place = data::sceneFlags;
                        self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
                    };
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 4);
                    };
                    self.put_i32(state + field::MissionController_step, 1000);
                    self.stopMusic(1);
                }
            }
            1000 => {
                self.endTask(task);
            }
            _ => {}
        }
        return;
    }
    pub(crate) fn checkMissionFailure(&self, state: i32, type_: i32) -> i32 {
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let timed: i32 = self.i8(data::currentStage + field::MissionStage_timedMission) as i32;
        let mut failures: i32 = 0;
        let mask: i32 = self.loseByDefeat();
        if mask != 0 {
            if (mode as i32) == 0 {
                failures = failures.wrapping_add(1);
            } else if (mode as i32) == 1 {
                if (mask & (self.i32(data::localPlayerSlot) + 1)) != 0 {
                    failures = failures.wrapping_add(1);
                }
            } else if (mode as i32) == 2 {
                failures = failures.wrapping_add(1);
            }
        }
        if timed != 0 {
            if (self.u32(data::missionRules) & 4) != 0 {
                if self.frameLimitReached() != 0 {
                    failures = failures.wrapping_add(1);
                }
            } else if self.missionTimeExpired() != 0 {
                failures = failures.wrapping_add(1);
            }
        }
        if (self.i8(data::currentStage + field::MissionStage_avoidDetection) != 0)
            && (self.loseByDetection() != 0)
        {
            failures = failures.wrapping_add(1);
        }
        if ((mode as i32) == 1) && (self.loseToWinner() != 0) {
            failures = failures.wrapping_add(1);
        }
        match type_ {
            0 | 1 | 2 | 5 | 6 | 7 | 8 | 9 | 12 | 15 | 16 | 17 => {}
            3 => {
                if self.loseByTargetDefeat() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            4 => {
                if self.loseByTargetDefeat() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            10 => {
                if self.loseByTargetDefeat() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            11 => {
                if self.loseByTargetDefeat() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            13 => {
                if self.primaryTargetHarmed() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            14 => {
                if self.primaryTargetHarmed() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            18 => {
                if self.protectedActorDefeated() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            19 => {
                if self.secondaryTargetHarmed() != 0 {
                    failures = failures.wrapping_add(1);
                }
            }
            _ => {}
        }
        (failures != 0) as i32
    }
    pub(crate) fn cleanupMissionController(&self, task: i32) -> i32 {
        self.endTask(task);
        self.put_i32(data::controller, 0);
        1
    }
    pub(crate) fn stopMissionController(&self) {
        if self.i32(data::controller) != 0 {
            self.endTask(self.i32(data::controller) + field::MissionController_task);
        }
        self.put_i32(data::controller, 0);
    }
}
