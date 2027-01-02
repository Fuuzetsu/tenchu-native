use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setActorAction(&self, actor: i32, action: i32) {
        self.put_i32(
            actor + field::Actor_updateAction,
            self.i32(
                self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_actions)
                    + action * 4,
            ),
        );
        self.put_i32(
            actor + field::Actor_previousAction,
            self.i32(actor + field::Actor_action),
        );
        self.put_i32(actor + field::Actor_action, action);
        self.put_i16(actor + field::Actor_actionStep, 0);
        self.put_i16(actor + field::Actor_actionSubstep, 0);
        if self.i8(actor + field::Actor_actionLatch) != 0 {
            self.put_i8(actor + field::Actor_actionLatch, 0);
        }
        if self.i8(actor + field::Actor_secondaryLatch) != 0 {
            self.put_i8(actor + field::Actor_secondaryLatch, 0);
        }
    }
    pub(crate) fn setActorMode(&self, actor: i32, mode: i8) {
        self.put_i8(
            actor + field::Actor_previousMode,
            self.i8(actor + field::Actor_mode),
        );
        self.put_i8(actor + field::Actor_mode, mode);
    }
    pub(crate) fn getActorActionFlags(&self, actor: i32) -> u64 {
        self.u64(actor + field::Actor_actionFlags)
    }
    pub(crate) fn returnToIdle(&self, actor: i32, transition: i32) {
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x30000);
        };
        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
            self.setActorAction(actor, 1);
            self.playMotion(
                actor,
                0,
                self.i8((self.i32(actor + field::Actor_idleBlends) + transition * 2) + 1) as i32,
            );
        } else {
            self.setActorAction(actor, 5);
            self.playMotion(
                actor,
                8,
                self.i8((self.i32(actor + field::Actor_idleBlends) + transition * 2) + 0) as i32,
            );
        }
    }
    pub(crate) fn blendToIdle(&self, actor: i32, blend: i32, alternateBlend: i32) {
        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
            self.setActorAction(actor, 1);
            self.playMotion(actor, 0, alternateBlend);
        } else {
            self.setActorAction(actor, 5);
            self.playMotion(actor, 8, blend);
        }
    }
    pub(crate) fn hasActorMotion(&self, actor: i32, motion: i32) -> i32 {
        (((self.i16((self.i32(actor + field::Actor_motions) + motion * 6) + field::ActorMotion_clip)
            as u16) as i32)
            != 0xffff) as i32
    }
    pub(crate) fn isProfile30(&self, actor: i32) -> i32 {
        if actor != 0 {
            return ((self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                as i32)
                == 30) as i32;
        }
        0
    }
    pub(crate) fn isLocalPlayer(&self, actor: i32) -> i32 {
        if actor != 0 {
            return ((self.i16(actor + field::Actor_slot) as i32) == self.i32(data::localPlayerSlot))
                as i32;
        }
        0
    }
    pub(crate) fn isPlayer(&self, actor: i32) -> i32 {
        self.hasPlayerSlot(actor)
    }
    pub(crate) fn saveAction(&self, state: i32, actor: i32) -> i32 {
        if (actor == 0) || ((self.u64(actor + field::Actor_statusFlags) & 0x1000000) != 0) {
            self.put_i32(state + field::ActionSnapshot_actor, 0);
            self.put_i32(
                state + field::ActionSnapshot_motion,
                self.put_i32(state + field::ActionSnapshot_action, -1),
            );
            return 0;
        }
        self.put_i32(state + field::ActionSnapshot_actor, actor);
        self.put_i32(
            state + field::ActionSnapshot_motion,
            self.i32(actor + field::Actor_motion),
        );
        self.put_i32(
            state + field::ActionSnapshot_action,
            self.i32(actor + field::Actor_action),
        );
        1
    }
    pub(crate) fn actionChanges(&self, state: i32) -> i32 {
        let mut changes: i32 = 0;
        if self.i32(state + field::ActionSnapshot_actor) == 0 {
            return 32;
        }
        if (self.u64(self.i32(state + field::ActionSnapshot_actor) + field::Actor_statusFlags)
            & 0x1000000)
            != 0
        {
            changes = changes | 32;
        }
        if (self.u64(self.i32(state + field::ActionSnapshot_actor) + field::Actor_statusFlags)
            & 0x800000000)
            != 0
        {
            changes = changes | 16;
        }
        if self.i32(self.i32(state + field::ActionSnapshot_actor) + field::Actor_motion)
            != self.i32(state + field::ActionSnapshot_motion)
        {
            changes = changes | 1;
        }
        if self.i32(self.i32(state + field::ActionSnapshot_actor) + field::Actor_action)
            != self.i32(state + field::ActionSnapshot_action)
        {
            changes = changes | 2;
        }
        if self.f32(self.i32(state + field::ActionSnapshot_actor) + field::Actor_health) < 1.0f32 {
            changes = changes | 4;
        }
        if (self.u32(self.i32(state + field::ActionSnapshot_actor) + field::Actor_flags) & 0x4000)
            != 0
        {
            changes = changes | 8;
        }
        changes
    }
    pub(crate) fn showActor(&self, actor: i32) {
        if (self.u64(actor + field::Actor_statusFlags) & 4096) != 0 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & ((!4096) as u64));
            };
            if self.isPlayer(actor) != 0 {
                self.registerCollisionPlayer(actor, self.i16(actor + field::Actor_slot) as i32);
            } else {
                self.registerHitbox(actor);
            }
        }
    }
    pub(crate) fn hideActor(&self, actor: i32) {
        if !((self.u64(actor + field::Actor_statusFlags) & 4096) != 0) {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 4096);
            };
            if self.isPlayer(actor) != 0 {
                self.unregisterCollisionPlayer(self.i16(actor + field::Actor_slot) as i32);
            } else {
                self.unregisterHitbox(actor);
            }
        }
    }
    pub(crate) fn changeSpecialMoves(&self, actor: i32, enable: u8, disable: i32) {
        if enable != 0 {
            {
                let place = actor + field::Actor_specialMoves;
                self.put_u8(place, ((self.u8(place) as i32) | (enable as i32)) as u8);
            };
        }
        if disable != 0 {
            {
                let place = actor + field::Actor_specialMoves;
                self.put_u8(
                    place,
                    ((self.u8(place) as i32) & (((!((disable as u8) as i32)) as u8) as i32)) as u8,
                );
            };
        }
    }
    pub(crate) fn setRecoveryTimer(&self, actor: i32, frames: i16) {
        self.put_i16(actor + field::Actor_recoveryTimer, frames);
    }
    pub(crate) fn setAttackTimer(&self, actor: i32, frames: i16) {
        self.put_i16(actor + field::Actor_attackTimer, frames);
    }
    pub(crate) fn resetAttackTimer(&self, actor: i32, frames: i16) {
        self.put_i16(actor + field::Actor_attackTimer, frames);
        self.put_i8(actor + field::Actor_attackLatch, 0);
    }
    pub(crate) fn setEscapeBonus(&self, actor: i32, bonus: i16) {
        self.put_i16(actor + field::Actor_escapeBonus, bonus);
    }
    pub(crate) fn setLocalPlayerSlot(&self, slot: i32) {
        self.put_i32(data::localPlayerSlot, slot);
    }
    pub(crate) fn setPlayerCount(&self, count: u32) {
        self.put_u32(data::playerCount, count);
    }
    pub(crate) fn profileModel(&self, index: i32) -> i32 {
        self.u16(self.i32(data::actorProfiles + index * 4) + field::ActorProfile_model) as i32
    }
    pub(crate) fn profileVariant(&self, index: i32) -> i32 {
        self.u16(self.i32(data::actorProfiles + index * 4) + field::ActorProfile_variant) as i32
    }
    pub(crate) fn actorEffectCue(&self, type_: i32, duration: i32) -> i32 {
        0
    }
    pub(crate) fn turnToLock(&self, actor: i32, limit: f32) -> i32 {
        let mut delta: f32 = 0.0f32;
        let mut result: i32 = 0;
        if !(self.isPlayer(actor) != 0) {
            return result;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
            return result;
        }
        if self.i32(actor + field::Actor_lockedTarget) != 0 {
            delta = self.bearing(
                self.f32(
                    (self.i32(actor + field::Actor_lockedTarget) + field::Actor_position)
                        + field::Vec4_x,
                ) - self.f32((actor + field::Actor_position) + field::Vec4_x),
                self.f32(
                    (self.i32(actor + field::Actor_lockedTarget) + field::Actor_position)
                        + field::Vec4_z,
                ) - self.f32((actor + field::Actor_position) + field::Vec4_z),
            );
            delta = self.wrapAngle(
                (delta - self.f32((actor + field::Actor_rotation) + field::Vec4_y))
                    - 3.1415927410125732f32,
            );
            if (delta as f32).abs() <= limit {
                result = 2;
            } else {
                result = 1
            }
            if delta < 0.0f32 {
                if delta < -limit {
                    delta = -limit;
                }
            } else if delta > 0.0f32 {
                if delta > limit {
                    delta = limit;
                }
            }
            self.put_f32(
                (actor + field::Actor_rotation) + field::Vec4_y,
                self.wrapAngle(self.f32((actor + field::Actor_rotation) + field::Vec4_y) + delta),
            );
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 2048);
            };
        }
        result
    }
    pub(crate) fn tryStealthOrAction55(&self, actor: i32) -> i32 {
        let mut success: i32 = 0;
        if !(self.isPlayer(actor) != 0) {
            return 0;
        }
        if self.tryStealthKill(actor) != 0 {
            return 1;
        }
        if self.canStartAction55(actor) == 0 {
            success = 0;
        } else {
            if self.i32(
                self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_actions)
                    + 220,
            ) != 0
            {
                self.setActorAction(actor, 55);
            }
            success = 1;
        }
        success
    }
    pub(crate) fn actorEffectInactive(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_statusFlags) & 0x1000000) != 0 {
            return 1;
        }
        if !(((self.u16(actor + field::Actor_modifiers) as i32) & 2) != 0) {
            return 1;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 4) != 0 {
            return 1;
        }
        0
    }
}
