use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateChallengeGame(&self, task: i32) {
        let locals = self.locals(32);
        let mut game: i32 = 0;
        let positions = locals.at(0);
        let mut count: i32 = 0;
        let mut enemies: i32 = 0;
        let mut slot: u32 = 0;
        let mut i: i32 = 0;
        game = task;
        let mut choice1 = self.i16(game + field::MissionGame_step) as i32;
        'cases1: loop {
            match choice1 {
                4 => {
                    self.setControlMode(1);
                    self.put_i32(data::pauseEnabled, 1);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i16(
                        data::difficulty,
                        self.i8(data::profileData + field::SaveProfile_difficulty) as i16,
                    );
                    self.put_u32(data::stageExitFlags, 0);
                    self.put_u16(data::stageState, 12);
                    self.clearMissionSpawns();
                    self.resetTextureCache();
                    self.startDebugConfig();
                    self.startGameOver();
                    self.resetPlayerHud();
                    self.resetEffects();
                    self.initStageMap(
                        1,
                        0,
                        self.i8(data::currentStage + field::MissionStage_mapMode) as i32,
                        2400.0f32,
                    );
                    self.put_i16(game + field::MissionGame_step, 7);
                    break 'cases1;
                }
                7 => {
                    self.resetStageMap();
                    enemies = self.readEnemySpawns();
                    count = self.readPlayerSpawns(game + field::MissionGame_players, positions);
                    self.setupChallenge(
                        self.i8(data::currentStage + field::MissionStage_storyMission) as i32,
                        self.i8(data::currentStage + field::MissionStage_missionType) as i32,
                        data::missionSpawns,
                        self.appendMissionSpawns(enemies),
                    );
                    self.markMissionModels(
                        game + field::MissionGame_players,
                        game + field::MissionGame_loadedModels,
                        enemies,
                        count,
                    );
                    self.setLocalPlayerSlot(0);
                    self.setPlayerCount(count as u32);
                    self.setPlayerOptions(
                        self.i32(data::localPlayerSlot),
                        data::profileData + field::SaveProfile_options,
                    );
                    self.clearEnemySpawns();
                    if enemies != 0 {
                        self.setEnemySpawns(data::missionSpawns, enemies);
                    }
                    self.startHitManager();
                    self.setPlayerSpawns(positions);
                    self.put_i16(game + field::MissionGame_step, 8);
                    self.put_i8(game + field::MissionGame_model, 0);
                    'cycle2: while (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        if self.u8((game + field::MissionGame_loadedModels)
                            + (self.i8(game + field::MissionGame_model) as i32) * 1)
                            != 0
                        {
                            break 'cycle2;
                        }
                        self.put_i8(
                            game + field::MissionGame_model,
                            self.i8(game + field::MissionGame_model).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                8 => {
                    if !(self.requestModelResource(self.i8(game + field::MissionGame_model) as i32)
                        != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 9);
                    choice1 = 9;
                    continue 'cases1;
                }
                9 => {
                    if !(self.modelAvailable(self.i8(game + field::MissionGame_model) as i32) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 10);
                    choice1 = 10;
                    continue 'cases1;
                }
                10 => {
                    if (self.u8((game + field::MissionGame_loadedModels)
                        + (self.i8(game + field::MissionGame_model) as i32) * 1)
                        as i32)
                        == 3
                    {
                        self.loadBankPair(
                            game + field::MissionGame_status,
                            self.i8(game + field::MissionGame_model) as i32,
                        );
                    } else {
                        self.loadSingleBank(
                            game + field::MissionGame_status,
                            self.i8(game + field::MissionGame_model) as i32,
                        );
                    }
                    self.put_i16(game + field::MissionGame_step, 11);
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if (self.i8(game + field::MissionGame_status) as i32) < 0 {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 12);
                    choice1 = 12;
                    continue 'cases1;
                }
                12 => {
                    self.put_i8(
                        game + field::MissionGame_model,
                        self.i8(game + field::MissionGame_model).wrapping_add(1),
                    );
                    'cycle3: while (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        if self.u8((game + field::MissionGame_loadedModels)
                            + (self.i8(game + field::MissionGame_model) as i32) * 1)
                            != 0
                        {
                            break 'cycle3;
                        }
                        self.put_i8(
                            game + field::MissionGame_model,
                            self.i8(game + field::MissionGame_model).wrapping_add(1),
                        );
                    }
                    if (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        self.put_i16(game + field::MissionGame_step, 8);
                    } else {
                        self.put_i16(game + field::MissionGame_step, 13);
                    }
                    break 'cases1;
                }
                13 => {
                    slot = 0;
                    'cycle4: while slot < self.u32(data::playerCount) {
                        if slot == 0 {
                            self.initPlayerInput(slot as i32, 0);
                        } else {
                            self.initPlayerInput(slot as i32, 13);
                        }
                        self.put_i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                            self.createPlayer(
                                self.i16(
                                    ((game + field::MissionGame_players) + (slot as i32) * 8)
                                        + field::MissionPlayer_character,
                                ),
                                slot as i16,
                            ),
                        );
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i32(
                        data::primaryPlayer,
                        self.i32(
                            ((game + field::MissionGame_players)
                                + self.i32(data::localPlayerSlot) * 8)
                                + field::MissionPlayer_actor,
                        ),
                    );
                    self.put_i16(game + field::MissionGame_step, 20);
                    break 'cases1;
                }
                20 => {
                    self.buildTextureLists();
                    self.setMapDrawing(1);
                    self.put_i16(game + field::MissionGame_step, 21);
                    choice1 = 21;
                    continue 'cases1;
                }
                21 => {
                    self.put_i16(game + field::MissionGame_step, 19);
                    choice1 = 19;
                    continue 'cases1;
                }
                19 => {
                    self.invalidateMapChunks();
                    self.invalidateMapObjects();
                    self.put_i8(game + field::MissionGame_status, 0);
                    self.put_i16(game + field::MissionGame_step, 18);
                    break 'cases1;
                }
                18 => {
                    slot = 0;
                    'cycle5: while slot < self.u32(data::playerCount) {
                        if !(self.playerReady(self.i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                        )) != 0)
                        {
                            return;
                        }
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i16(game + field::MissionGame_step, 22);
                    break 'cases1;
                }
                22 => {
                    self.resetMissionStats();
                    self.spawnEnemies();
                    self.initStageObjects();
                    self.startItems();
                    self.startFootprints();
                    self.resetNearbyItems();
                    self.resetNearbyTargets();
                    self.initDoors();
                    self.startWater();
                    self.startPitfalls();
                    self.startMiniMap(0, 0);
                    slot = 0;
                    'cycle6: while slot < self.u32(data::playerCount) {
                        if !(self.startPlayerControl(self.i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                        )) != 0)
                        {
                            return;
                        }
                        self.startPlayerItems(
                            self.i32(data::players + (slot as i32) * 4),
                            data::selectedItems + (slot as i32) * 18,
                        );
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i16(game + field::MissionGame_step, 23);
                    if self.i32(data::players + self.i32(data::localPlayerSlot) * 4) != 0 {
                        self.setHudPlayer(
                            self.i32(data::players + self.i32(data::localPlayerSlot) * 4),
                        );
                    }
                    choice1 = 23;
                    continue 'cases1;
                }
                23 => {
                    self.put_i8(game + field::MissionGame_status, 0);
                    self.initTerrain(game + field::MissionGame_status);
                    self.put_i16(game + field::MissionGame_step, 24);
                    break 'cases1;
                }
                24 => {
                    if (self.i8(game + field::MissionGame_status) as i32) != 0 {
                        self.put_i16(game + field::MissionGame_step, 27);
                    }
                    break 'cases1;
                }
                27 => {
                    self.startEffects();
                    self.startSkyDome();
                    self.startShadow();
                    self.startWind(0);
                    self.startPlayerHud(0);
                    self.startMissionController();
                    self.startMapEffects();
                    self.put_u32(data::gameFrame, 0);
                    self.put_i32(data::missionTime, 0);
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.setMissionControl(0);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.put_i16(game + field::MissionGame_step, 31);
                    choice1 = 31;
                    continue 'cases1;
                }
                31 => {
                    self.queueMapDrawing(data::mapEntry, 0);
                    if (self.u32(data::stageExitFlags) & 0x772f4) != 0 {
                        self.put_i16(game + field::MissionGame_step, 37);
                    }
                    break 'cases1;
                }
                37 => {
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.finishMissionStats();
                    self.requestFade(5, 0x40000000);
                    self.put_i16(game + field::MissionGame_step, 38);
                    break 'cases1;
                }
                38 => {
                    if self.fadeFinished() != 0 {
                        self.put_i16(game + field::MissionGame_step, 39);
                    }
                    break 'cases1;
                }
                39 => {
                    self.closePauseMenu();
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    slot = 0;
                    'cycle7: while slot < self.u32(data::playerCount) {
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
                    self.releaseMissionSounds();
                    self.stopDebugConfig();
                    self.stopMiniMap();
                    self.stopPitfalls();
                    self.stopWater();
                    self.destroyDoors();
                    self.cleanupSkyDome(0);
                    self.cleanupShadow(0);
                    self.stopWind();
                    self.stopHitManager();
                    self.stopFootprints();
                    self.stopItems();
                    self.stopEnemyManager();
                    self.releaseTerrain();
                    i = 0;
                    'cycle8: while i < 83 {
                        if self.u8((game + field::MissionGame_loadedModels) + i) != 0 {
                            self.releaseModelResource(i);
                        }
                        i = i.wrapping_add(1);
                    }
                    self.releaseMapDrawing();
                    self.freeMapAssets();
                    self.selectExitScreen(self.i32(game + field::MissionGame_nextScreen));
                    self.stopMissionController();
                    self.stopGameOver();
                    self.endTask(task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn updateCustomGame(&self, task: i32) {
        let locals = self.locals(32);
        let mut game: i32 = 0;
        let positions = locals.at(0);
        let mut count: i32 = 0;
        let mut enemies: i32 = 0;
        let mut slot: u32 = 0;
        let mut i: i32 = 0;
        game = task;
        let mut choice1 = self.i16(game + field::MissionGame_step) as i32;
        'cases1: loop {
            match choice1 {
                4 => {
                    self.setControlMode(1);
                    self.put_i32(data::pauseEnabled, 1);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i16(
                        data::difficulty,
                        self.i8(data::profileData + field::SaveProfile_difficulty) as i16,
                    );
                    self.put_u32(data::stageExitFlags, 0);
                    self.put_u16(data::stageState, 12);
                    self.clearMissionSpawns();
                    self.resetTextureCache();
                    self.startDebugConfig();
                    self.startGameOver();
                    self.resetPlayerHud();
                    self.resetEffects();
                    self.put_i16(game + field::MissionGame_step, 7);
                    break 'cases1;
                }
                7 => {
                    self.resetStageMap();
                    enemies = self.readEnemySpawns();
                    count = self.readPlayerSpawns(game + field::MissionGame_players, positions);
                    self.setupChallenge(
                        self.i8(data::currentStage + field::MissionStage_storyMission) as i32,
                        self.i8(data::currentStage + field::MissionStage_missionType) as i32,
                        data::missionSpawns,
                        self.appendMissionSpawns(enemies),
                    );
                    self.markMissionModels(
                        game + field::MissionGame_players,
                        game + field::MissionGame_loadedModels,
                        enemies,
                        count,
                    );
                    self.setLocalPlayerSlot(0);
                    self.setPlayerCount(count as u32);
                    self.setPlayerOptions(
                        self.i32(data::localPlayerSlot),
                        data::profileData + field::SaveProfile_options,
                    );
                    self.clearEnemySpawns();
                    if enemies != 0 {
                        self.setEnemySpawns(data::missionSpawns, enemies);
                    }
                    self.startHitManager();
                    self.setPlayerSpawns(positions);
                    self.put_i16(game + field::MissionGame_step, 8);
                    self.put_i8(game + field::MissionGame_model, 0);
                    'cycle2: while (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        if self.u8((game + field::MissionGame_loadedModels)
                            + (self.i8(game + field::MissionGame_model) as i32) * 1)
                            != 0
                        {
                            break 'cycle2;
                        }
                        self.put_i8(
                            game + field::MissionGame_model,
                            self.i8(game + field::MissionGame_model).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                8 => {
                    if !(self.requestModelResource(self.i8(game + field::MissionGame_model) as i32)
                        != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 9);
                    break 'cases1;
                }
                9 => {
                    if !(self.modelAvailable(self.i8(game + field::MissionGame_model) as i32) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 10);
                    choice1 = 10;
                    continue 'cases1;
                }
                10 => {
                    if (self.u8((game + field::MissionGame_loadedModels)
                        + (self.i8(game + field::MissionGame_model) as i32) * 1)
                        as i32)
                        == 3
                    {
                        self.loadBankPair(
                            game + field::MissionGame_status,
                            self.i8(game + field::MissionGame_model) as i32,
                        );
                    } else {
                        self.loadSingleBank(
                            game + field::MissionGame_status,
                            self.i8(game + field::MissionGame_model) as i32,
                        );
                    }
                    self.put_i16(game + field::MissionGame_step, 11);
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if (self.i8(game + field::MissionGame_status) as i32) < 0 {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 12);
                    choice1 = 12;
                    continue 'cases1;
                }
                12 => {
                    self.put_i8(
                        game + field::MissionGame_model,
                        self.i8(game + field::MissionGame_model).wrapping_add(1),
                    );
                    'cycle3: while (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        if self.u8((game + field::MissionGame_loadedModels)
                            + (self.i8(game + field::MissionGame_model) as i32) * 1)
                            != 0
                        {
                            break 'cycle3;
                        }
                        self.put_i8(
                            game + field::MissionGame_model,
                            self.i8(game + field::MissionGame_model).wrapping_add(1),
                        );
                    }
                    if (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        self.put_i16(game + field::MissionGame_step, 8);
                    } else {
                        self.put_i16(game + field::MissionGame_step, 13);
                    }
                    break 'cases1;
                }
                13 => {
                    slot = 0;
                    'cycle4: while slot < self.u32(data::playerCount) {
                        if slot == 0 {
                            self.initPlayerInput(slot as i32, 0);
                        } else {
                            self.initPlayerInput(slot as i32, 13);
                        }
                        self.put_i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                            self.createPlayer(
                                self.i16(
                                    ((game + field::MissionGame_players) + (slot as i32) * 8)
                                        + field::MissionPlayer_character,
                                ),
                                slot as i16,
                            ),
                        );
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i32(
                        data::primaryPlayer,
                        self.i32(
                            ((game + field::MissionGame_players)
                                + self.i32(data::localPlayerSlot) * 8)
                                + field::MissionPlayer_actor,
                        ),
                    );
                    self.put_i16(game + field::MissionGame_step, 20);
                    break 'cases1;
                }
                20 => {
                    self.put_i16(game + field::MissionGame_step, 21);
                    choice1 = 21;
                    continue 'cases1;
                }
                21 => {
                    self.put_i16(game + field::MissionGame_step, 19);
                    choice1 = 19;
                    continue 'cases1;
                }
                19 => {
                    self.buildMapLists();
                    self.put_i16(game + field::MissionGame_step, 18);
                    break 'cases1;
                }
                18 => {
                    slot = 0;
                    'cycle5: while slot < self.u32(data::playerCount) {
                        if !(self.playerReady(self.i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                        )) != 0)
                        {
                            return;
                        }
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i16(game + field::MissionGame_step, 22);
                    break 'cases1;
                }
                22 => {
                    self.resetMissionStats();
                    self.spawnEnemies();
                    self.initStageObjects();
                    self.startItems();
                    self.startFootprints();
                    self.resetNearbyItems();
                    self.resetNearbyTargets();
                    self.startMiniMap(0, 0);
                    slot = 0;
                    'cycle6: while slot < self.u32(data::playerCount) {
                        if !(self.startPlayerControl(self.i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                        )) != 0)
                        {
                            return;
                        }
                        self.startPlayerItems(
                            self.i32(data::players + (slot as i32) * 4),
                            data::customItems,
                        );
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i16(game + field::MissionGame_step, 23);
                    if self.i32(data::players + self.i32(data::localPlayerSlot) * 4) != 0 {
                        self.setHudPlayer(
                            self.i32(data::players + self.i32(data::localPlayerSlot) * 4),
                        );
                    }
                    choice1 = 23;
                    continue 'cases1;
                }
                23 => {
                    self.put_i8(game + field::MissionGame_status, 0);
                    self.initTerrain(game + field::MissionGame_status);
                    self.put_i16(game + field::MissionGame_step, 24);
                    break 'cases1;
                }
                24 => {
                    if (self.i8(game + field::MissionGame_status) as i32) != 0 {
                        self.put_i16(game + field::MissionGame_step, 27);
                    }
                    break 'cases1;
                }
                27 => {
                    self.startEffects();
                    self.startSkyDome();
                    self.startShadow();
                    self.startWind(0);
                    self.startPlayerHud(0);
                    self.startMissionController();
                    self.startMapEffects();
                    self.put_u32(data::gameFrame, 0);
                    self.put_i32(data::missionTime, 0);
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.setMissionControl(0);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.put_i16(game + field::MissionGame_step, 31);
                    choice1 = 31;
                    continue 'cases1;
                }
                31 => {
                    self.queueMapDrawing(data::mapEntry, 0);
                    if ((self.u32(data::stageExitFlags) & 0x772f4) != 0)
                        || ((self.u32(data::stageExitFlags) & 256) != 0)
                    {
                        self.put_i16(game + field::MissionGame_step, 37);
                    }
                    break 'cases1;
                }
                37 => {
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.finishMissionStats();
                    self.requestFade(5, 0x40000000);
                    self.put_i16(game + field::MissionGame_step, 38);
                    break 'cases1;
                }
                38 => {
                    if self.fadeFinished() != 0 {
                        self.put_i16(game + field::MissionGame_step, 39);
                    }
                    break 'cases1;
                }
                39 => {
                    self.closePauseMenu();
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    slot = 0;
                    'cycle7: while slot < self.u32(data::playerCount) {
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
                    self.releaseMissionSounds();
                    self.stopDebugConfig();
                    self.stopMiniMap();
                    self.cleanupSkyDome(0);
                    self.cleanupShadow(0);
                    self.stopWind();
                    self.stopHitManager();
                    self.stopFootprints();
                    self.stopItems();
                    self.stopEnemyManager();
                    self.releaseTerrain();
                    i = 0;
                    'cycle8: while i < 83 {
                        if self.u8((game + field::MissionGame_loadedModels) + i) != 0 {
                            self.releaseModelResource(i);
                        }
                        i = i.wrapping_add(1);
                    }
                    self.stopMissionController();
                    self.stopGameOver();
                    if (self.u32(data::stageExitFlags) & 0x772f4) != 0 {
                        self.put_u16(data::stageState, 9);
                        self.put_i32(self.i32(game + field::MissionGame_nextScreen), 2);
                    } else if (self.u32(data::stageExitFlags) & 256) != 0 {
                        self.resetPitfalls();
                        self.startMissionGame(self.i32(game + field::MissionGame_nextScreen));
                    }
                    self.endTask(task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn updateMissionGame(&self, task: i32) {
        let locals = self.locals(32);
        let mut game: i32 = 0;
        let positions = locals.at(0);
        let mut count: i32 = 0;
        let mut enemies: i32 = 0;
        let mut slot: u32 = 0;
        let mut i: i32 = 0;
        game = task;
        let mut choice1 = self.i16(game + field::MissionGame_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.storyMovie(0) != 0 {
                        self.put_i8(data::movieRequest, self.storyMovie(0) as i8);
                        self.put_i16(game + field::MissionGame_step, 1);
                    } else {
                        self.put_i16(game + field::MissionGame_step, 4);
                    }
                    break 'cases1;
                }
                1 => {
                    if !(self.i16(data::movieBusy) != 0) {
                        self.put_i16(game + field::MissionGame_step, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    self.setControlMode(1);
                    self.put_i32(data::pauseEnabled, 1);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i32(
                        data::activeMission,
                        self.i8(data::currentStage + field::MissionStage_storyMission) as i32,
                    );
                    self.put_i16(
                        data::difficulty,
                        self.i8(data::profileData + field::SaveProfile_difficulty) as i16,
                    );
                    self.put_u32(data::stageExitFlags, 0);
                    self.put_u16(data::stageState, 12);
                    self.clearMissionSpawns();
                    self.resetTextureCache();
                    self.startDebugConfig();
                    self.startGameOver();
                    self.resetPlayerHud();
                    self.resetEffects();
                    self.initStageMap(
                        1,
                        0,
                        self.i8(data::currentStage + field::MissionStage_mapMode) as i32,
                        2400.0f32,
                    );
                    self.put_i16(game + field::MissionGame_step, 7);
                    break 'cases1;
                }
                7 => {
                    self.resetStageMap();
                    enemies = self.readEnemySpawns();
                    count = self.readPlayerSpawns(game + field::MissionGame_players, positions);
                    self.setupMission(
                        self.i8(data::currentStage + field::MissionStage_storyMission) as i32,
                        data::missionSpawns,
                        self.appendMissionSpawns(enemies),
                    );
                    self.markMissionModels(
                        game + field::MissionGame_players,
                        game + field::MissionGame_loadedModels,
                        enemies,
                        count,
                    );
                    self.setLocalPlayerSlot(0);
                    self.setPlayerCount(count as u32);
                    self.setPlayerOptions(
                        self.i32(data::localPlayerSlot),
                        data::profileData + field::SaveProfile_options,
                    );
                    self.clearEnemySpawns();
                    if enemies != 0 {
                        self.setEnemySpawns(data::missionSpawns, enemies);
                    }
                    self.startHitManager();
                    self.setPlayerSpawns(positions);
                    self.put_i16(game + field::MissionGame_step, 8);
                    self.put_i8(game + field::MissionGame_model, 0);
                    'cycle2: while (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        if self.u8((game + field::MissionGame_loadedModels)
                            + (self.i8(game + field::MissionGame_model) as i32) * 1)
                            != 0
                        {
                            break 'cycle2;
                        }
                        self.put_i8(
                            game + field::MissionGame_model,
                            self.i8(game + field::MissionGame_model).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                8 => {
                    if !(self.requestModelResource(self.i8(game + field::MissionGame_model) as i32)
                        != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 9);
                    choice1 = 9;
                    continue 'cases1;
                }
                9 => {
                    if !(self.modelAvailable(self.i8(game + field::MissionGame_model) as i32) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 10);
                    choice1 = 10;
                    continue 'cases1;
                }
                10 => {
                    if (self.u8((game + field::MissionGame_loadedModels)
                        + (self.i8(game + field::MissionGame_model) as i32) * 1)
                        as i32)
                        == 3
                    {
                        self.loadBankPair(
                            game + field::MissionGame_status,
                            self.i8(game + field::MissionGame_model) as i32,
                        );
                    } else {
                        self.loadSingleBank(
                            game + field::MissionGame_status,
                            self.i8(game + field::MissionGame_model) as i32,
                        );
                    }
                    self.put_i16(game + field::MissionGame_step, 11);
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if (self.i8(game + field::MissionGame_status) as i32) < 0 {
                        break 'cases1;
                    }
                    self.put_i16(game + field::MissionGame_step, 12);
                    choice1 = 12;
                    continue 'cases1;
                }
                12 => {
                    self.put_i8(
                        game + field::MissionGame_model,
                        self.i8(game + field::MissionGame_model).wrapping_add(1),
                    );
                    'cycle3: while (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        if self.u8((game + field::MissionGame_loadedModels)
                            + (self.i8(game + field::MissionGame_model) as i32) * 1)
                            != 0
                        {
                            break 'cycle3;
                        }
                        self.put_i8(
                            game + field::MissionGame_model,
                            self.i8(game + field::MissionGame_model).wrapping_add(1),
                        );
                    }
                    if (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        self.put_i16(game + field::MissionGame_step, 8);
                    } else {
                        self.put_i16(game + field::MissionGame_step, 13);
                    }
                    break 'cases1;
                }
                13 => {
                    slot = 0;
                    'cycle4: while slot < self.u32(data::playerCount) {
                        if slot == 0 {
                            self.initPlayerInput(slot as i32, 0);
                        } else {
                            self.initPlayerInput(slot as i32, 13);
                        }
                        self.put_i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                            self.createPlayer(
                                self.i16(
                                    ((game + field::MissionGame_players) + (slot as i32) * 8)
                                        + field::MissionPlayer_character,
                                ),
                                slot as i16,
                            ),
                        );
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i32(
                        data::primaryPlayer,
                        self.i32(
                            ((game + field::MissionGame_players)
                                + self.i32(data::localPlayerSlot) * 8)
                                + field::MissionPlayer_actor,
                        ),
                    );
                    self.put_i16(game + field::MissionGame_step, 20);
                    break 'cases1;
                }
                20 => {
                    self.buildTextureLists();
                    self.setMapDrawing(1);
                    self.put_i16(game + field::MissionGame_step, 21);
                    choice1 = 21;
                    continue 'cases1;
                }
                21 => {
                    self.put_i16(game + field::MissionGame_step, 19);
                    choice1 = 19;
                    continue 'cases1;
                }
                19 => {
                    self.invalidateMapChunks();
                    self.invalidateMapObjects();
                    self.put_i8(game + field::MissionGame_status, 0);
                    self.put_i16(game + field::MissionGame_step, 18);
                    break 'cases1;
                }
                18 => {
                    slot = 0;
                    'cycle5: while slot < self.u32(data::playerCount) {
                        if !(self.playerReady(self.i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                        )) != 0)
                        {
                            return;
                        }
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i16(game + field::MissionGame_step, 22);
                    break 'cases1;
                }
                22 => {
                    self.resetMissionStats();
                    self.spawnEnemies();
                    self.initStageObjects();
                    self.startItems();
                    self.startFootprints();
                    self.resetNearbyItems();
                    self.resetNearbyTargets();
                    self.initDoors();
                    self.startWater();
                    self.startPitfalls();
                    self.startMiniMap(0, 0);
                    slot = 0;
                    'cycle6: while slot < self.u32(data::playerCount) {
                        if !(self.startPlayerControl(self.i32(
                            ((game + field::MissionGame_players) + (slot as i32) * 8)
                                + field::MissionPlayer_actor,
                        )) != 0)
                        {
                            return;
                        }
                        self.startPlayerItems(
                            self.i32(data::players + (slot as i32) * 4),
                            data::selectedItems + (slot as i32) * 18,
                        );
                        slot = slot.wrapping_add(1);
                    }
                    self.put_i16(game + field::MissionGame_step, 23);
                    if self.i32(data::players + self.i32(data::localPlayerSlot) * 4) != 0 {
                        self.setHudPlayer(
                            self.i32(data::players + self.i32(data::localPlayerSlot) * 4),
                        );
                    }
                    choice1 = 23;
                    continue 'cases1;
                }
                23 => {
                    self.put_i8(game + field::MissionGame_status, 0);
                    self.initTerrain(game + field::MissionGame_status);
                    self.put_i16(game + field::MissionGame_step, 24);
                    break 'cases1;
                }
                24 => {
                    if (self.i8(game + field::MissionGame_status) as i32) != 0 {
                        self.put_i16(game + field::MissionGame_step, 27);
                    }
                    break 'cases1;
                }
                27 => {
                    self.startEffects();
                    self.startSkyDome();
                    self.startShadow();
                    self.startWind(0);
                    self.startPlayerHud(0);
                    self.startMissionController();
                    self.startMapEffects();
                    self.put_u32(data::gameFrame, 0);
                    self.put_i32(data::missionTime, 0);
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.setMissionControl(0);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.put_i16(game + field::MissionGame_step, 31);
                    break 'cases1;
                }
                31 => {
                    self.queueMapDrawing(data::mapEntry, 0);
                    if (self.u32(data::stageExitFlags) & 0x772f4) != 0 {
                        self.put_i16(game + field::MissionGame_step, 37);
                    }
                    break 'cases1;
                }
                37 => {
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.finishMissionStats();
                    self.requestFade(5, 0x40000000);
                    self.put_i16(game + field::MissionGame_step, 38);
                    break 'cases1;
                }
                38 => {
                    if self.fadeFinished() != 0 {
                        self.put_i16(game + field::MissionGame_step, 39);
                    }
                    break 'cases1;
                }
                39 => {
                    self.closePauseMenu();
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    slot = 0;
                    'cycle7: while slot < self.u32(data::playerCount) {
                        if ((self.u32(data::stageExitFlags) & 512) != 0)
                            || ((self.u32(data::stageExitFlags) & 0x772f4) == 32)
                        {
                            self.restoreSelectedItems(
                                self.getPlayerCharacter(slot as i32),
                                data::selectedItems + (slot as i32) * 18,
                            );
                        } else {
                            self.storePlayerInventory(
                                self.getPlayerCharacter(slot as i32),
                                self.i32(
                                    ((game + field::MissionGame_players) + (slot as i32) * 8)
                                        + field::MissionPlayer_actor,
                                ) + field::Actor_inventory,
                            );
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
                    self.releaseMissionSounds();
                    self.stopDebugConfig();
                    self.stopMiniMap();
                    self.stopPitfalls();
                    self.stopWater();
                    self.destroyDoors();
                    self.stopGameOver();
                    self.cleanupSkyDome(0);
                    self.cleanupShadow(0);
                    self.stopWind();
                    self.stopHitManager();
                    self.stopFootprints();
                    self.stopItems();
                    self.stopEnemyManager();
                    self.releaseTerrain();
                    i = 0;
                    'cycle8: while i < 83 {
                        if self.u8((game + field::MissionGame_loadedModels) + i) != 0 {
                            self.releaseModelResource(i);
                        }
                        i = i.wrapping_add(1);
                    }
                    self.releaseMapDrawing();
                    self.freeMapAssets();
                    self.stopMissionController();
                    self.put_i16(game + field::MissionGame_step, 40);
                    break 'cases1;
                }
                40 => {
                    self.put_i8(
                        game + field::MissionGame_exitDelay,
                        self.i8(game + field::MissionGame_exitDelay).wrapping_add(1),
                    );
                    if (self.i8(game + field::MissionGame_exitDelay) as i32) >= 5 {
                        self.put_i16(game + field::MissionGame_step, 41);
                    }
                    break 'cases1;
                }
                41 => {
                    if self.storyMovie(1) != 0 {
                        self.put_i8(data::movieRequest, self.storyMovie(1) as i8);
                        self.put_i16(game + field::MissionGame_step, 42);
                    } else {
                        self.put_i16(game + field::MissionGame_step, 44);
                    }
                    break 'cases1;
                }
                42 => {
                    if !(self.i16(data::movieBusy) != 0) {
                        if self.storyMovie(1) == 11 {
                            self.put_i8(data::movieRequest, 12);
                            self.put_i16(game + field::MissionGame_step, 43);
                        } else {
                            self.put_i16(game + field::MissionGame_step, 44);
                        }
                    }
                    break 'cases1;
                }
                43 => {
                    if !(self.i16(data::movieBusy) != 0) {
                        self.put_i16(game + field::MissionGame_step, 44);
                    }
                    break 'cases1;
                }
                44 => {
                    self.selectExitScreen(self.i32(game + field::MissionGame_nextScreen));
                    self.endTask(task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn updateNetworkGame(&self, task: i32) {
        let locals = self.locals(32);
        let mut game: i32 = 0;
        let positions = locals.at(0);
        let mut count: i32 = 0;
        let mut enemies: i32 = 0;
        let mut slot: u32 = 0;
        let mut i: i32 = 0;
        let mut exiting: i32 = 0;
        let mut block_id = 177;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.releaseMapDrawing();
                    self.freeMapAssets();
                    self.selectExitScreen(self.i32(game + field::MissionGame_nextScreen));
                    self.stopMissionController();
                    self.stopGameOver();
                    self.endTask(task);
                    block_id = 1;
                    continue 'jump;
                    block_id = 1;
                    continue 'jump;
                }
                3 => block_id = if i < 83 { 8 } else { 2 },
                4 => {
                    i = i.wrapping_add(1);
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.releaseModelResource(i);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = if self.u8((game + field::MissionGame_loadedModels) + i) != 0 {
                        6
                    } else {
                        5
                    };
                }
                8 => {
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    i = 0;
                    block_id = 3;
                    continue 'jump;
                }
                10 => {
                    self.releaseMissionSounds();
                    self.stopDebugConfig();
                    self.stopMiniMap();
                    self.stopPitfalls();
                    self.stopWater();
                    self.destroyDoors();
                    self.cleanupSkyDome(0);
                    self.cleanupShadow(0);
                    self.stopWind();
                    self.stopHitManager();
                    self.stopFootprints();
                    self.stopItems();
                    self.stopEnemyManager();
                    self.releaseTerrain();
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = if slot < self.u32(data::playerCount) {
                        13
                    } else {
                        10
                    }
                }
                12 => {
                    slot = slot.wrapping_add(1);
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    self.clearAilments(self.i32(
                        ((game + field::MissionGame_players) + (slot as i32) * 8)
                            + field::MissionPlayer_actor,
                    ));
                    self.queuePlayerRemoval(self.i32(
                        ((game + field::MissionGame_players) + (slot as i32) * 8)
                            + field::MissionPlayer_actor,
                    ));
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    slot = 0;
                    block_id = 11;
                    continue 'jump;
                }
                15 => {
                    self.closePauseMenu();
                    self.resetPlayerInput();
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.endTask(self.i32(data::itemPool));
                    self.put_i32(data::itemPool, 0);
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = if self.i32(data::itemPool) != 0 {
                        16
                    } else {
                        15
                    }
                }
                18 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & !(0x80000000 | 0x40000000));
                    };
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    self.put_i16(game + field::MissionGame_step, 39);
                    block_id = 19;
                    continue 'jump;
                }
                21 => block_id = if self.fadeFinished() != 0 { 20 } else { 19 },
                22 => {
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.finishMissionStats();
                    self.requestFade(5, 0x40000000);
                    self.put_i16(game + field::MissionGame_step, 38);
                    block_id = 1;
                    continue 'jump;
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 0x20000);
                    };
                    self.put_i16(game + field::MissionGame_step, 37);
                    block_id = 1;
                    continue 'jump;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    self.put_i16(game + field::MissionGame_step, 37);
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    block_id = if !(self.networkNoticeActive() != 0) {
                        26
                    } else {
                        25
                    }
                }
                28 => {
                    self.put_i32(data::pauseEnabled, 0);
                    self.queueMapDrawing(data::mapEntry, 0);
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    self.put_i16(game + field::MissionGame_step, 37);
                    block_id = 29;
                    continue 'jump;
                }
                31 => block_id = if !(self.networkBusy() != 0) { 30 } else { 29 },
                32 => {
                    self.queueMapDrawing(data::mapEntry, 0);
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    self.put_i16(game + field::MissionGame_step, 37);
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    self.put_i16(game + field::MissionGame_step, 34);
                    block_id = 33;
                    continue 'jump;
                }
                36 => {
                    block_id = if !(self.networkShutdownPending() != 0) {
                        34
                    } else {
                        35
                    };
                }
                37 => {
                    self.queueMapDrawing(data::mapEntry, 0);
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    self.setMissionControl(0);
                    block_id = 1;
                    continue 'jump;
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    self.setNetworkState(12);
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 2);
                    };
                    self.put_i16(game + field::MissionGame_step, 33);
                    self.restoreNetworkOptions();
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    self.startNetworkNotice();
                    {
                        let place = data::stageExitFlags;
                        self.put_u32(place, self.u32(place) | 0x20000);
                    };
                    self.put_i16(game + field::MissionGame_step, 36);
                    block_id = 38;
                    continue 'jump;
                }
                41 => block_id = if self.networkExitMode() != 0 { 39 } else { 40 },
                42 => {
                    self.setFadeState(0x20000000);
                    self.put_i32(data::pauseEnabled, 0);
                    self.queueMapDrawing(data::mapEntry, 0);
                    self.resetPlayerInput();
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = if slot < self.u32(data::playerCount) {
                        45
                    } else {
                        42
                    }
                }
                44 => {
                    slot = slot.wrapping_add(1);
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    self.setPlayerControl(0, slot);
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    slot = 0;
                    block_id = 43;
                    continue 'jump;
                }
                47 => {
                    self.stopMissionController();
                    self.stopMissionClock();
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    self.put_i16(game + field::MissionGame_step, 37);
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    block_id =
                        if !(exiting != 0) && ((self.u32(data::stageExitFlags) & 0x772f4) == 4) {
                            49
                        } else {
                            48
                        };
                }
                51 => {
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    self.put_i16(
                        game + field::MissionGame_step,
                        self.i16(game + field::MissionGame_networkExit),
                    );
                    exiting = 1;
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    block_id = if (self.i16(game + field::MissionGame_networkExit) as i32) >= 0 {
                        52
                    } else {
                        51
                    };
                }
                54 => {
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    self.put_i16(game + field::MissionGame_networkExit, 32);
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    self.put_i16(game + field::MissionGame_networkExit, 35);
                    exiting = 1;
                    block_id = 50;
                    continue 'jump;
                    block_id = 55;
                    continue 'jump;
                }
                58 => {
                    block_id = if (self.u32(data::stageExitFlags) & 0x80000) != 0 {
                        57
                    } else {
                        55
                    };
                }
                59 => {
                    block_id = if self.networkInterrupted() != 0 {
                        56
                    } else {
                        58
                    }
                }
                60 => {
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    block_id = if (self.i16(game + field::MissionGame_networkExit) as i32) < 0 {
                        60
                    } else {
                        54
                    };
                }
                62 => {
                    self.queueMapDrawing(data::mapEntry, 0);
                    exiting = 0;
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    self.setMissionControl(1);
                    self.setControlMode(1);
                    self.put_i16(game + field::MissionGame_step, 31);
                    self.put_u32(data::gameFrame, 0);
                    self.put_i32(data::missionTime, 0);
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_u16(data::stageState, 13);
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    self.queueMapDrawing(data::mapEntry, 0);
                    block_id = 1;
                    continue 'jump;
                    block_id = 64;
                    continue 'jump;
                }
                66 => {
                    block_id = if !(self.stageSynchronized() != 0) {
                        65
                    } else {
                        64
                    }
                }
                67 => {
                    block_id = 66;
                    continue 'jump;
                }
                68 => {
                    block_id = if (self.i16(game + field::MissionGame_networkExit) as i32) < 0 {
                        67
                    } else {
                        63
                    };
                }
                69 => {
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    self.put_i16(game + field::MissionGame_networkExit, 32);
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    self.put_i16(game + field::MissionGame_networkExit, 35);
                    block_id = 70;
                    continue 'jump;
                }
                73 => {
                    block_id = if (self.u32(data::stageExitFlags) & 0x80000) != 0 {
                        72
                    } else {
                        70
                    };
                }
                74 => {
                    block_id = if self.networkInterrupted() != 0 {
                        71
                    } else {
                        73
                    }
                }
                75 => {
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    block_id = if (self.i16(game + field::MissionGame_networkExit) as i32) < 0 {
                        75
                    } else {
                        69
                    };
                }
                77 => {
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    self.setActorControl(1);
                    self.startEffects();
                    self.startSkyDome();
                    self.startShadow();
                    self.startWind(0);
                    self.startPlayerHud(0);
                    self.startMissionController();
                    self.startMapEffects();
                    self.put_u32(data::networkFrame, 0);
                    self.put_u32(data::gameFrame, 0);
                    self.setMissionControl(0);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.syncNetworkStage();
                    self.put_i16(game + field::MissionGame_step, 28);
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    self.put_i16(game + field::MissionGame_step, 27);
                    block_id = 79;
                    continue 'jump;
                }
                81 => {
                    block_id = if (self.i8(game + field::MissionGame_status) as i32) != 0 {
                        80
                    } else {
                        79
                    };
                }
                82 => {
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    self.put_i8(game + field::MissionGame_status, 0);
                    self.initTerrain(game + field::MissionGame_status);
                    self.put_i16(game + field::MissionGame_step, 24);
                    block_id = 1;
                    continue 'jump;
                    block_id = 82;
                    continue 'jump;
                }
                84 => {
                    block_id = 83;
                    continue 'jump;
                }
                85 => {
                    self.setHudPlayer(
                        self.i32(data::players + self.i32(data::localPlayerSlot) * 4),
                    );
                    block_id = 84;
                    continue 'jump;
                }
                86 => {
                    block_id = if self.i32(data::players + self.i32(data::localPlayerSlot) * 4) != 0
                    {
                        85
                    } else {
                        84
                    };
                }
                87 => {
                    self.put_i16(game + field::MissionGame_step, 23);
                    block_id = 86;
                    continue 'jump;
                }
                88 => {
                    block_id = if slot < self.u32(data::playerCount) {
                        93
                    } else {
                        87
                    }
                }
                89 => {
                    slot = slot.wrapping_add(1);
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    self.startPlayerItems(
                        self.i32(data::players + (slot as i32) * 4),
                        data::selectedItems + (slot as i32) * 18,
                    );
                    block_id = 89;
                    continue 'jump;
                }
                91 => {
                    return;
                    block_id = 90;
                    continue 'jump;
                }
                92 => {
                    block_id = if !(self.startPlayerControl(self.i32(
                        ((game + field::MissionGame_players) + (slot as i32) * 8)
                            + field::MissionPlayer_actor,
                    )) != 0)
                    {
                        91
                    } else {
                        90
                    };
                }
                93 => {
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    slot = 0;
                    block_id = 88;
                    continue 'jump;
                }
                95 => {
                    self.resetMissionStats();
                    self.spawnEnemies();
                    self.initStageObjects();
                    self.startItems();
                    self.startFootprints();
                    self.resetNearbyItems();
                    self.resetNearbyTargets();
                    self.initDoors();
                    self.startWater();
                    self.startPitfalls();
                    self.startMiniMap(0, 0);
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    block_id = if !(self.playersSynchronized() != 0) {
                        97
                    } else {
                        96
                    }
                }
                99 => {
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    block_id = if (self.i16(game + field::MissionGame_networkExit) as i32) < 0 {
                        99
                    } else {
                        95
                    };
                }
                101 => {
                    block_id = 100;
                    continue 'jump;
                }
                102 => {
                    block_id = 101;
                    continue 'jump;
                }
                103 => {
                    self.put_i16(game + field::MissionGame_networkExit, 32);
                    block_id = 102;
                    continue 'jump;
                }
                104 => {
                    self.put_i16(game + field::MissionGame_networkExit, 35);
                    block_id = 102;
                    continue 'jump;
                }
                105 => {
                    block_id = if (self.u32(data::stageExitFlags) & 0x80000) != 0 {
                        104
                    } else {
                        102
                    };
                }
                106 => {
                    block_id = if self.networkInterrupted() != 0 {
                        103
                    } else {
                        105
                    }
                }
                107 => {
                    block_id = 106;
                    continue 'jump;
                }
                108 => {
                    block_id = if (self.i16(game + field::MissionGame_networkExit) as i32) < 0 {
                        107
                    } else {
                        101
                    };
                }
                109 => {
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    self.put_i16(game + field::MissionGame_step, 22);
                    self.syncNetworkPlayers();
                    block_id = 1;
                    continue 'jump;
                    block_id = 109;
                    continue 'jump;
                }
                111 => {
                    block_id = if slot < self.u32(data::playerCount) {
                        116
                    } else {
                        110
                    };
                }
                112 => {
                    slot = slot.wrapping_add(1);
                    block_id = 111;
                    continue 'jump;
                }
                113 => {
                    block_id = 112;
                    continue 'jump;
                }
                114 => {
                    return;
                    block_id = 113;
                    continue 'jump;
                }
                115 => {
                    block_id = if !(self.playerReady(self.i32(
                        ((game + field::MissionGame_players) + (slot as i32) * 8)
                            + field::MissionPlayer_actor,
                    )) != 0)
                    {
                        114
                    } else {
                        113
                    };
                }
                116 => {
                    block_id = 115;
                    continue 'jump;
                }
                117 => {
                    slot = 0;
                    block_id = 111;
                    continue 'jump;
                }
                118 => {
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    self.invalidateMapChunks();
                    self.invalidateMapObjects();
                    self.put_i8(game + field::MissionGame_status, 0);
                    self.put_i16(game + field::MissionGame_step, 18);
                    block_id = 1;
                    continue 'jump;
                    block_id = 118;
                    continue 'jump;
                }
                120 => {
                    self.put_i16(game + field::MissionGame_step, 19);
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    self.buildTextureLists();
                    self.setMapDrawing(1);
                    self.put_i16(game + field::MissionGame_step, 21);
                    block_id = 120;
                    continue 'jump;
                }
                122 => {
                    self.put_i32(
                        data::primaryPlayer,
                        self.i32(
                            ((game + field::MissionGame_players)
                                + self.i32(data::localPlayerSlot) * 8)
                                + field::MissionPlayer_actor,
                        ),
                    );
                    self.put_i16(game + field::MissionGame_step, 20);
                    block_id = 1;
                    continue 'jump;
                    block_id = 121;
                    continue 'jump;
                }
                123 => {
                    block_id = if slot < self.u32(data::playerCount) {
                        125
                    } else {
                        122
                    };
                }
                124 => {
                    slot = slot.wrapping_add(1);
                    block_id = 123;
                    continue 'jump;
                }
                125 => {
                    self.put_i32(
                        ((game + field::MissionGame_players) + (slot as i32) * 8)
                            + field::MissionPlayer_actor,
                        self.createPlayer(
                            self.i16(
                                ((game + field::MissionGame_players) + (slot as i32) * 8)
                                    + field::MissionPlayer_character,
                            ),
                            slot as i16,
                        ),
                    );
                    block_id = 124;
                    continue 'jump;
                }
                126 => {
                    slot = 0;
                    block_id = 123;
                    continue 'jump;
                }
                127 => {
                    self.setMissionControl(0);
                    block_id = 126;
                    continue 'jump;
                }
                128 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 127;
                    continue 'jump;
                }
                129 => {
                    self.put_i16(game + field::MissionGame_step, 8);
                    block_id = 128;
                    continue 'jump;
                }
                130 => {
                    self.put_i16(game + field::MissionGame_step, 13);
                    block_id = 128;
                    continue 'jump;
                }
                131 => {
                    block_id = if (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        129
                    } else {
                        130
                    };
                }
                132 => {
                    block_id = 131;
                    continue 'jump;
                }
                133 => {
                    block_id = if (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        138
                    } else {
                        132
                    };
                }
                134 => {
                    self.put_i8(
                        game + field::MissionGame_model,
                        self.i8(game + field::MissionGame_model).wrapping_add(1),
                    );
                    block_id = 133;
                    continue 'jump;
                }
                135 => {
                    block_id = 134;
                    continue 'jump;
                }
                136 => {
                    block_id = 132;
                    continue 'jump;
                    block_id = 135;
                    continue 'jump;
                }
                137 => {
                    block_id = if self.u8((game + field::MissionGame_loadedModels)
                        + (self.i8(game + field::MissionGame_model) as i32) * 1)
                        != 0
                    {
                        136
                    } else {
                        135
                    };
                }
                138 => {
                    block_id = 137;
                    continue 'jump;
                }
                139 => {
                    self.put_i8(
                        game + field::MissionGame_model,
                        self.i8(game + field::MissionGame_model).wrapping_add(1),
                    );
                    block_id = 133;
                    continue 'jump;
                }
                140 => {
                    block_id = 139;
                    continue 'jump;
                }
                141 => {
                    self.put_i16(game + field::MissionGame_step, 12);
                    block_id = 140;
                    continue 'jump;
                }
                142 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 141;
                    continue 'jump;
                }
                143 => {
                    block_id = if (self.i8(game + field::MissionGame_status) as i32) < 0 {
                        142
                    } else {
                        141
                    };
                }
                144 => {
                    block_id = 143;
                    continue 'jump;
                }
                145 => {
                    self.put_i16(game + field::MissionGame_step, 11);
                    block_id = 144;
                    continue 'jump;
                }
                146 => {
                    self.loadBankPair(
                        game + field::MissionGame_status,
                        self.i8(game + field::MissionGame_model) as i32,
                    );
                    block_id = 145;
                    continue 'jump;
                }
                147 => {
                    self.loadSingleBank(
                        game + field::MissionGame_status,
                        self.i8(game + field::MissionGame_model) as i32,
                    );
                    block_id = 145;
                    continue 'jump;
                }
                148 => {
                    block_id = if (self.u8((game + field::MissionGame_loadedModels)
                        + (self.i8(game + field::MissionGame_model) as i32) * 1)
                        as i32)
                        == 3
                    {
                        146
                    } else {
                        147
                    };
                }
                149 => {
                    block_id = 148;
                    continue 'jump;
                }
                150 => {
                    self.put_i16(game + field::MissionGame_step, 10);
                    block_id = 149;
                    continue 'jump;
                }
                151 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 150;
                    continue 'jump;
                }
                152 => {
                    block_id = if !(self
                        .modelAvailable(self.i8(game + field::MissionGame_model) as i32)
                        != 0)
                    {
                        151
                    } else {
                        150
                    };
                }
                153 => {
                    block_id = 152;
                    continue 'jump;
                }
                154 => {
                    self.put_i16(game + field::MissionGame_step, 9);
                    block_id = 153;
                    continue 'jump;
                }
                155 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 154;
                    continue 'jump;
                }
                156 => {
                    block_id = if !(self
                        .requestModelResource(self.i8(game + field::MissionGame_model) as i32)
                        != 0)
                    {
                        155
                    } else {
                        154
                    };
                }
                157 => {
                    block_id = 156;
                    continue 'jump;
                }
                158 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 157;
                    continue 'jump;
                }
                159 => {
                    block_id = if (self.i8(game + field::MissionGame_model) as i32) < 83 {
                        164
                    } else {
                        158
                    };
                }
                160 => {
                    self.put_i8(
                        game + field::MissionGame_model,
                        self.i8(game + field::MissionGame_model).wrapping_add(1),
                    );
                    block_id = 159;
                    continue 'jump;
                }
                161 => {
                    block_id = 160;
                    continue 'jump;
                }
                162 => {
                    block_id = 158;
                    continue 'jump;
                    block_id = 161;
                    continue 'jump;
                }
                163 => {
                    block_id = if self.u8((game + field::MissionGame_loadedModels)
                        + (self.i8(game + field::MissionGame_model) as i32) * 1)
                        != 0
                    {
                        162
                    } else {
                        161
                    };
                }
                164 => {
                    block_id = 163;
                    continue 'jump;
                }
                165 => {
                    self.put_i8(game + field::MissionGame_model, 0);
                    block_id = 159;
                    continue 'jump;
                }
                166 => {
                    self.startHitManager();
                    self.setPlayerSpawns(positions);
                    self.put_i16(game + field::MissionGame_step, 8);
                    block_id = 165;
                    continue 'jump;
                }
                167 => {
                    self.setEnemySpawns(data::missionSpawns, enemies);
                    block_id = 166;
                    continue 'jump;
                }
                168 => block_id = if enemies != 0 { 167 } else { 166 },
                169 => {
                    self.resetStageMap();
                    enemies = self.readEnemySpawns();
                    count = self.readPlayerSpawns(game + field::MissionGame_players, positions);
                    self.setupChallenge(
                        self.i8(data::currentStage + field::MissionStage_storyMission) as i32,
                        self.i8(data::currentStage + field::MissionStage_missionType) as i32,
                        data::missionSpawns,
                        self.appendMissionSpawns(enemies),
                    );
                    self.markMissionModels(
                        game + field::MissionGame_players,
                        game + field::MissionGame_loadedModels,
                        enemies,
                        count,
                    );
                    self.clearEnemySpawns();
                    block_id = 168;
                    continue 'jump;
                }
                170 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 169;
                    continue 'jump;
                }
                171 => {
                    self.initStageMap(
                        1,
                        0,
                        self.i8(data::currentStage + field::MissionStage_mapMode) as i32,
                        2400.0f32,
                    );
                    self.put_i16(game + field::MissionGame_step, 7);
                    block_id = 170;
                    continue 'jump;
                }
                172 => {
                    block_id = if (self.i8(game + field::MissionGame_status) as i32) != 0 {
                        171
                    } else {
                        170
                    };
                }
                173 => {
                    block_id = 172;
                    continue 'jump;
                }
                174 => {
                    self.prepareNetworkMap();
                    self.put_i8(game + field::MissionGame_status, 1);
                    self.put_i16(game + field::MissionGame_step, 6);
                    block_id = 1;
                    continue 'jump;
                    block_id = 173;
                    continue 'jump;
                }
                175 => {
                    self.startMissionClock();
                    self.setControlMode(0);
                    self.put_i32(data::pauseEnabled, 1);
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_u32(data::stageExitFlags, 0);
                    self.put_u16(data::stageState, 12);
                    self.clearMissionSpawns();
                    self.resetTextureCache();
                    self.startDebugConfig();
                    self.startGameOver();
                    self.resetPlayerHud();
                    self.resetEffects();
                    self.put_i16(game + field::MissionGame_step, 5);
                    block_id = 1;
                    continue 'jump;
                    block_id = 174;
                    continue 'jump;
                }
                176 => {
                    block_id = match self.i16(game + field::MissionGame_step) as i32 {
                        39 => 18,
                        38 => 22,
                        37 => 23,
                        35 => 24,
                        36 => 28,
                        34 => 32,
                        33 => 37,
                        32 => 47,
                        31 => 62,
                        28 => 77,
                        27 => 78,
                        24 => 82,
                        23 => 83,
                        22 => 109,
                        18 => 118,
                        19 => 119,
                        21 => 120,
                        20 => 121,
                        13 => 127,
                        12 => 140,
                        11 => 144,
                        10 => 149,
                        9 => 153,
                        8 => 157,
                        7 => 169,
                        6 => 173,
                        5 => 174,
                        4 => 175,
                        _ => 1,
                    };
                }
                177 => {
                    game = task;
                    block_id = 176;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
}
