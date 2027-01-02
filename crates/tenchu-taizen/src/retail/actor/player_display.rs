use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawPausedPlayer(&self, task: i32) {
        let mut victim: i32 = 0;
        let actor: i32 = task;
        self.playerDisplayHook(actor);
        if self.cameraAiming(
            self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
        ) != 0
        {
            if self.cameraClose(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
            ) != 0
            {
                victim = self.i32(actor + field::Actor_victim);
                if self.i32(data::localPlayerSlot) == (self.i16(actor + field::Actor_slot) as i32) {
                    self.hideCloseModels(actor, victim);
                }
            }
        }
        if (self.u32((actor + field::Actor_model) + field::ActorModel_state) & 0x20000) != 0 {
            self.updateActorModel(actor + field::Actor_model, 0x3002);
        } else {
            self.updateActorModel(actor + field::Actor_model, 2);
        }
    }
    pub(crate) fn waitForPlayerControl(&self, task: i32) {
        let actor: i32 = task;
        self.playerDisplayHook(actor);
        if !(((self.u16(data::sceneFlags) as i32) & 1) != 0) {
            self.put_i32(task + field::Task_update, data::controlPlayer);
        }
    }
    pub(crate) fn updateRevival(&self, task: i32) {
        let mut position: i32 = 0;
        let mut rotation: i32 = 0;
        let actor: i32 = task;
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 1);
        position = actor + field::Actor_previousPosition;
        self.storeVector(position, actor + field::Actor_position);
        self.zeroVector(actor + field::Actor_displacement);
        rotation = actor + field::Actor_rotation;
        self.storeVector(rotation, actor + field::Actor_collisionRotation);
        self.recoverActionTimers(actor);
        self.updateActorEffects(actor);
        self.dispatch(self.i32(actor + field::Actor_updateAction), &[actor as i32]);
        self.advanceActorMotion(actor);
        if (self.u64(actor + field::Actor_statusFlags) & 2048) != 0 {
            self.setModelRotation(
                actor + field::Actor_model,
                actor + field::Actor_rotation,
                actor,
            );
        }
        self.setModelPosition(
            actor + field::Actor_model,
            (actor + 80) + field::Actor_collisionCenter,
            actor,
        );
        self.updateWeapon(actor);
        if !((self.u64(actor + field::Actor_actionFlags) & 256) != 0) {
            self.put_f32(
                ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_w,
                1.0f32,
            );
            self.playerDisplayHook(actor);
            self.updateActorModel(actor + field::Actor_model, 2);
        }
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!512) as u32));
        };
    }
    pub(crate) fn drawRevival(&self, task: i32) {
        let actor: i32 = task;
        if !((self.u64(actor + field::Actor_actionFlags) & 256) != 0) {
            self.put_f32(
                ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_w,
                1.0f32,
            );
            self.playerDisplayHook(actor);
            if (self.u32((actor + field::Actor_model) + field::ActorModel_state) & 0x20000) != 0 {
                self.updateActorModel(actor + field::Actor_model, 0x3002);
            } else {
                self.updateActorModel(actor + field::Actor_model, 2);
            }
        }
    }
}
