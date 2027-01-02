use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn suspicionDuration(&self) -> i32 {
        self.i32(
            ((self.i32(data::enemySettings) + field::EnemySettings_rules) + 140)
                + field::DetectionRule_enemyDuration,
        )
    }
    pub(crate) fn alertDuration(&self) -> i32 {
        self.i32(
            ((self.i32(data::enemySettings) + field::EnemySettings_rules) + 300)
                + field::DetectionRule_enemyDuration,
        )
    }
    pub(crate) fn startEnemyManager(&self) {
        self.put_i32(
            data::enemyManager,
            self.createTask(
                data::updateEnemyManager,
                9000,
                68,
                0,
                17,
                data::managerName,
                data::cleanupEnemyManager,
                data::cleanupEnemyManager,
                0,
            ),
        );
        if self.i32(data::enemyManager) != 0 {
            self.put_i16(self.i32(data::enemyManager) + field::EnemyManager_timer, 0);
            self.put_i16(self.i32(data::enemyManager) + field::EnemyManager_step, 0);
        }
        self.put_i32(
            data::enemySettings,
            data::difficultySettings + (self.i16(data::difficulty) as i32) * 1920,
        );
    }
    pub(crate) fn cleanupEnemyManager(&self, task: i32) -> i32 {
        let mut i: i32 = 0;
        self.updateActorPause();
        i = 0;
        'cycle1: while i < 64 {
            if self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0 {
                self.queueEnemyRemoval(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4),
                );
            }
            i = i.wrapping_add(1);
        }
        self.endTask(task);
        self.put_i32(data::enemyManager, 0);
        1
    }
    pub(crate) fn endEnemyManager(&self, task: i32) {
        self.cleanupEnemyManager(task);
    }
    pub(crate) fn stopEnemyManager(&self) {
        self.put_i32(
            (self.i32(data::enemyManager) + field::EnemyManager_task) + field::Task_update,
            data::endEnemyManager,
        );
    }
    pub(crate) fn requestAction89(&self, actor: i32) {
        {
            let place = data::roster + field::ActorRoster_controlFlags;
            self.put_u16(place, ((self.u16(place) as i32) | 8) as u16);
        };
        if !(((self.u16(data::sceneFlags) as i32) & 4) != 0) {
            if !(actor != 0) {
                self.put_i32(data::roster + field::ActorRoster_actorAction89, 0);
                return;
            }
            if ((self.f32(actor + field::Actor_health) < 1.0f32)
                || ((self.u32(actor + field::Actor_flags) & 0x10004000) != 0))
                || (self.i32(data::primaryPlayer) == actor)
            {
                self.put_i32(data::roster + field::ActorRoster_actorAction89, 0);
                return;
            }
            self.put_i32(data::roster + field::ActorRoster_actorAction89, actor);
            return;
        }
    }
    pub(crate) fn action89Finished(&self) -> i32 {
        if !(self.i32(data::roster + field::ActorRoster_actorAction89) != 0) {
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !8) as u16);
            };
            return 1;
        }
        if self.i32(self.i32(data::roster + field::ActorRoster_actorAction89) + field::Actor_action)
            != 89
        {
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !8) as u16);
            };
            self.put_i32(data::roster + field::ActorRoster_actorAction89, 0);
            return 1;
        }
        0
    }
    pub(crate) fn checkAction89(&self, actor: i32) -> i32 {
        if (((self.u16(data::roster + field::ActorRoster_controlFlags) as i32) & 8) != 0)
            && (self.i32(data::roster + field::ActorRoster_actorAction89) == actor)
        {
            if ((self.i16(actor + field::Actor_id) as i32) >= 9000)
                && ((self.i16(actor + field::Actor_id) as i32) <= 9999)
            {
                {
                    let place = data::roster + field::ActorRoster_controlFlags;
                    self.put_u16(place, ((self.u16(place) as i32) & !8) as u16);
                };
                if ((self.u32(actor + field::Actor_flags) & 0x10004000) != 0)
                    || ((self.u64(actor + field::Actor_actionFlags) & 0x20000004) != 0)
                {
                    self.put_i32(data::roster + field::ActorRoster_actorAction89, 0);
                    return 0;
                }
                if self.hasActorMotion(actor, 2) != 0 {
                    self.setActorAction(actor, 89);
                }
                return 1;
            } else {
                {
                    let place = data::roster + field::ActorRoster_controlFlags;
                    self.put_u16(place, ((self.u16(place) as i32) & !8) as u16);
                };
                if ((self.f32(actor + field::Actor_health) < 1.0f32)
                    || ((self.u64(actor + field::Actor_actionFlags) & 0x20000004) != 0))
                    || ((self.u32(actor + field::Actor_flags) & 0x10004000) != 0)
                {
                    self.put_i32(data::roster + field::ActorRoster_actorAction89, 0);
                    return 0;
                }
                if self.hasActorMotion(actor, 2) != 0 {
                    self.setActorAction(actor, 89);
                }
                return 1;
            }
        }
        0
    }
    pub(crate) fn clearEnemyFlag(&self, actor: i32) {
        if !(actor != 0) {
            return;
        }
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!0x100000) as u32));
        };
    }
    pub(crate) fn updateActorPause(&self) {
        if (((self.u16(data::roster + field::ActorRoster_controlFlags) as i32) & 32) != 0)
            && (!(self.i32(data::roster + field::ActorRoster_pausedActor) != 0)
                || (self.i32(
                    self.i32(data::roster + field::ActorRoster_pausedActor) + field::Actor_action,
                ) != (self.i16(data::roster + field::ActorRoster_pausedAction) as i32)))
        {
            self.put_u16(
                (self.i32(data::roster + field::ActorRoster_pausedActor) + field::Actor_model)
                    + field::ActorModel_detail,
                1,
            );
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !32) as u16);
            };
            {
                let place = data::controlMask;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
        }
    }
    pub(crate) fn resetRoster(&self) {
        let mut player: u32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 64 {
            self.put_i32((data::roster + field::ActorRoster_actors) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 12 {
            self.put_i16(
                (data::roster + field::ActorRoster_soundCooldowns) + i * 2,
                0,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 4 {
            self.put_i16((data::roster + field::ActorRoster_noiseTimers) + i * 2, 0);
            self.put_i16((data::roster + field::ActorRoster_noiseTypes) + i * 2, 0);
            self.put_f32(
                (data::roster + field::ActorRoster_noiseRanges) + i * 4,
                0.0f32,
            );
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle4: while i < 4 {
            self.put_i8((data::roster + field::ActorRoster_ignoreNoise) + i, 0);
            i = i.wrapping_add(1);
        }
        self.resetDetectionPool();
        player = 0;
        'cycle5: while player < self.u32(data::playerCount) {
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (player as i32) * 12)
                    + field::PlayerThreat_count,
                0,
            );
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (player as i32) * 12)
                    + field::PlayerThreat_alertCount,
                0,
            );
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (player as i32) * 12)
                    + field::PlayerThreat_pendingCount,
                0,
            );
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (player as i32) * 12)
                    + field::PlayerThreat_pendingAlerts,
                0,
            );
            self.put_f32(
                ((data::roster + field::ActorRoster_playerThreat) + (player as i32) * 12)
                    + field::PlayerThreat_scale,
                1.0f32,
            );
            player = player.wrapping_add(1);
        }
        self.put_i8(data::roster + field::ActorRoster_nextNoise, 0);
        self.put_i16(data::roster + field::ActorRoster_soundMode, 1);
        self.put_i16(data::roster + field::ActorRoster_alertLevel, 1);
        self.put_i16(data::roster + field::ActorRoster_previousSoundMode, 1);
        self.put_u16(data::roster + field::ActorRoster_controlFlags, 0);
        self.put_u32(data::roster + field::ActorRoster_patrolSignals, 0);
        self.put_i16(data::roster + field::ActorRoster_reserved1B0, 0);
        self.put_i16(data::roster + field::ActorRoster_reserved1B2, 0);
        self.put_i16((data::roster + 436) + field::ActorRoster_alertTimer, 0);
        self.put_i16((data::roster + 436) + field::ActorRoster_noiseDelay, 0);
        self.put_i16(data::roster + field::ActorRoster_count, 0);
        self.put_i16(data::roster + field::ActorRoster_activeCount, 0);
        self.put_i16(data::roster + field::ActorRoster_defeatedCount, 0);
        self.put_i16(data::roster + field::ActorRoster_alertSource, 0);
        self.put_i16(
            data::roster + field::ActorRoster_alertDelay,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                12
            } else {
                15
            }) as i16,
        );
        self.put_i32(data::roster + field::ActorRoster_actorAction89, 0);
        self.put_i16(data::roster + field::ActorRoster_managerTimer, 0);
    }
    pub(crate) fn clearRosterFlag(&self) {
        let mut actor: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
            if {
                actor = self.i32((data::roster + field::ActorRoster_actors) + i * 4);
                actor
            } != 0
            {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!0x100000) as u32));
                };
            }
            i = i.wrapping_add(1);
        }
    }
}
