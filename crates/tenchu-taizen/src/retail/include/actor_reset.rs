use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetEnemyAt(&self, actor: i32, position: i32, yaw: f32) {
        if !((self.u64(actor + field::Actor_actionFlags) & 0x20040000) != 0) {
            self.put_u64(actor + field::Actor_actionFlags, 0);
        }
        if ((self.i16(actor + field::Actor_stance) as i32) == 40)
            || ((self.i16(actor + field::Actor_stance) as i32) == 41)
        {
            self.put_i16(actor + field::Actor_stance, 0);
        }
        {
            let place = (actor + field::Actor_model) + field::ActorModel_state;
            self.put_u32(place, self.u32(place) & ((!128) as u32));
        };
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_x,
            self.put_f32((actor + field::Actor_rotation) + field::Vec4_z, 0.0f32),
        );
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.wrapAngle(yaw),
        );
        self.setModelRotation(
            actor + field::Actor_model,
            actor + field::Actor_rotation,
            actor,
        );
        self.setModelPosition(actor + field::Actor_model, position, actor);
        self.storeVector(actor + field::Actor_position, position);
        self.storeVector(actor + field::Actor_previousPosition, position);
        if !(self.i32(actor + field::Actor_motions) != 0) {
            return;
        }
        if !((self.u64(actor + field::Actor_actionFlags) & 0x20040000) != 0) {
            self.blendToIdle(actor, 0, 0);
        }
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            self.put_f32(
                actor + field::Actor_health,
                self.put_f32(
                    actor + field::Actor_previousHealth,
                    if 0 != 0 {
                        self.f32(actor + field::Actor_maxHealth)
                    } else {
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_health,
                        )
                    },
                ),
            );
            if self.isPlayer(actor) != 0 {
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_previousHealth,
                    self.f32(actor + field::Actor_maxHealth),
                );
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_health,
                    self.f32(actor + field::Actor_maxHealth),
                );
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_maxHealth,
                    self.f32(actor + field::Actor_maxHealth),
                );
            }
            self.showActor(actor);
            self.unregisterNearbyTarget(actor);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!0x10000000) as u32));
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & ((!0x4400000) as u64));
            };
            if !(self.isPlayer(actor) != 0) && ((self.u32(actor + field::Actor_flags) & 2048) != 0)
            {
                self.put_i16(
                    data::roster + field::ActorRoster_activeCount,
                    self.i16(data::roster + field::ActorRoster_activeCount)
                        .wrapping_add(1),
                );
                self.put_i16(
                    data::roster + field::ActorRoster_defeatedCount,
                    self.i16(data::roster + field::ActorRoster_defeatedCount)
                        .wrapping_sub(1),
                );
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!2048) as u32));
                };
            }
            if self.isPlayer(actor) != 0 {
                self.put_u16(actor + field::Actor_reaction, 17);
                if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
                    self.setActorAction(actor, 91);
                }
            } else {
                self.put_u16(actor + field::Actor_reaction, 1);
                self.blendToIdle(actor, 0, 0);
            }
            if (self.i8(actor + field::Actor_hitCount) as i32) >= 3 {
                self.setRecoveryTimer(
                    actor,
                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        50
                    } else {
                        60
                    }) as i16,
                );
            }
            self.put_i8(actor + field::Actor_hitCount, 0);
            self.put_i16(actor + field::Actor_hitStepTimer, 0);
        }
        if ((self.i16(actor + field::Actor_id) as i32) >= 9000)
            && ((self.i16(actor + field::Actor_id) as i32) <= 9999)
        {
            self.put_u16(actor + field::Actor_reaction, 17);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x8000);
            };
            if !(self.enemyWeaponMode(actor) != 0) {
                self.drawWeapon(actor);
            }
        }
        self.put_u8(actor + field::Actor_preservePosition, 0);
        self.put_i8(actor + field::Actor_resetAtSpawn, 0);
        self.put_u16(
            actor + field::Actor_reactionStep,
            self.put_u16(actor + field::Actor_reactionSubstep, 0),
        );
        self.put_u16(
            actor + field::Actor_attackDecisionStep,
            self.put_u16(actor + field::Actor_movementDecisionStep, 0),
        );
        self.resetActorMovement(actor);
    }
    pub(crate) fn resetPlayerAt(&self, actor: i32, position: i32, yaw: f32) {
        if !((self.u64(actor + field::Actor_actionFlags) & 0x20040000) != 0) {
            self.put_u64(actor + field::Actor_actionFlags, 0);
        }
        if ((self.i16(actor + field::Actor_stance) as i32) == 40)
            || ((self.i16(actor + field::Actor_stance) as i32) == 41)
        {
            self.put_i16(actor + field::Actor_stance, 0);
        }
        {
            let place = (actor + field::Actor_model) + field::ActorModel_state;
            self.put_u32(place, self.u32(place) & ((!128) as u32));
        };
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_x,
            self.put_f32((actor + field::Actor_rotation) + field::Vec4_z, 0.0f32),
        );
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.wrapAngle(yaw),
        );
        self.setModelRotation(
            actor + field::Actor_model,
            actor + field::Actor_rotation,
            actor,
        );
        self.setModelPosition(actor + field::Actor_model, position, actor);
        self.storeVector(actor + field::Actor_position, position);
        self.storeVector(actor + field::Actor_previousPosition, position);
        if !(self.i32(actor + field::Actor_motions) != 0) {
            return;
        }
        if !((self.u64(actor + field::Actor_actionFlags) & 0x20040000) != 0) {
            self.blendToIdle(actor, 0, 0);
        }
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            self.put_f32(
                actor + field::Actor_health,
                self.put_f32(
                    actor + field::Actor_previousHealth,
                    if 1 != 0 {
                        self.f32(actor + field::Actor_maxHealth)
                    } else {
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_health,
                        )
                    },
                ),
            );
            if self.isPlayer(actor) != 0 {
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_previousHealth,
                    self.f32(actor + field::Actor_maxHealth),
                );
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_health,
                    self.f32(actor + field::Actor_maxHealth),
                );
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_maxHealth,
                    self.f32(actor + field::Actor_maxHealth),
                );
            }
            self.showActor(actor);
            self.unregisterNearbyTarget(actor);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!0x10000000) as u32));
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & ((!0x4400000) as u64));
            };
            if !(self.isPlayer(actor) != 0) && ((self.u32(actor + field::Actor_flags) & 2048) != 0)
            {
                self.put_i16(
                    data::roster + field::ActorRoster_activeCount,
                    self.i16(data::roster + field::ActorRoster_activeCount)
                        .wrapping_add(1),
                );
                self.put_i16(
                    data::roster + field::ActorRoster_defeatedCount,
                    self.i16(data::roster + field::ActorRoster_defeatedCount)
                        .wrapping_sub(1),
                );
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!2048) as u32));
                };
            }
            if self.isPlayer(actor) != 0 {
                self.put_u16(actor + field::Actor_reaction, 17);
                if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
                    self.setActorAction(actor, 91);
                }
            } else {
                self.put_u16(actor + field::Actor_reaction, 1);
                self.blendToIdle(actor, 0, 0);
            }
            if (self.i8(actor + field::Actor_hitCount) as i32) >= 3 {
                self.setRecoveryTimer(
                    actor,
                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        50
                    } else {
                        60
                    }) as i16,
                );
            }
            self.put_i8(actor + field::Actor_hitCount, 0);
            self.put_i16(actor + field::Actor_hitStepTimer, 0);
        }
        if ((self.i16(actor + field::Actor_id) as i32) >= 9000)
            && ((self.i16(actor + field::Actor_id) as i32) <= 9999)
        {
            self.put_u16(actor + field::Actor_reaction, 17);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x8000);
            };
            if !(self.enemyWeaponMode(actor) != 0) {
                self.drawWeapon(actor);
            }
        }
        self.put_u8(actor + field::Actor_preservePosition, 0);
        self.put_i8(actor + field::Actor_resetAtSpawn, 0);
        self.put_u16(
            actor + field::Actor_reactionStep,
            self.put_u16(actor + field::Actor_reactionSubstep, 0),
        );
        self.put_u16(
            actor + field::Actor_attackDecisionStep,
            self.put_u16(actor + field::Actor_movementDecisionStep, 0),
        );
        self.resetActorMovement(actor);
        self.resetPlayerView(1, self.i16(actor + field::Actor_slot) as i32);
    }
}
