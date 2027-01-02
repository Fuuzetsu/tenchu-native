use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn decayPlayerAlert(&self, actor: i32) {
        if self.i32(actor + field::Actor_detectionTimer) > 0 {
            self.put_i32(
                actor + field::Actor_detectionTimer,
                self.i32(actor + field::Actor_detectionTimer)
                    .wrapping_sub(1),
            );
            if self.i32(actor + field::Actor_detectionTimer) == 0 {
                match self.u16(actor + field::Actor_detectionState) as i32 {
                    16 => {
                        self.put_u16(actor + field::Actor_detectionState, 4);
                        self.put_i32(
                            actor + field::Actor_detectionTimer,
                            self.i32(
                                ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                                    + 260)
                                    + field::DetectionRule_playerDuration,
                            ),
                        );
                    }
                    _ => {
                        self.clearEnemyFlag(actor);
                        self.put_u16(actor + field::Actor_detectionState, 2);
                        self.put_i32(actor + field::Actor_detectionTimer, 0);
                    }
                }
            }
        }
        if self.isHudPlayer(actor) != 0 {
            self.put_i32(
                ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_detectionState,
                self.u16(actor + field::Actor_detectionState) as i32,
            );
        }
    }
    pub(crate) fn expireDetectionEvents(&self) {
        let mut next: i32 = 0;
        let head: i32 = data::roster + field::ActorRoster_eventHead;
        let mut event: i32 = self.i32(head + field::DetectionEvent_next);
        if !(event != 0) {
            return;
        }
        'cycle1: loop {
            self.put_i32(
                event + field::DetectionEvent_timer,
                self.i32(event + field::DetectionEvent_timer)
                    .wrapping_sub(1),
            );
            if self.i32(event + field::DetectionEvent_timer) <= 0 {
                next = self.i32(event + field::DetectionEvent_next);
                self.finishEvent(event);
                event = next;
            } else {
                event = self.i32(event + field::DetectionEvent_next)
            }
            if !(event != 0) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn resetAlert(&self) {
        self.put_i16(data::roster + field::ActorRoster_alertLevel, 1);
        self.put_i16((data::roster + 436) + field::ActorRoster_alertTimer, 0);
        self.put_i16(data::roster + field::ActorRoster_alertSource, -1);
        self.put_i16(
            data::roster + field::ActorRoster_alertDelay,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                12
            } else {
                15
            }) as i16,
        );
        self.clearRosterFlag();
    }
    pub(crate) fn updateEnemyManager(&self, task: i32) {
        let mut player: i32 = 0;
        let mut i: i32 = 0;
        let mut event: i32 = 0;
        let mut enemy: i32 = 0;
        if ((self.u32(data::missionRules) & 4) != 0) && ((self.u32(data::controlMask) & 64) != 0) {
            return;
        }
        self.resetHudDetection(1400.0f32, 2);
        event =
            self.i32((data::roster + field::ActorRoster_eventHead) + field::DetectionEvent_next);
        'cycle1: while event != 0 {
            self.processDetectionEvent(
                self.i16(event + field::DetectionEvent_type),
                self.i32(event + field::DetectionEvent_target),
                event,
            );
            event = self.i32(event + field::DetectionEvent_next);
        }
        i = 0;
        'cycle2: while i < 2 {
            player = self.i32(data::players + i * 4);
            if player != 0 {
                self.decayPlayerAlert(player);
            }
            i = i.wrapping_add(1);
        }
        self.updatePlayerThreat();
        i = 0;
        'cycle3: while i < 12 {
            if (self.i16((data::roster + field::ActorRoster_soundCooldowns) + i * 2) as i32) > 0 {
                {
                    let place = (data::roster + field::ActorRoster_soundCooldowns) + i * 2;
                    self.put_i16(place, self.i16(place).wrapping_sub(1));
                };
            }
            i = i.wrapping_add(1);
        }
        self.clearAlertFlags();
        self.updateActorPause();
        if (self.i16(data::roster + field::ActorRoster_managerTimer) as i32) > 0 {
            self.put_i16(
                data::roster + field::ActorRoster_managerTimer,
                self.i16(data::roster + field::ActorRoster_managerTimer)
                    .wrapping_sub(1),
            );
        }
        self.expireDetectionEvents();
        if ((self.u16(data::sceneFlags) as i32) & 4) != 0 {
            if (self.i16(data::roster + field::ActorRoster_alertLevel) as i32) <= 7 {
                self.put_i16(data::roster + field::ActorRoster_alertLevel, 13);
                self.put_i16(data::roster + field::ActorRoster_alertDelay, 0);
            }
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !2) as u16);
            };
            self.put_i16((data::roster + 436) + field::ActorRoster_alertTimer, 6);
        }
        match self.i16(data::roster + field::ActorRoster_alertLevel) as i32 {
            0 | 1 | 2 | 3 | 4 | 5 | 6 => {}
            7 => {
                if (self.i16(data::roster + field::ActorRoster_soundMode) as i32) < 7 {
                    self.put_i16(
                        data::roster + field::ActorRoster_alertLevel,
                        self.i16(data::roster + field::ActorRoster_soundMode),
                    );
                    self.put_i16((data::roster + 436) + field::ActorRoster_alertTimer, 0);
                    self.put_i16(data::roster + field::ActorRoster_alertSource, -1);
                }
            }
            8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 => {
                if (self.i16(data::roster + field::ActorRoster_alertDelay) as i32) > 0 {
                    self.put_i16(
                        data::roster + field::ActorRoster_alertDelay,
                        self.i16(data::roster + field::ActorRoster_alertDelay)
                            .wrapping_sub(1),
                    );
                }
                if ((self.i32(data::primaryPlayer) != 0)
                    && !(((self.u16(data::sceneFlags) as i32) & 4) != 0))
                    && (self.itemSoundStarted() != 0)
                {
                    {
                        let place = data::roster + field::ActorRoster_controlFlags;
                        self.put_u16(place, ((self.u16(place) as i32) | 2) as u16);
                    };
                    self.resetAlert();
                    self.resetDetectionPool();
                    i = 0;
                    'cycle5: while i < 2 {
                        player = self.i32(data::players + i * 4);
                        if player != 0 {
                            self.setDetectionState(player, 2, 1, 0);
                        }
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle6: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
                        enemy = self.i32((data::roster + field::ActorRoster_actors) + i * 4);
                        if !(enemy != 0)
                            || (((self.u8(enemy + field::Actor_faction) as i32) != 1)
                                && ((self.u8(enemy + field::Actor_faction) as i32) != 0))
                        {
                            i = i.wrapping_add(1);
                            continue 'cycle6;
                        }
                        if self.f32(enemy + field::Actor_health) < 1.0f32 {
                            i = i.wrapping_add(1);
                            continue 'cycle6;
                        }
                        self.put_u16(enemy + field::Actor_detectionState, 1);
                        self.put_i32(
                            enemy + field::Actor_detectionTimer,
                            self.i32(
                                ((self.i32(data::enemySettings) + field::EnemySettings_rules) + 20)
                                    + field::DetectionRule_enemyDuration,
                            ),
                        );
                        i = i.wrapping_add(1);
                    }
                } else if (({
                    let place = (data::roster + 436) + field::ActorRoster_alertTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0)
                    || ((self.i16(data::roster + field::ActorRoster_activeCount) as i32) == 0)
                {
                    self.resetAlert();
                }
            }
            17 => {
                if (self.i16(data::roster + field::ActorRoster_alertDelay) as i32) > 0 {
                    self.put_i16(
                        data::roster + field::ActorRoster_alertDelay,
                        self.i16(data::roster + field::ActorRoster_alertDelay)
                            .wrapping_sub(1),
                    );
                }
                if (self.i16(data::roster + field::ActorRoster_soundMode) as i32) != 17 {
                    if (self.i16(data::roster + field::ActorRoster_soundMode) as i32) < 8 {
                        if ((self.u16(data::sceneFlags) as i32) & 4) != 0 {
                            self.put_i16((data::roster + 436) + field::ActorRoster_alertTimer, 0);
                            self.put_i16(data::roster + field::ActorRoster_alertSource, -1);
                            self.put_i16(
                                data::roster + field::ActorRoster_alertDelay,
                                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    12
                                } else {
                                    15
                                }) as i16,
                            );
                        }
                    } else {
                        self.put_i16(data::roster + field::ActorRoster_alertSource, 5);
                        self.put_i16(
                            data::roster + field::ActorRoster_alertDelay,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                12
                            } else {
                                15
                            }) as i16,
                        );
                    }
                    self.put_i16(
                        data::roster + field::ActorRoster_alertLevel,
                        self.i16(data::roster + field::ActorRoster_soundMode),
                    );
                }
            }
            _ => {}
        }
        i = 0;
        'cycle7: while i < 4 {
            if (self.i16((data::roster + field::ActorRoster_noiseTimers) + i * 2) as i32) > 0 {
                {
                    let place = (data::roster + field::ActorRoster_noiseTimers) + i * 2;
                    self.put_i16(place, self.i16(place).wrapping_sub(1));
                };
            } else if (self.i16((data::roster + field::ActorRoster_noiseTimers) + i * 2) as i32)
                == 0
            {
                self.put_i16((data::roster + field::ActorRoster_noiseTypes) + i * 2, 0);
                self.put_i16((data::roster + field::ActorRoster_noiseTimers) + i * 2, -1);
                if (self.i8(data::roster + field::ActorRoster_nextNoise) as i32) > 0 {
                    self.put_i8(
                        data::roster + field::ActorRoster_nextNoise,
                        self.i8(data::roster + field::ActorRoster_nextNoise)
                            .wrapping_sub(1),
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        if (self.i16((data::roster + 436) + field::ActorRoster_noiseDelay) as i32) > 0 {
            {
                let place = (data::roster + 436) + field::ActorRoster_noiseDelay;
                self.put_i16(place, self.i16(place).wrapping_sub(1));
            };
        }
        self.put_i16(
            data::roster + field::ActorRoster_previousSoundMode,
            self.i16(data::roster + field::ActorRoster_soundMode),
        );
        self.put_i16(data::roster + field::ActorRoster_soundMode, 1);
    }
    pub(crate) fn raiseEnemyAlert(&self, actor: i32, level: i16, source: i16) {
        if (self.i16(data::roster + field::ActorRoster_alertLevel) as i32) <= (level as i32) {
            self.put_i16(data::roster + field::ActorRoster_alertLevel, level);
            if (self.i16(data::roster + field::ActorRoster_alertSource) as i32) < (source as i32) {
                self.put_i16(data::roster + field::ActorRoster_alertSource, source);
            }
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !2) as u16);
            };
        }
        if (source as i32) > 0 {
            self.put_i32(
                data::roster + field::ActorRoster_alertDuration,
                self.i32(
                    ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                        + (level as i32) * 20)
                        + field::DetectionRule_enemyDuration,
                ),
            );
        }
        if (self.i16(data::roster + field::ActorRoster_soundMode) as i32) < (level as i32) {
            self.put_i16(data::roster + field::ActorRoster_soundMode, level);
        }
        if (level as i32) == 17 {
            self.scoreEnemyDetection(actor);
        }
    }
    pub(crate) fn decayEnemyAlert(&self, actor: i32) {
        let mut i: u32 = 0;
        let mut player: i32 = actor + field::Actor_awareness;
        'cycle1: loop {
            if i >= self.u32(data::playerCount) {
                break 'cycle1;
            }
            self.put_i16(
                player + field::PlayerAwareness_suspicion,
                self.i16(player + field::PlayerAwareness_suspicion)
                    .wrapping_sub(1),
            );
            self.put_i16(
                player + field::PlayerAwareness_suspicion,
                (if (self.i16(player + field::PlayerAwareness_suspicion) as i32) < 0 {
                    0
                } else if (self.i16(player + field::PlayerAwareness_suspicion) as i32)
                    > self.i32(data::fullAlert)
                {
                    self.i32(data::fullAlert)
                } else {
                    self.i16(player + field::PlayerAwareness_suspicion) as i32
                }) as i16,
            );
            i = i.wrapping_add(1);
            {
                let prior_value = player;
                player = prior_value.wrapping_add(16);
            };
        }
        self.put_i32(
            actor + field::Actor_detectionTimer,
            self.i32(actor + field::Actor_detectionTimer)
                .wrapping_sub(1),
        );
        self.put_i32(
            actor + field::Actor_detectionTimer,
            if self.i32(actor + field::Actor_detectionTimer) > 0 {
                self.i32(actor + field::Actor_detectionTimer)
            } else {
                0
            },
        );
    }
}
