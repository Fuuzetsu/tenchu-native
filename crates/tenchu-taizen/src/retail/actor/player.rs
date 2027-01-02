use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupPlayer(&self, task: i32) -> i32 {
        let actor: i32 = task;
        match self.i8(actor + field::Actor_removalStep) as i32 {
            0 => {
                self.unregisterPlayer(actor);
                self.stopCameraClip(self.i16(actor + field::Actor_slot) as i32);
                if self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                    != 0
                {
                    self.endTask(
                        self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        ) + field::PlayerCamera_task,
                    );
                    if self
                        .i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4)
                        == self.i32(data::localCamera)
                    {
                        self.put_i32(data::localCamera, 0);
                    }
                    self.put_i32(
                        data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        0,
                    );
                }
                self.put_i32((actor + field::Actor_task) + field::Task_alternate, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x1000000);
                };
                self.put_i8(actor + field::Actor_removalStep, 1);
            }
            1 => {
                self.releaseActorModel(actor + field::Actor_model);
                self.endTask(task);
                self.put_i32(data::primaryPlayer, 0);
                return 1;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn removePlayer(&self, task: i32) {
        self.cleanupPlayer(task);
    }
    pub(crate) fn queuePlayerRemoval(&self, actor: i32) {
        self.put_i32(
            (actor + field::Actor_task) + field::Task_update,
            data::removePlayer,
        );
        self.put_i32(
            (actor + field::Actor_task) + field::Task_alternate,
            data::removePlayer,
        );
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x1000000);
        };
        self.put_i8(actor + field::Actor_removalStep, 0);
    }
    pub(crate) fn startPlayerControl(&self, actor: i32) -> i32 {
        if !((self.u64(actor + field::Actor_statusFlags) & 1) != 0) {
            return 0;
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 2);
        };
        1
    }
    pub(crate) fn playerReady(&self, actor: i32) -> i32 {
        (self.u64(actor + field::Actor_statusFlags) & 1) as i32
    }
    pub(crate) fn createPlayer(&self, id: i16, slot: i16) -> i32 {
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let actor: i32 = self.createTask(
            data::initializePlayer,
            ((slot as i32) + 100) as i16,
            9792,
            1,
            17,
            data::playerTaskName,
            data::cleanupPlayer,
            data::cleanupPlayer,
            0,
        );
        if actor != 0 {
            self.put_i16(actor + field::Actor_slot, slot);
            self.put_i32(
                actor + field::Actor_controller,
                self.getController(slot as u32),
            );
            self.put_i32(
                actor + field::Actor_profile,
                self.i32(data::actorProfiles + (id as i32) * 4),
            );
            if (self.u32(data::missionRules) & 32) != 0 {
                if (mode as i32) == 2 {
                    if (slot as i32) > 0 {
                        self.put_u8(actor + field::Actor_killEligibility, 0);
                        self.put_u8(actor + field::Actor_damageFlags, 100);
                        self.put_u8(actor + field::Actor_missionMarker, 1);
                    } else {
                        self.put_u8(actor + field::Actor_killEligibility, 1);
                        self.put_u8(actor + field::Actor_damageFlags, 0);
                        self.put_u8(actor + field::Actor_missionMarker, 1);
                    }
                } else {
                    self.put_u8(actor + field::Actor_killEligibility, 1);
                    self.put_u8(actor + field::Actor_damageFlags, 0);
                    self.put_u8(actor + field::Actor_missionMarker, 1);
                }
            } else {
                self.put_u8(actor + field::Actor_killEligibility, 1);
                self.put_u8(actor + field::Actor_damageFlags, 0);
                self.put_u8(actor + field::Actor_missionMarker, 1);
            }
            self.put_i32(
                actor + field::Actor_motions,
                self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_motions),
            );
            self.put_i32(
                actor + field::Actor_idleBlends,
                self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_idleBlends),
            );
            self.put_u8(
                actor + field::Actor_specialMoves,
                self.u8(self.i32(actor + field::Actor_profile) + field::ActorProfile_specialMoves),
            );
            self.put_i32(actor + field::Actor_alternateTarget, 0);
            self.put_i32(actor + field::Actor_linkedPlayer, 0);
            self.changeSpecialMoves(actor, 1, 0);
        }
        actor
    }
    pub(crate) fn cameraInSpecialStance(&self, camera: i32) -> i32 {
        match (self.u16(camera + field::PlayerCamera_stance) as i32) & !0xe000 {
            40 | 41 => {
                return 1;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn resetPlayerAtSpawn(&self, slot: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut yaw: f32 = 0.0f32;
        let mut spawn: i32 = 0;
        self.defaultVector(position);
        spawn = data::playerSpawns + slot * 16;
        self.storeVector(position, spawn);
        yaw = self.f32(position + field::Vec4_w);
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.resetPlayerAt(self.i32(data::players + slot * 4), position, yaw);
    }
    pub(crate) fn setPlayerSpawns(&self, positions: i32) {
        let mut dst: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i32(data::players + i * 4, 0);
            dst = data::playerSpawns + i * 16;
            self.storeVector(dst, positions + i * 16);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn registerPlayer(&self, actor: i32) {
        self.put_i32(
            data::players + (self.i16(actor + field::Actor_slot) as i32) * 4,
            actor,
        );
    }
    pub(crate) fn unregisterPlayer(&self, actor: i32) {
        self.put_i32(
            data::players + (self.i16(actor + field::Actor_slot) as i32) * 4,
            0,
        );
    }
    pub(crate) fn setPlayerCharacter(&self, slot: i32, id: i32) {
        self.put_i32(data::playerCharacters + slot * 4, id);
    }
    pub(crate) fn getPlayerCharacter(&self, slot: i32) -> i32 {
        self.i32(data::playerCharacters + slot * 4)
    }
    pub(crate) fn setPlayerOptions(&self, slot: i32, options: i32) {
        self.memcpy(data::playerOptions + slot * 8, options, 8);
    }
}
