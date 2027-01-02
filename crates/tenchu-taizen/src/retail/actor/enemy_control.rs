use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn measureTarget(&self, actor: i32) {
        let mut target: i32 = 0;
        if self.i32(actor + field::Actor_target) != 0 {
            target = (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter;
            self.put_f32(
                actor + field::Actor_targetDistance,
                self.squareRoot(
                    self.distanceSquaredXYZ((actor + 80) + field::Actor_collisionCenter, target),
                ),
            );
        }
    }
    pub(crate) fn updateEnemy(&self, task: i32) {
        let mut position: i32 = 0;
        let actor: i32 = task;
        if (((self.u16(data::stageState) as i32) != 13)
            && ((self.u16(data::stageState) as i32) != 14))
            && ((self.u16(data::stageState) as i32) != 17)
        {
            return;
        }
        if ((self.u32(data::missionRules) & 4) != 0) && ((self.u32(data::controlMask) & 64) != 0) {
            self.drawPausedEnemy(task);
            return;
        }
        self.decayEnemyAlert(actor);
        self.pollDetectionEvents(actor);
        self.updateTargetDistances(actor);
        self.checkNearbyPlayers(actor);
        if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
            return;
        }
        if (self.f32(actor + field::Actor_health) >= 1.0f32)
            && !(self.i8(actor + field::Actor_forceHidden) != 0)
        {
            self.recordAwarenessDistances(actor);
        }
        if !(self.updateEnemyVisibility(actor) != 0) {
            return;
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !2048);
        };
        position = actor + field::Actor_previousPosition;
        self.storeVector(position, actor + field::Actor_position);
        self.zeroVector(actor + field::Actor_displacement);
        position = actor + field::Actor_rotation;
        self.storeVector(position, actor + field::Actor_collisionRotation);
        if !(self.checkPlayerRemoval(actor) != 0) {
            if (((!((self.u64(actor + field::Actor_actionFlags) & 512) != 0)
                && !(self.processActorHits(actor) != 0))
                && !(self.checkAilmentAction(actor) != 0))
                && !(self.checkEnemyTerrain15(actor) != 0))
                && !(self.checkItemContact(actor) != 0)
            {
                self.dispatchPlayerInput(actor, -1);
            }
            self.checkAction89(actor);
        }
        self.put_f32(
            actor + field::Actor_moveYaw,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
        );
        if (self.u64(actor + field::Actor_actionFlags) & 0x4000000c020) != 0 {
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & !0x80000000);
            };
        } else if !(((self.u16(data::roster + field::ActorRoster_controlFlags) as i32) & 1) != 0)
            && !((self
                .u32(data::gameFrame)
                .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
                & 7)
                != 0)
        {
            if ((self.u8(actor + field::Actor_faction) as i32) != 1)
                && ((self.u8(actor + field::Actor_faction) as i32) != 0)
            {
                self.put_i32(
                    actor + field::Actor_target,
                    self.i32(
                        data::players + ((self.u8(actor + field::Actor_faction) as i32) - 2) * 4,
                    ),
                );
                self.measureTarget(actor);
                if ((self.u8(self.i32(actor + field::Actor_target) + field::Actor_faction) as i32)
                    != 1)
                    && ((self.u8(self.i32(actor + field::Actor_target) + field::Actor_faction)
                        as i32)
                        != 0)
                {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & !0x80000000);
                    };
                } else {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x80000000);
                    };
                }
            } else {
                self.choosePlayerTarget(actor, 0);
                if self.scanForPlayers(actor + field::Actor_targetDistance, actor) != 0 {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x80000000);
                    };
                } else {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & !0x80000000);
                    };
                }
                self.measureTarget(actor);
            }
        }
        if (self.u16(actor + field::Actor_reaction) as i32) == 17 {
            self.setAlertFlags(
                self.i16(self.i32(actor + field::Actor_target) + field::Actor_slot) as i32,
                self.u8(actor + field::Actor_scoreFlags) as u32,
            );
        }
        self.countPlayerThreat(actor);
        self.put_u32(actor + field::Actor_inputFlags, 0);
        self.put_u32(actor + field::Actor_commands, 0);
        if (self.enemyInRange(actor, 3500.0f32, 1) != 0)
            && !(((self.u16(data::roster + field::ActorRoster_controlFlags) as i32) & 1) != 0)
        {
            self.runEnemyBehavior(actor);
        }
        if (self.u32(data::controlMask) & 4) != 0 {
            self.put_u32(actor + field::Actor_commands, 0);
            self.put_u32(actor + field::Actor_reactionInput, 0);
            self.put_u32(actor + field::Actor_inputFlags, 0);
        }
        self.put_u32(
            actor + field::Actor_recentPresses,
            self.put_u32(
                actor + field::Actor_pressed,
                self.u32(actor + field::Actor_inputFlags),
            ),
        );
        self.recoverActionTimers(actor);
        self.updateActorEffects(actor);
        if (self.i8(actor + field::Actor_behaviorDelay) as i32) > 0 {
            self.put_i8(
                actor + field::Actor_behaviorDelay,
                self.i8(actor + field::Actor_behaviorDelay).wrapping_sub(1),
            );
        }
        self.dispatch(self.i32(actor + field::Actor_updateAction), &[actor as i32]);
        self.advanceMotionTrack(actor);
        self.updateSlide(actor);
        self.advanceActorMotion(actor);
        self.updateBodyCylinder(actor);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!0x3001010) as u32));
        };
        self.clearPlayerContacts(actor);
        if self.enemyInRange(actor, 1000.0f32, 0) != 0 {
            self.resolveEnemyContacts(actor);
        }
        if (self.u16(actor + field::Actor_reaction) != 0)
            && ((self.u32(actor + field::Actor_flags) & 1024) != 0)
        {
            self.updateLookAngles(
                actor,
                (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
            );
        }
        if (self.u64(actor + field::Actor_statusFlags) & 2048) != 0 {
            self.setModelRotation(
                actor + field::Actor_model,
                actor + field::Actor_rotation,
                actor,
            );
        }
        self.checkPlayerFall(actor);
        if (self.u64(actor + field::Actor_statusFlags) & 0x10000000) != 0 {
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) | 1);
            };
            position = (actor + 80) + field::Actor_collisionCenter;
            self.addXYZ(position, position, actor + field::Actor_displacement);
            self.put_f32(
                ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_w,
                1.0f32,
            );
        } else if self.enemyInRange(actor, 3500.0f32, 1) != 0 {
            self.resolveActorMovement(actor);
        }
        self.setModelPosition(
            actor + field::Actor_model,
            (actor + 80) + field::Actor_collisionCenter,
            actor,
        );
        self.updateWeapon(actor);
        if (self.u32((actor + field::Actor_model) + field::ActorModel_state) & 0x20000) != 0 {
            self.updateActorModel(actor + field::Actor_model, 0x3003);
        } else {
            self.updateActorModel(actor + field::Actor_model, 3);
        }
        self.updateAttackLatch(actor);
    }
    pub(crate) fn drawPausedEnemy(&self, task: i32) {
        let actor: i32 = task;
        if !(self.updateEnemyVisibility(actor) != 0) {
            return;
        }
        if !(self.enemyInRange(actor, 3500.0f32, 0) != 0) {
            self.culled_actor(actor + field::Actor_model);
            return;
        }
        self.updateActorModel(actor + field::Actor_model, 3);
    }
    pub(crate) fn waitForMissionMarker(&self, task: i32) {
        let actor: i32 = task;
        match self.u8(actor + field::Actor_missionMarker) as i32 {
            1 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!0x4000) as u32));
                };
                self.put_i32(
                    (actor + field::Actor_task) + field::Task_update,
                    data::updateEnemy,
                );
                self.put_i32(
                    (actor + field::Actor_task) + field::Task_alternate,
                    data::drawPausedEnemy,
                );
                self.showActor(actor);
                if ((self.u8(actor + field::Actor_scoreFlags) as i32) & 4) != 0 {
                    self.countEnemy();
                }
                self.choosePlayerTarget(actor, 0);
                self.scanForPlayers(actor + field::Actor_targetDistance, actor);
                self.turnTowardTarget(actor);
                if (self.u64(actor + field::Actor_statusFlags) & 2048) != 0 {
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                }
            }
            _ => {}
        }
    }
}
