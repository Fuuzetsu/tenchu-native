use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn applyGrabDamage(&self, actor: i32, attacker: i32, damage: f32) {
        self.put_i32(actor + field::Actor_hitOwner, attacker);
        self.applyHitDamage(actor, damage, attacker, 0);
    }
    pub(crate) fn scaledAttackPower(&self, actor: i32, source: i32) -> f32 {
        if !(((self.u16(actor + field::Actor_modifiers) as i32) & 1) != 0) {
            return self.f32(source + field::Actor_attackPower);
        }
        if self.u32(source + field::Actor_hitFlags) == 0x410b {
            return self.f32(source + field::Actor_attackPower) * 0.5f32;
        }
        if (self.i16(source + field::Actor_id) as i32) == 0x2713 {
            return self.f32(source + field::Actor_attackPower) * 0.30000001192092896f32;
        }
        self.f32(source + field::Actor_attackPower) * 0.699999988079071f32
    }
    pub(crate) fn damageGrabVictim(&self, actor: i32, damage: f32) {
        if self.i32(actor + field::Actor_attacker) != 0 {
            self.put_u32(
                self.i32(actor + field::Actor_attacker) + field::Actor_hitFlags,
                1,
            );
            self.put_f32(
                self.i32(actor + field::Actor_attacker) + field::Actor_attackPower,
                damage,
            );
            self.applyGrabDamage(
                actor,
                self.i32(actor + field::Actor_attacker),
                self.scaledAttackPower(actor, self.i32(actor + field::Actor_attacker)),
            );
            if !(self.isPlayer(actor) != 0) {
                self.showActorDamage(actor);
            }
        }
    }
    pub(crate) fn showActorDamage(&self, actor: i32) {
        let mut flags: i32 = 0;
        let alive: i32 = if self.f32(actor + field::Actor_health) < 1.0f32 {
            0
        } else {
            1
        };
        if ((self.u8(actor + field::Actor_damageFlags) as i32) & 32) != 0 {
            return;
        }
        if self.actorAilments(actor) != 0 {
            flags = flags | 32;
        }
        self.showDamage(actor, alive, flags);
    }
    pub(crate) fn reportDamage(&self, actor: i32, source: i32, recordSource: i32) {
        if self.isLocalPlayer(actor) != 0 {
            self.put_f32(
                ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_previousHealth,
                self.f32(actor + field::Actor_previousHealth),
            );
            self.put_f32(
                ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_health,
                self.f32(actor + field::Actor_health),
            );
        } else {
            self.showActorDamage(actor);
        }
        if recordSource != 0 {
            self.rememberDamageSource(actor, source);
        }
    }
    pub(crate) fn rollKillBonus(&self, chance: i32) -> i32 {
        let mut bonus: i32 = 0;
        let roll: i32 = self.randomBelow(100);
        if roll <= (chance + self.i32(data::bonusChance)) {
            bonus = 0;
            self.put_i32(data::bonusChance, 0);
            if (self.i16(data::stageNumber) as i32) <= 5 {
                bonus = 1;
            } else if (self.i16(data::stageNumber) as i32) <= 11 {
                bonus = 2;
            } else if (self.i16(data::stageNumber) as i32) <= 17 {
                bonus = 3;
            }
        } else {
            {
                let place = data::bonusChance;
                self.put_i32(place, self.i32(place) + 5);
            };
            if self.i32(data::bonusChance) > 40 {
                self.put_i32(data::bonusChance, 40);
            }
            return 0;
        }
        bonus
    }
    pub(crate) fn stageIndex(&self) -> i32 {
        if (self.i16(data::stageNumber) as i32) >= 99 {
            return (self.i16(data::stageNumber) as i32) - 80;
        }
        if (self.i16(data::stageNumber) as i32) == 20 {
            return 18;
        }
        self.i16(data::stageNumber) as i32
    }
    pub(crate) fn startStagger(&self, actor: i32, attacker: i32) {
        self.put_i32(actor + field::Actor_attacker, attacker);
        self.put_i32(actor + field::Actor_victim, actor);
        self.put_i32(actor + field::Actor_hitOwner, attacker);
        self.put_f32(attacker + field::Actor_attackPower, 0.0f32);
        match self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_model) as i32 {
            44 | 45 => {
                self.triggerHitReaction(actor, attacker, 8256);
                self.playSoundAtActor(39, actor);
            }
            _ => {
                if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                    self.triggerHitReaction(actor, attacker, 8384);
                    self.playSoundAtActor(39, actor);
                } else {
                    self.setActorAction(actor, 31);
                }
            }
        }
        self.setActorMode(actor, 6);
    }
    pub(crate) fn escapeFromGrab(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                if (self.f32(actor + field::Actor_health) < 1.0f32)
                    && !((self.u64(actor + field::Actor_actionFlags) & 0x8000) != 0)
                {
                    self.setActorAction(actor, 32);
                    self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                    return;
                }
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                if self.isPlayer(actor) != 0 {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 512);
                    };
                }
                self.put_u64(actor + field::Actor_actionFlags, 0);
                self.playMotion(actor, 192, 4);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!512) as u64));
                    };
                    self.returnToIdle(actor, 13);
                    return;
                }
            }
            _ => {}
        }
    }
    pub(crate) fn recoverFailedGrab(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_u64(actor + field::Actor_actionFlags, 0);
                self.playMotion(actor, 193, 4);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.returnToIdle(actor, 13);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn recoverFromHit(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_u64(actor + field::Actor_actionFlags, 0x200000);
                self.put_i16(actor + field::Actor_stance, 0);
                self.playMotion(actor, 15, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & ((!0x200000) as u64));
                    };
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn staggerBack(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_u64(actor + field::Actor_actionFlags, 0);
                self.put_i16(actor + field::Actor_stance, 0);
                self.playMotion(actor, 17, 0);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_f32(actor + field::Actor_slideSpeed, -13.0f32);
                self.playSoundAtActor(39, actor);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & ((!0x200000) as u64));
                    };
                    self.blendToIdle(actor, 8, 8);
                    self.setEscapeBonus(
                        actor,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            20
                        } else {
                            25
                        }) as i16,
                    );
                }
            }
            _ => {}
        }
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_slideSpeed),
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(place, self.f32(place) * 0.800000011920929f32);
        };
    }
    pub(crate) fn recoverAction49(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 10);
                self.put_u64(actor + field::Actor_actionFlags, 0);
                self.put_i16(actor + field::Actor_stance, 0);
                self.playMotion(actor, 70, 0);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.returnToIdle(actor, 26);
                    self.setEscapeBonus(
                        actor,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            20
                        } else {
                            25
                        }) as i16,
                    );
                }
            }
            _ => {}
        }
    }
    pub(crate) fn countDefeat(&self, actor: i32) {
        self.put_i16(
            data::roster + field::ActorRoster_activeCount,
            self.i16(data::roster + field::ActorRoster_activeCount)
                .wrapping_sub(1),
        );
        self.put_i16(
            data::roster + field::ActorRoster_defeatedCount,
            self.i16(data::roster + field::ActorRoster_defeatedCount)
                .wrapping_add(1),
        );
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 2048);
        };
    }
    pub(crate) fn enterDefeatedState(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_u16(actor + field::Actor_reaction, 1);
                self.put_i16(actor + field::Actor_actionSubstep, 0);
                self.startFall(
                    actor,
                    self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                    self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                );
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_y, 1.0f32);
                if !(self.isPlayer(actor) != 0)
                    && !((self.u32(actor + field::Actor_flags) & 2048) != 0)
                {
                    self.countDefeat(actor);
                }
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                self.hideActor(actor);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                self.updateDefeatedActor(actor);
            }
            _ => {}
        }
    }
    pub(crate) fn applyHitStop(&self, actor: i32, attacker: i32) {
        if actor != 0 {
            self.put_u16((actor + field::Actor_model) + field::ActorModel_hitStop, 4);
        }
        if (attacker != 0)
            && ((((self.i16(attacker + field::Actor_id) as i32) >= 1)
                && ((self.i16(attacker + field::Actor_id) as i32) < 10))
                || (((self.i16(attacker + field::Actor_id) as i32) >= 1000)
                    && ((self.i16(attacker + field::Actor_id) as i32) <= 9999)))
        {
            self.put_u16(
                (attacker + field::Actor_model) + field::ActorModel_hitStop,
                4,
            );
        }
    }
    pub(crate) fn beginHitMotion(
        &self,
        actor: i32,
        motion: i32,
        blend: i32,
        sound: i32,
        joint: i32,
    ) {
        if (self.u32(actor + field::Actor_receivedHitFlags) & 0x40000) != 0 {
            self.applyAilment(actor, 20, 0, 2, self.i32(actor + field::Actor_hitOwner));
        }
        if motion > -1 {
            self.playMotion(actor, motion, blend);
        }
        if !(self.isPlayer(actor) != 0) {
            self.showActorDamage(actor);
        }
        if sound > -1 {
            self.playProfileSound(actor, sound);
        }
        if self.f32((actor + field::Actor_rotation) + field::Vec4_x) != 0.0f32 {
            self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 2048);
            };
        }
        self.spawnHitEffect(actor, joint);
    }
    pub(crate) fn waterHit(&self, actor: i32) {
        let mut attacker: i32 = 0;
        let mut sound: i32 = 0;
        let mut joint: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 10);
                self.put_u64(actor + field::Actor_actionFlags, 0x20000000 | 1024);
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x8000100);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!64) as u32));
                };
                self.put_i16(actor + field::Actor_hitStepTimer, 0);
                self.put_i16(
                    actor + field::Actor_recoveryTimer,
                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        1
                    } else {
                        2
                    }) as i16,
                );
                attacker = self.i32(actor + field::Actor_hitOwner);
                self.alertOnAttack(actor, attacker, actor + field::Actor_position);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 8);
                };
                joint = 1;
                sound = if (!self.u32(actor + field::Actor_receivedHitFlags) & 4096) != 0 {
                    21
                } else {
                    22
                };
                self.beginHitMotion(actor, 206, 0, sound, joint);
                self.applyHitStop(actor, attacker);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
                self.put_i16(actor + field::Actor_actionSubstep, 1);
            }
            1 | 2 => {
                if self.motionEnded(actor) != 0 {
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        self.put_u64(actor + field::Actor_actionFlags, 0x20008000);
                        self.hideActor(actor);
                        self.playMotion(actor, 207, 0);
                        if (self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0 {
                            self.playProfileSound(actor, 20);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x400000);
                            };
                        }
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 3);
                        return;
                    } else {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !1024);
                        };
                        self.setActorAction(actor, 91);
                        return;
                    }
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 208, 0);
                    self.put_i16(actor + field::Actor_actionStep, 4);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                }
            }
            4 => {
                self.updateDefeatedActor(actor);
            }
            _ => {}
        }
    }
    pub(crate) fn enterLaunch(&self, actor: i32) {
        self.setActorMode(actor, 10);
        self.put_u64(actor + field::Actor_actionFlags, 0x800404);
        self.put_i16(actor + field::Actor_stance, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x80001c8);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x800018);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.put_f32(
            actor + field::Actor_slideAngle,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
        );
        self.put_f32(actor + field::Actor_slideSpeed, 0.0f32);
        self.put_f32(actor + field::Actor_velocityY, 7.699999809265137f32);
        self.alertOnAttack(actor, 0, actor + field::Actor_position);
        if self.isPlayer(actor) != 0 {
            self.emitNoise(actor + field::Actor_position, (2500 * 2500) as f32, 2, 7);
        }
    }
    pub(crate) fn trackLaunchHit(&self, actor: i32, attacker: i32) {
        if attacker != 0 {
            if (self.i16(attacker + field::Actor_id) as i32) == 0x2788 {
                self.put_i16(
                    actor + field::Actor_hitStepTimer,
                    self.i16(actor + field::Actor_hitStepTimer).wrapping_add(1),
                );
            }
        } else {
            self.put_i16(actor + field::Actor_hitStepTimer, 0);
        }
    }
    pub(crate) fn setLaunchVelocity(&self, actor: i32, preset: i32) {
        self.put_f32(
            actor + field::Actor_velocityY,
            self.f32((data::fallPresets + preset * 16) + field::FallPreset_lift),
        );
        self.put_f32(
            actor + field::Actor_gravity,
            self.f32((data::fallPresets + preset * 16) + field::FallPreset_gravity),
        );
        self.put_f32(
            actor + field::Actor_slideSpeed,
            self.f32((data::fallPresets + preset * 16) + field::FallPreset_speed),
        );
        self.put_f32(
            actor + field::Actor_slideDecay,
            self.f32((data::fallPresets + preset * 16) + field::FallPreset_decay),
        );
    }
    pub(crate) fn launchHit(&self, actor: i32) {
        let mut sound: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 1028);
                self.trackLaunchHit(actor, attacker);
                self.enterLaunch(actor);
                self.put_i16(actor + field::Actor_stance, 8);
                sound = if (!self.u32(attacker + field::Actor_hitFlags) & 4096) != 0 {
                    21
                } else {
                    22
                };
                self.put_i16(actor + field::Actor_releaseMotion, 45);
                self.put_i16(actor + field::Actor_downMotion, 63);
                self.put_i16(actor + field::Actor_riseMotion, 64);
                self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                self.put_i8(actor + field::Actor_knockdownPhase, 1);
                self.put_i8(actor + field::Actor_knockdownStep, 0);
                self.setLaunchVelocity(actor, 26);
                self.put_f32(
                    actor + field::Actor_slideAngle,
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 8);
                };
                self.beginHitMotion(actor, 223, 10, sound, 1);
                self.applyHitStop(actor, attacker);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            _ => {}
        }
    }
    pub(crate) fn fatalHit(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut camera: i32 = 0;
        let mut ready: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 6);
                    self.put_u16(actor + field::Actor_reaction, 1);
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800008);
                    };
                    self.clearAilments(actor);
                    self.put_i32(actor + field::Actor_attacker, actor);
                    self.put_i32(actor + field::Actor_victim, actor);
                    if ((self.u32(actor + field::Actor_receivedHitFlags) & 63) == 15)
                        && ((self.u32(actor + field::Actor_receivedHitFlags) & 0x40000) != 0)
                    {
                        motion = 27;
                        camera = 37;
                    } else {
                        if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                            if (self.nextRandom() & 1) != 0 {
                                motion = 20;
                                camera = 35;
                            } else {
                                motion = 21;
                                camera = 36;
                            }
                        } else {
                            motion = 19;
                            camera = 34;
                        }
                        self.spawnHitEffect(actor, 1);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x40000);
                        };
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if !((self.u64(actor + field::Actor_actionFlags) & 0x8020) != 0) {
                        if !(self.isPlayer(actor) != 0)
                            && !((self.u32(actor + field::Actor_flags) & 2048) != 0)
                        {
                            self.countDefeat(actor);
                        }
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0) {
                            if ((self.i16(actor + field::Actor_id) as i32) >= 9000)
                                && ((self.i16(actor + field::Actor_id) as i32) <= 9500)
                            {
                                if (self.i32(actor + field::Actor_target) != 0)
                                    && (self.f32(
                                        self.i32(actor + field::Actor_target) + field::Actor_health,
                                    ) >= 1.0f32)
                                {
                                    self.playProfileSound(actor, 20);
                                }
                            } else {
                                self.playProfileSound(actor, 20);
                            }
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x400000);
                            };
                        }
                    }
                    self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                    self.put_u16(actor + field::Actor_reaction, 0);
                    self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_state;
                        self.put_u32(place, self.u32(place) | 0x80080);
                    };
                    if self.isPlayer(actor) != 0 {
                        self.startKillCamera(actor, 0, camera);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x800000);
                        };
                    } else {
                        self.showActorDamage(actor);
                    }
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    self.playMotion(actor, motion, 2);
                    self.applyHitStop(actor, attacker);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    ready = !((self.u32((actor + field::Actor_model) + field::ActorModel_flags)
                        & 64)
                        != 0) as i32;
                    if !(ready != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !(self.isPlayer(actor) != 0) {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.5f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        self.hideActor(actor);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.updateDefeatedActor(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn playBlockSound(&self, actor: i32) {
        let mut sound: i32 = -1;
        match self.u32(actor + field::Actor_receivedHitFlags) & 63 {
            1 | 2 => sound = 38,
            3 | 4 | 5 | 6 | 7 | 8 | 9 => sound = 41,
            10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 => {}
            _ => {}
        }
        if sound != -1 {
            self.playSoundAtActor((sound as u16) as u32, actor);
        }
    }
    pub(crate) fn enterHitState(&self, actor: i32) {
        self.setActorMode(actor, 10);
        self.put_u64(actor + field::Actor_actionFlags, 1024);
        self.put_i16(actor + field::Actor_stance, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x8000100);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!64) as u32));
        };
        self.put_i16(actor + field::Actor_hitStepTimer, 0);
        self.put_i16(
            actor + field::Actor_recoveryTimer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                1
            } else {
                2
            }) as i16,
        );
        self.alertOnAttack(actor, 0, actor + field::Actor_position);
        if self.isPlayer(actor) != 0 {
            self.emitNoise(actor + field::Actor_position, (2500 * 2500) as f32, 2, 7);
        }
    }
    pub(crate) fn finishHitState(&self, actor: i32, attacker: i32, recovery: i32) {
        self.returnToIdle(actor, recovery);
        self.alertOnAttack(actor, attacker, actor + field::Actor_position);
        self.setEscapeBonus(
            actor,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                20
            } else {
                25
            }) as i16,
        );
    }
    pub(crate) fn chooseHitReaction(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        let mut joint: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let mut light: i32 = 0;
        let mut side: i32 = 0;
        let source: i32 = self.i32(actor + field::Actor_hitOwner);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 8);
        };
        light = (!self.u32(actor + field::Actor_receivedHitFlags) & 4096) as i32;
        sound = if light != 0 { 21 } else { 22 };
        self.put_f32(actor + field::Actor_slideSpeed, 0.0f32);
        self.put_f32(actor + field::Actor_slideDecay, 0.8700000047683716f32);
        if (self.u32(actor + field::Actor_receivedHitFlags) & 63) == 14 {
            joint = 2;
            motion = 29;
            self.put_i16(actor + field::Actor_hitRecovery, 20);
        } else {
            if (self.f32((actor + field::Actor_position) + field::Vec4_y) - 50.0f32)
                < self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_y)
            {
                side = 1;
            }
            if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                side = side | 2;
            }
            match side {
                2 => {
                    joint = 20;
                    motion = if light != 0 { 32 } else { 35 };
                    self.put_i16(
                        actor + field::Actor_hitRecovery,
                        (if light != 0 { 15 } else { 18 }) as i16,
                    );
                    speed = -9.0f32;
                    self.put_f32(actor + field::Actor_slideSpeed, speed);
                }
                3 => {
                    joint = 9;
                    motion = if light != 0 { 31 } else { 34 };
                    self.put_i16(
                        actor + field::Actor_hitRecovery,
                        (if light != 0 { 14 } else { 17 }) as i16,
                    );
                    speed = -9.0f32;
                    self.put_f32(actor + field::Actor_slideSpeed, speed);
                }
                _ => {
                    joint = 9;
                    motion = if light != 0 { 33 } else { 36 };
                    self.put_i16(
                        actor + field::Actor_hitRecovery,
                        (if light != 0 { 16 } else { 19 }) as i16,
                    );
                    speed = 9.0f32;
                    self.put_f32(actor + field::Actor_slideSpeed, speed);
                }
            }
        }
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.beginHitMotion(actor, motion, 0, sound, joint);
        self.startSlide(
            actor,
            self.f32(actor + field::Actor_slideSpeed),
            self.f32(actor + field::Actor_slideDecay),
            0.0f32,
        );
    }
    pub(crate) fn normalHit(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.enterHitState(actor);
                    self.chooseHitReaction(actor);
                    self.applyHitStop(actor, attacker);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 1);
                    break 'cases1;
                }
                1 => {
                    if self.isPlayer(actor) != 0 {
                        match self.i16(actor + field::Actor_actionSubstep) as i32 {
                            0 => {
                                self.chooseHitReaction(actor);
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                            }
                            _ => {}
                        }
                    } else if (self.i16(actor + field::Actor_recoveryTimer) as i32) <= 0 {
                        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) | 0x80000000);
                            };
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !1024);
                        };
                        self.finishHitState(
                            actor,
                            attacker,
                            self.i16(actor + field::Actor_hitRecovery) as i32,
                        );
                        return;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn hitAction40(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.enterHitState(actor);
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 0x8000000000);
                };
                self.beginHitMotion(actor, 29, 0, 21, 2);
                self.applyHitStop(actor, attacker);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !1024);
                    };
                    self.finishHitState(actor, attacker, 20);
                    return;
                }
            }
            _ => {}
        }
    }
    pub(crate) fn hitWhileDown(&self, actor: i32) {
        let mut sound: i32 = 0;
        let mut motion: i32 = 0;
        let mut light: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 10);
                self.alertOnAttack(actor, attacker, actor + field::Actor_position);
                if self.f32(actor + field::Actor_health) < 1.0f32 {
                    sound = -1;
                } else {
                    light = (!self.u32(actor + field::Actor_receivedHitFlags) & 4096) as i32;
                    sound = if light != 0 { 21 } else { 22 };
                }
                if !(self.i8(actor + field::Actor_knockdownPhase) != 0) {
                    motion = 65;
                    self.put_i16(actor + field::Actor_riseMotion, 62);
                } else {
                    motion = 66;
                    self.put_i16(actor + field::Actor_riseMotion, 64);
                }
                self.beginHitMotion(actor, motion, 0, sound, 1);
                self.applyHitStop(actor, attacker);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x800000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
                self.put_i16(actor + field::Actor_actionSubstep, 0);
                self.put_i16(actor + field::Actor_actionTimer, 0);
                return;
            }
            1 => {
                self.updateKnockdown(actor);
            }
            _ => {}
        }
    }
    pub(crate) fn fallenAction(&self, actor: i32) {}
    pub(crate) fn recordFallDeath(&self, actor: i32) {
        if !((self.u64(actor + field::Actor_statusFlags) & 0x100000000) != 0) {
            if (self.i16(actor + field::Actor_id) as i32) == 100 {
                self.recordOtherCivilianDeath();
            } else if !(((self.u8(actor + field::Actor_scoreFlags) as i32) & 1) != 0) {
                self.recordOtherEnemyDeath();
            }
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 0x100000000);
            };
        }
    }
    pub(crate) fn checkPlayerFall(&self, actor: i32) -> i32 {
        if !(self.u8(actor + field::Actor_preservePosition) != 0) {
            return 0;
        }
        if self.isPlayer(actor) != 0 {
            self.stopKillCamera(actor, 0x20000000);
        }
        self.put_i16(actor + field::Actor_stance, 24);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x10800010);
        };
        self.put_u64(actor + field::Actor_actionFlags, 0x8004);
        self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
        self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) < 20.0f32 {
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_y, 20.0f32);
        }
        if (self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
            - self.f32(actor + field::Actor_resumeHeight))
            > 800.0f32
        {
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_y, 0.0f32);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000000);
            };
            self.put_i8(actor + field::Actor_resetAtSpawn, 1);
            if self.f32(actor + field::Actor_health) >= 1.0f32 {
                self.put_i32(actor + field::Actor_victim, actor);
                self.put_i32(actor + field::Actor_hitOwner, actor);
                self.put_i32(actor + field::Actor_attacker, actor);
            }
            if (self.f32(actor + field::Actor_health) >= 1.0f32)
                && !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0)
            {
                self.playProfileSound(actor, 20);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x400000);
                };
            }
            self.put_f32(
                actor + field::Actor_previousHealth,
                self.f32(actor + field::Actor_health),
            );
            self.put_f32(actor + field::Actor_health, 0.0f32);
            if self.isLocalPlayer(actor) != 0 {
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_previousHealth,
                    self.f32(actor + field::Actor_previousHealth),
                );
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_health,
                    self.f32(actor + field::Actor_health),
                );
            } else {
                if !(self.isPlayer(actor) != 0) {
                    self.showActorDamage(actor);
                }
                self.recordFallDeath(actor);
            }
            self.put_u16(actor + field::Actor_reaction, 0);
            self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
            {
                let place = (actor + field::Actor_model) + field::ActorModel_state;
                self.put_u32(place, self.u32(place) | 128);
            };
            self.put_u64(actor + field::Actor_actionFlags, 36);
            if !(self.isPlayer(actor) != 0) && !((self.u32(actor + field::Actor_flags) & 2048) != 0)
            {
                self.countDefeat(actor);
            }
            self.put_i32(actor + field::Actor_updateAction, data::fallenAction);
            self.put_i16(actor + field::Actor_killFrame, 0);
        }
        1
    }
    pub(crate) fn setDownMotions(
        &self,
        actor: i32,
        hit: i16,
        land: i16,
        down: i16,
        rise: i16,
        phase: i32,
    ) {
        self.put_i16(actor + field::Actor_finishMotion, hit);
        self.put_i16(actor + field::Actor_releaseMotion, land);
        self.put_i16(actor + field::Actor_downMotion, down);
        self.put_i16(actor + field::Actor_riseMotion, rise);
        self.put_i8(actor + field::Actor_knockdownPhase, phase as i8);
    }
    pub(crate) fn turnFromHit(&self, actor: i32, origin: i32) {
        let mut yaw: f32 = self.yawBetween(origin, actor + field::Actor_position);
        if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
            yaw = self.wrapAngle(yaw);
        } else {
            yaw = self.wrapAngle(3.1415927410125732f32 + yaw)
        }
        self.setActorYaw(actor, yaw);
    }
    pub(crate) fn continueLaunch(&self, actor: i32) {
        if self.motionEnded(actor) != 0 {
            self.playMotion(actor, self.i16(actor + field::Actor_finishMotion) as i32, 0);
            self.put_i16(
                actor + field::Actor_actionStep,
                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
            );
        }
    }
    pub(crate) fn knockBack(&self, actor: i32) {
        let mut sound: i32 = 0;
        let mut joint: i32 = 0;
        let mut motion: i32 = 0;
        let mut light: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut side: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_actionStep, 2);
                joint = 1;
                self.enterLaunch(actor);
                if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                    side = side.wrapping_add(1);
                }
                light = (!self.u32(actor + field::Actor_receivedHitFlags) & 4096) as i32;
                sound = if light != 0 { 21 } else { 22 };
                self.trackLaunchHit(actor, attacker);
                match side {
                    1 => {
                        if !(light != 0) {
                            motion = 40;
                            self.setDownMotions(actor, 41, 42, 61, 62, 0);
                            self.setLaunchVelocity(actor, 2);
                        } else {
                            motion = 40;
                            self.setDownMotions(actor, 41, 42, 61, 62, 0);
                            self.setLaunchVelocity(actor, 3);
                        }
                        self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                    }
                    _ => {
                        if !(light != 0) {
                            motion = 43;
                            self.setDownMotions(actor, 44, 45, 63, 64, 1);
                            self.setLaunchVelocity(actor, 0);
                        } else {
                            motion = 43;
                            self.setDownMotions(actor, 44, 45, 63, 64, 1);
                            self.setLaunchVelocity(actor, 1);
                        }
                        self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                    }
                }
                self.turnFromHit(actor, actor + field::Actor_hitPosition);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 8);
                };
                if (self.i16(actor + field::Actor_actionStep) as i32) == 2 {
                    self.beginHitMotion(
                        actor,
                        self.i16(actor + field::Actor_finishMotion) as i32,
                        0,
                        sound,
                        joint,
                    );
                } else {
                    self.beginHitMotion(actor, motion, 0, sound, joint);
                }
                self.applyHitStop(actor, attacker);
                self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                self.put_i8(actor + field::Actor_knockdownStep, 0);
                self.put_f32(
                    actor + field::Actor_slideAngle,
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
            }
            1 => {
                self.continueLaunch(actor);
            }
            2 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            _ => {}
        }
    }
    pub(crate) fn tumbleHit(&self, actor: i32) {
        let mut sound: i32 = 0;
        let mut joint: i32 = 0;
        let mut motion: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut side: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(
                    actor + field::Actor_actionStep,
                    (if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        2
                    } else {
                        1
                    }) as i16,
                );
                joint = 1;
                self.trackLaunchHit(actor, attacker);
                self.enterLaunch(actor);
                if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                    side = side.wrapping_add(1);
                }
                sound = 22;
                match side {
                    1 => {
                        motion = 46;
                        self.setDownMotions(actor, 47, 48, 63, 64, 1);
                        self.put_i32(
                            actor + field::Actor_updateKnockdown,
                            data::advanceTumblingHit,
                        );
                        self.setLaunchVelocity(actor, 6);
                    }
                    _ => {
                        motion = 46;
                        self.setDownMotions(actor, 47, 48, 63, 64, 1);
                        self.put_i32(
                            actor + field::Actor_updateKnockdown,
                            data::advanceTumblingHit,
                        );
                        self.setLaunchVelocity(actor, 5);
                    }
                }
                self.turnFromHit(actor, (attacker + 80) + field::Actor_collisionCenter);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 8);
                };
                if (self.i16(actor + field::Actor_actionStep) as i32) == 2 {
                    self.beginHitMotion(
                        actor,
                        self.i16(actor + field::Actor_finishMotion) as i32,
                        0,
                        sound,
                        joint,
                    );
                    self.put_f32(
                        ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                        self.f32((actor + field::Actor_position) + field::Vec4_y),
                    );
                } else {
                    self.beginHitMotion(actor, motion, 0, sound, joint);
                }
                self.applyHitStop(actor, attacker);
                self.put_i8(actor + field::Actor_knockdownStep, 0);
            }
            1 => {
                self.continueLaunch(actor);
            }
            2 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            _ => {}
        }
    }
    pub(crate) fn staggerHit(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        let mut joint: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut side: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.enterHitState(actor);
                sound = 22;
                if (self.f32((actor + field::Actor_position) + field::Vec4_y) - 50.0f32)
                    < self.f32(((attacker + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                {
                    side = 1;
                }
                if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                    side = side | 2;
                }
                match side {
                    2 => {
                        joint = 20;
                        motion = 35;
                    }
                    3 => {
                        joint = 9;
                        motion = 34;
                    }
                    _ => {
                        joint = 9;
                        motion = 36;
                    }
                }
                self.beginHitMotion(actor, motion, 0, sound, joint);
                self.put_i16(
                    actor + field::Actor_actionTimer,
                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        4
                    } else {
                        5
                    }) as i16,
                );
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if ({
                    let place = actor + field::Actor_actionTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0
                {
                    if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x80000000);
                        };
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 28, 6);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !1024);
                    };
                    self.finishHitState(actor, attacker, 21);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn stunHit(&self, actor: i32) {
        let mut frames: i16 = 0;
        let mut delay: i16 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 10);
                self.enterHitState(actor);
                delay = 0;
                self.put_i16(actor + field::Actor_recoveryTimer, delay);
                self.beginHitMotion(actor, 225, 4, 21, 23);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x800000);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
                self.put_i8(actor + field::Actor_knockdownStep, 0);
                self.put_i16(
                    actor + field::Actor_actionTimer,
                    ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        50
                    } else {
                        60
                    }) * 3) as i16,
                );
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.isPlayer(actor) != 0 {
                    frames = (if self.u32(actor + field::Actor_pressed) != 0 {
                        5
                    } else {
                        1
                    }) as i16;
                    {
                        let place = actor + field::Actor_actionTimer;
                        self.put_i16(place, ((self.i16(place) as i32) - (frames as i32)) as i16);
                    };
                } else {
                    {
                        let place = actor + field::Actor_actionTimer;
                        self.put_i16(place, ((self.i16(place) as i32) - 2) as i16);
                    };
                }
                if (({
                    let place = actor + field::Actor_knockdownStep;
                    let prior_value = self.i8(place);
                    let changed = self.put_i8(place, prior_value.wrapping_add(1));
                    changed
                } as i32)
                    % (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        85
                    } else {
                        100
                    }))
                    == 0
                {
                    self.playProfileSound(actor, 21);
                }
                if (self.i16(actor + field::Actor_actionTimer) as i32) <= 0 {
                    self.playMotion(actor, 226, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn beginAirReaction(&self, actor: i32) {
        self.setActorMode(actor, 10);
        self.put_i16(actor + field::Actor_stance, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x80001e0);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x800018);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.alertOnAttack(actor, 0, actor + field::Actor_position);
        if self.isPlayer(actor) != 0 {
            self.emitNoise(actor + field::Actor_position, (2500 * 2500) as f32, 2, 7);
        }
    }
    pub(crate) fn longLaunch(&self, attacker: i32) -> i32 {
        if (attacker != 0)
            && (((self.u16(self.i32(attacker + field::Actor_profile) + field::ActorProfile_id)
                as i32)
                == 2)
                || ((self.u16(self.i32(attacker + field::Actor_profile) + field::ActorProfile_id)
                    as i32)
                    == 29))
        {
            return 1;
        }
        0
    }
    pub(crate) fn continueAirReaction(&self, actor: i32) {
        if self.motionEnded(actor) != 0 {
            self.playMotion(actor, self.i16(actor + field::Actor_finishMotion) as i32, 3);
            self.put_i16(
                actor + field::Actor_actionStep,
                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
            );
        }
    }
    pub(crate) fn slidingHit(&self, actor: i32) {
        let mut sound: i32 = 0;
        let mut motion: i32 = 0;
        let mut preset: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_stance, 0);
                self.beginAirReaction(actor);
                self.trackLaunchHit(actor, attacker);
                if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                    motion = 40;
                    self.setDownMotions(actor, 41, 42, 61, 62, 0);
                    if self.longLaunch(attacker) != 0 {
                        preset = 18;
                    } else {
                        preset = 16
                    }
                } else {
                    motion = 43;
                    self.setDownMotions(actor, 44, 45, 63, 64, 1);
                    if self.longLaunch(attacker) != 0 {
                        preset = 17;
                    } else {
                        preset = 15
                    }
                }
                self.put_i32(
                    actor + field::Actor_updateKnockdown,
                    data::advanceSlidingFall,
                );
                self.put_i16(actor + field::Actor_actionTimer, 0);
                if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                    motion = self.i16(actor + field::Actor_finishMotion) as i32;
                    self.put_i16(actor + field::Actor_actionStep, 2);
                } else {
                    self.put_i16(actor + field::Actor_actionStep, 1);
                }
                self.put_u64(actor + field::Actor_actionFlags, 0x800c04);
                self.turnFromHit(actor, actor + field::Actor_hitPosition);
                self.put_i8(actor + field::Actor_knockdownStep, 0);
                self.setLaunchVelocity(actor, preset);
                sound = 22;
                self.beginHitMotion(actor, motion, 0, sound, 1);
                self.applyHitStop(actor, attacker);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
            }
            1 => {
                self.continueAirReaction(actor);
            }
            2 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            _ => {}
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x800000);
        };
    }
    pub(crate) fn pullHit(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut preset: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_stance, 0);
                self.beginAirReaction(actor);
                self.trackLaunchHit(actor, attacker);
                self.put_f32(
                    actor + field::Actor_hitYaw,
                    self.facingOffset(
                        self.f32(((attacker + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                            - self.f32((actor + field::Actor_position) + field::Vec4_x),
                        self.f32(((attacker + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                            - self.f32((actor + field::Actor_position) + field::Vec4_z),
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    ),
                );
                self.put_f32(
                    actor + field::Actor_hitYaw,
                    self.wrapAngle(self.f32(actor + field::Actor_hitYaw)),
                );
                if (self.f32(actor + field::Actor_hitYaw) >= -1.5707963705062866f32)
                    && (self.f32(actor + field::Actor_hitYaw) <= 1.5707963705062866f32)
                {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x40000000);
                    };
                } else {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x40000000) as u32));
                    };
                }
                if !((self.u32(actor + field::Actor_flags) & 0x40000000) != 0) {
                    motion = 40;
                    self.setDownMotions(actor, 41, 42, 61, 62, 0);
                    preset = 20;
                } else {
                    motion = 43;
                    self.setDownMotions(actor, 44, 45, 63, 64, 1);
                    preset = 19;
                }
                self.put_f32(
                    actor + field::Actor_velocityY,
                    self.f32((data::fallPresets + preset * 16) + field::FallPreset_lift),
                );
                self.put_i32(actor + field::Actor_updateKnockdown, data::advancePullHit);
                if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                    motion = self.i16(actor + field::Actor_finishMotion) as i32;
                    self.put_i16(actor + field::Actor_actionStep, 2);
                } else {
                    self.put_i16(actor + field::Actor_actionStep, 1);
                }
                self.put_u64(actor + field::Actor_actionFlags, 0x801404);
                self.put_f32(
                    actor + field::Actor_dropYaw,
                    self.yawBetween(
                        (attacker + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_position,
                    ),
                );
                if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                    yaw = self.wrapAngle(self.f32(actor + field::Actor_dropYaw));
                } else {
                    yaw = self
                        .wrapAngle(3.1415927410125732f32 + self.f32(actor + field::Actor_dropYaw))
                }
                self.setActorYaw(actor, yaw);
                self.setPullArc(actor);
                self.beginHitMotion(actor, motion, 0, 22, 1);
                self.applyHitStop(actor, attacker);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i8(actor + field::Actor_knockdownStep, 0);
            }
            1 => {
                self.continueAirReaction(actor);
            }
            2 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            _ => {}
        }
    }
    pub(crate) fn repeatingLaunchHit(&self, actor: i32) {
        let mut sound: i32 = 0;
        let mut motion: i32 = 0;
        let mut blend: i32 = 0;
        let mut preset: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        let mut direction: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 0x800c04);
                distance = self.distanceSquaredXZ(
                    actor + field::Actor_position,
                    (attacker + 80) + field::Actor_collisionCenter,
                );
                radius = self.f32((attacker + 80) + field::Actor_radius)
                    + self.f32((actor + 80) + field::Actor_radius);
                distance = distance - (radius * radius);
                if !(self.i16(actor + field::Actor_hitStepTimer) != 0) {
                    self.beginAirReaction(actor);
                    if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                        motion = 52;
                        preset = if distance < 16000.0f32 { 9 } else { 10 };
                        self.put_i32(
                            actor + field::Actor_updateKnockdown,
                            data::advanceFrontLaunch,
                        );
                    } else {
                        motion = 53;
                        preset = if distance < 16000.0f32 { 7 } else { 8 };
                        self.put_i32(
                            actor + field::Actor_updateKnockdown,
                            data::advanceRearLaunch,
                        );
                    }
                    self.put_f32(
                        actor + field::Actor_velocityY,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_lift),
                    );
                    self.put_f32(
                        actor + field::Actor_gravity,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_gravity),
                    );
                    self.put_f32(
                        actor + field::Actor_slideSpeed,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_speed),
                    );
                    blend = 5;
                    sound = if (!self.u32(actor + field::Actor_receivedHitFlags) & 4096) != 0 {
                        21
                    } else {
                        22
                    };
                } else {
                    motion = 49;
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800000);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !64);
                    };
                    self.put_i32(
                        actor + field::Actor_updateKnockdown,
                        data::advanceRepeatLaunch,
                    );
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    if (self.i16(actor + field::Actor_hitStepTimer) as i32) > 3 {
                        preset = 13;
                    } else {
                        preset = 11
                    }
                    if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                        if preset == 13 {
                            preset = 14;
                        } else {
                            preset = 12
                        }
                    }
                    self.put_f32(
                        actor + field::Actor_velocityY,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_lift),
                    );
                    if (self.i16(actor + field::Actor_hitStepTimer) as i32) <= 2 {
                        {
                            let place = actor + field::Actor_velocityY;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    - ((self.i16(actor + field::Actor_hitStepTimer) as i32) as f32),
                            );
                        };
                    }
                    self.put_f32(
                        actor + field::Actor_gravity,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_gravity),
                    );
                    self.put_f32(
                        actor + field::Actor_slideSpeed,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_speed),
                    );
                    blend = 0;
                    sound = -1;
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 34.0f32);
                    };
                }
                direction = self.yawBetween(
                    (attacker + 80) + field::Actor_collisionCenter,
                    actor + field::Actor_position,
                ) as i32;
                if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                    yaw = self.wrapAngle(direction as f32);
                } else {
                    yaw = self.wrapAngle(3.1415927410125732f32 + (direction as f32))
                }
                self.setActorYaw(actor, yaw);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x800000);
                };
                self.beginHitMotion(actor, motion, blend, sound, 1);
                self.put_i8(actor + field::Actor_knockdownStep, 0);
                self.put_i16(actor + field::Actor_actionTimer, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
                self.alertOnAttack(actor, attacker, actor + field::Actor_position);
                self.trackLaunchHit(actor, attacker);
                self.applyHitStop(actor, attacker);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
            }
            1 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            _ => {}
        }
    }
    pub(crate) fn recoverFromContact(&self, actor: i32, attacker: i32) {
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !8);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & ((!1) as u32));
        };
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) & !0x400000);
        };
        self.alertOnAttack(actor, attacker, actor + field::Actor_position);
        self.blendToIdle(actor, 8, 8);
        self.setEscapeBonus(
            actor,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                20
            } else {
                25
            }) as i16,
        );
    }
    pub(crate) fn contactHit34(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        let mut blend: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 10);
                    self.put_i16(actor + field::Actor_stance, 0);
                    if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.enterLaunch(actor);
                        self.put_u64(actor + field::Actor_actionFlags, 0x1000000000 | 1028);
                        sound = 21;
                        motion = 43;
                        self.setDownMotions(actor, 44, 45, 63, 64, 1);
                        self.setLaunchVelocity(actor, 25);
                        self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                        self.put_f32(
                            actor + field::Actor_slideAngle,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_i8(actor + field::Actor_knockdownStep, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        blend = 0;
                        self.put_i16(actor + field::Actor_actionStep, 10);
                    } else {
                        self.enterHitState(actor);
                        self.put_u64(actor + field::Actor_actionFlags, 0x1000000400);
                        sound = 21;
                        motion = 28;
                        blend = 10;
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.beginHitMotion(actor, motion, blend, sound, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(actor + field::Actor_repeatHit, 0);
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x1000000000);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                        self.blendToIdle(actor, 8, 8);
                        self.setEscapeBonus(
                            actor,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                20
                            } else {
                                25
                            }) as i16,
                        );
                    }
                    break 'cases1;
                }
                10 => {
                    self.dispatch(
                        self.i32(actor + field::Actor_updateKnockdown),
                        &[actor as i32],
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn contactHit42(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        let mut blend: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 10);
                    self.put_i16(actor + field::Actor_stance, 0);
                    if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.enterLaunch(actor);
                        self.put_u64(actor + field::Actor_actionFlags, (0x400000 | 1028) as u64);
                        sound = 21;
                        motion = 43;
                        self.setDownMotions(actor, 44, 45, 63, 64, 1);
                        self.setLaunchVelocity(actor, 25);
                        self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                        self.put_f32(
                            actor + field::Actor_slideAngle,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_i8(actor + field::Actor_knockdownStep, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        blend = 0;
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    } else {
                        self.enterHitState(actor);
                        self.put_u64(actor + field::Actor_actionFlags, 0x400000);
                        sound = 21;
                        motion = 22;
                        blend = 10;
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.beginHitMotion(actor, motion, blend, sound, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(actor + field::Actor_repeatHit, 0);
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.playMotion(actor, 23, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if (((self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.800000011920929f32
                            * self.f32(
                                (actor + field::Actor_model) + field::ActorModel_motionLength,
                            )))
                        && (self.i32(actor + field::Actor_contactActor) != 0))
                        && (self.i8(actor + field::Actor_contactKind) != 0))
                        && ((self.u32(
                            self.i32(actor + field::Actor_contactActor) + field::Actor_hitFlags,
                        ) & 4032)
                            == 320)
                    {
                        self.put_i16(actor + field::Actor_repeatHit, 1);
                    }
                    if self.updateFall(actor) != 0 {
                        self.stopFall(actor);
                        if (self.i16(actor + field::Actor_repeatHit) as i32) == 1 {
                            self.startFall(
                                actor,
                                self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                                self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                            );
                            self.playMotion(actor, 23, 0);
                            self.playProfileSound(actor, 21);
                            self.put_i16(actor + field::Actor_repeatHit, 0);
                        } else {
                            self.recoverFromContact(actor, attacker);
                        }
                    }
                    break 'cases1;
                }
                3 => {
                    self.dispatch(
                        self.i32(actor + field::Actor_updateKnockdown),
                        &[actor as i32],
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn checkHeldContact(&self, actor: i32) {
        self.put_i16(actor + field::Actor_repeatHit, 0);
        if ((self.i32(actor + field::Actor_contactActor) != 0)
            && (self.i8(actor + field::Actor_contactKind) != 0))
            && ((self.u32(self.i32(actor + field::Actor_contactActor) + field::Actor_hitFlags)
                & 4032)
                == 1344)
        {
            self.put_i16(actor + field::Actor_repeatHit, 1);
        }
    }
    pub(crate) fn contactHit108(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        let mut blend: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 10);
                    self.put_i16(actor + field::Actor_stance, 0);
                    if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.enterLaunch(actor);
                        self.put_u64(actor + field::Actor_actionFlags, (0x400000 | 1028) as u64);
                        sound = 21;
                        motion = 43;
                        self.setDownMotions(actor, 44, 45, 63, 64, 1);
                        self.setLaunchVelocity(actor, 25);
                        self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                        self.put_f32(
                            actor + field::Actor_slideAngle,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_i8(actor + field::Actor_knockdownStep, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        blend = 0;
                        self.put_i16(actor + field::Actor_actionStep, 10);
                    } else {
                        self.enterHitState(actor);
                        self.put_u64(actor + field::Actor_actionFlags, 0x400000);
                        sound = 21;
                        motion = 22;
                        blend = 10;
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.beginHitMotion(actor, motion, blend, sound, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(actor + field::Actor_repeatHit, 0);
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.checkHeldContact(actor);
                    if !(self.i16(actor + field::Actor_repeatHit) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                        break 'cases1;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.playMotion(actor, 23, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.checkHeldContact(actor);
                    if !(self.i16(actor + field::Actor_repeatHit) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.playMotion(actor, 23, 0);
                        self.playProfileSound(actor, 21);
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    self.recoverFromContact(actor, attacker);
                    break 'cases1;
                }
                10 => {
                    self.dispatch(
                        self.i32(actor + field::Actor_updateKnockdown),
                        &[actor as i32],
                    );
                    return;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn contactHit35(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        let mut blend: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 10);
                    self.put_i16(actor + field::Actor_stance, 0);
                    if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.enterLaunch(actor);
                        self.put_u64(actor + field::Actor_actionFlags, (0x400000 | 1028) as u64);
                        sound = 21;
                        motion = 43;
                        self.setDownMotions(actor, 44, 45, 63, 64, 1);
                        self.setLaunchVelocity(actor, 25);
                        self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                        self.put_f32(
                            actor + field::Actor_slideAngle,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_i8(actor + field::Actor_knockdownStep, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        blend = 0;
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    } else {
                        self.enterHitState(actor);
                        self.put_u64(actor + field::Actor_actionFlags, 0x400000);
                        sound = 21;
                        motion = 22;
                        blend = 10;
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.beginHitMotion(actor, motion, blend, sound, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(actor + field::Actor_repeatHit, 1);
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        self.playMotion(actor, 23, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if ((self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.800000011920929f32
                            * self.f32(
                                (actor + field::Actor_model) + field::ActorModel_motionLength,
                            )))
                        && (self.i32(actor + field::Actor_contactActor) != 0))
                        && (self.i8(actor + field::Actor_contactKind) != 0)
                    {
                        if (self.u32(
                            self.i32(actor + field::Actor_contactActor) + field::Actor_hitFlags,
                        ) & 4032)
                            == 320
                        {
                            self.put_i16(actor + field::Actor_repeatHit, 1);
                        } else if ((self.u32(
                            self.i32(actor + field::Actor_contactActor) + field::Actor_hitFlags,
                        ) & 4032)
                            == 1088)
                            && (self.canRepeatContactHit(
                                actor,
                                self.i32(actor + field::Actor_contactActor),
                            ) != 0)
                        {
                            self.put_i16(actor + field::Actor_repeatHit, 2);
                            self.put_i16(actor + field::Actor_actionStep, 2);
                        }
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        if self.i16(actor + field::Actor_repeatHit) != 0 {
                            self.startFall(
                                actor,
                                self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                                self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                            );
                            self.playMotion(actor, 23, 0);
                            self.playProfileSound(actor, 21);
                            self.put_i16(
                                actor + field::Actor_repeatHit,
                                self.i16(actor + field::Actor_repeatHit).wrapping_sub(1),
                            );
                            self.put_i16(actor + field::Actor_actionStep, 3);
                        } else {
                            self.recoverFromContact(actor, attacker);
                        }
                    }
                    break 'cases1;
                }
                4 => {
                    self.dispatch(
                        self.i32(actor + field::Actor_updateKnockdown),
                        &[actor as i32],
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn canRepeatContactHit(&self, actor: i32, source: i32) -> i32 {
        let locals = self.locals(48);
        let joint = locals.at(0);
        let delta = locals.at(16);
        let point = locals.at(32);
        let mut angle: f32 = 0.0f32;
        let mut p: i32 = 0;
        let mut p2: i32 = 0;
        let mut p3: i32 = 0;
        self.defaultVector(joint);
        self.defaultVector(delta);
        self.defaultVector(point);
        if (self.i16(source + field::Actor_id) as i32) == 0x2720 {
            p = point;
            self.storeVector(
                p,
                (source + field::HeldObject_model) + field::ItemModel_position,
            );
            {
                let place = point + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 80.0f32);
            };
        } else {
            p2 = point;
            self.storeVector(p2, (source + 80) + field::Actor_collisionCenter);
        }
        angle = self.relativeBearing(
            self.f32((actor + field::Actor_position) + field::Vec4_x)
                - self.f32(point + field::Vec4_x),
            self.f32((actor + field::Actor_position) + field::Vec4_z)
                - self.f32(point + field::Vec4_z),
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
        );
        if (angle >= -1.5707963705062866f32) && (angle <= 1.5707963705062866f32) {
            self.jointPosition(joint, actor + field::Actor_model, 9);
            p3 = delta;
            self.storeVector(p3, point);
            p3 = delta;
            self.subtractVector(p3, p3, joint);
            if self.clearSight(joint, delta, (!16) as u32, 16) != 0 {
                return 1;
            }
        }
        0
    }
    pub(crate) fn showContactDamage(&self, actor: i32) {
        if self.isLocalPlayer(actor) != 0 {
            {
                let place = ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_flags;
                self.put_u32(place, self.u32(place) & ((!16) as u32));
            };
            {
                let place = ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_flags;
                self.put_u32(place, self.u32(place) | 32);
            };
        } else {
            self.showActorDamage(actor);
        }
    }
    pub(crate) fn ailmentHit43(&self, actor: i32) {
        let mut fatal: i32 = 0;
        let mut blend: i32 = 0;
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 10);
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 24);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x800000);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(actor + field::Actor_actionTimer, 0);
                fatal = self.receiveDamage(actor, 0, 48, 5.0f32);
                self.showContactDamage(actor);
                if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0x2000404);
                    self.enterLaunch(actor);
                    sound = 21;
                    motion = 43;
                    self.setDownMotions(actor, 44, 45, 63, 64, 1);
                    self.setLaunchVelocity(actor, 1);
                    self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                    self.put_f32(
                        actor + field::Actor_slideAngle,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_i8(actor + field::Actor_knockdownStep, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 8);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 4);
                } else {
                    self.put_u64(actor + field::Actor_actionFlags, 0x2000400);
                    if fatal != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0xc00000);
                        };
                        sound = 20;
                    } else {
                        sound = 21
                    }
                    motion = 24;
                    blend = 10;
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_actionStep, 1);
                }
                self.playProfileSound(actor, sound);
                self.playMotion(actor, motion, blend);
            }
            1 => {
                if self.updateFall(actor) != 0 {
                    self.playMotion(actor, 25, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.updateFall(actor) == 1 {
                    if ((self.u64(actor + field::Actor_statusFlags) & 0x800000) != 0)
                        && (self.f32(actor + field::Actor_health) < 1.0f32)
                    {
                        self.playMotion(actor, 27, 0);
                        self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                        self.setActorAction(actor, 33);
                    } else {
                        self.playMotion(actor, 26, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
            }
            3 => {
                if self.updateFall(actor) == 1 {
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !0x2000000);
                    };
                    self.blendToIdle(actor, 4, 4);
                    self.setEscapeBonus(
                        actor,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            20
                        } else {
                            25
                        }) as i16,
                    );
                }
            }
            4 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            _ => {}
        }
    }
    pub(crate) fn ailmentHit38(&self, actor: i32) {
        let mut fatal: i32 = 0;
        let mut motion: i32 = 0;
        let mut sound: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 10);
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 24);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x800000);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(actor + field::Actor_actionTimer, 0);
                fatal = self.receiveDamage(
                    actor,
                    self.i32(actor + field::Actor_afflictionSource),
                    48,
                    3.0f32,
                );
                self.showContactDamage(actor);
                if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0x22000400);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x8000100);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.put_i16(actor + field::Actor_hitStepTimer, 0);
                    self.put_i16(
                        actor + field::Actor_recoveryTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            1
                        } else {
                            2
                        }) as i16,
                    );
                    motion = 206;
                    sound = 21;
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 8);
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 0.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.8700000047683716f32);
                    self.put_i16(actor + field::Actor_actionStep, 5);
                    self.put_i16(actor + field::Actor_actionSubstep, 1);
                } else if (self.u64(actor + field::Actor_actionFlags) & 0x80000000) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0x2000404);
                    self.enterLaunch(actor);
                    self.put_i16(actor + field::Actor_stance, 19);
                    self.put_i16(actor + field::Actor_releaseMotion, 45);
                    self.put_i16(actor + field::Actor_downMotion, 63);
                    self.put_i16(actor + field::Actor_riseMotion, 64);
                    self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                    self.put_i8(actor + field::Actor_knockdownPhase, 1);
                    self.put_i8(actor + field::Actor_knockdownStep, 0);
                    self.setLaunchVelocity(actor, 26);
                    self.put_f32(
                        actor + field::Actor_slideAngle,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 8);
                    };
                    sound = 21;
                    motion = 223;
                    self.put_i16(actor + field::Actor_actionStep, 2);
                } else if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0x2000404);
                    self.enterLaunch(actor);
                    sound = 21;
                    motion = 43;
                    self.setDownMotions(actor, 44, 45, 63, 64, 1);
                    self.setLaunchVelocity(actor, 1);
                    self.put_i32(actor + field::Actor_updateKnockdown, data::advanceKnockdown);
                    self.put_f32(
                        actor + field::Actor_slideAngle,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_i8(actor + field::Actor_knockdownStep, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 8);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 2);
                } else {
                    self.put_u64(actor + field::Actor_actionFlags, 0x2000400);
                    if fatal != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0xc00000);
                        };
                        sound = 20;
                        motion = 25;
                    } else {
                        sound = 21;
                        motion = 32;
                    }
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_i16(actor + field::Actor_actionStep, 1);
                }
                if self.f32((actor + field::Actor_rotation) + field::Vec4_x) != 0.0f32 {
                    self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 2048);
                    };
                }
                self.playProfileSound(actor, sound);
                self.playMotion(actor, motion, 0);
            }
            1 => {
                if self.updateFall(actor) == 1 {
                    if ((self.u64(actor + field::Actor_statusFlags) & 0x800000) != 0)
                        && (self.f32(actor + field::Actor_health) < 1.0f32)
                    {
                        self.playMotion(actor, 27, 0);
                        self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                        self.setActorAction(actor, 33);
                    } else {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x1fffc00);
                        };
                        self.blendToIdle(actor, 4, 4);
                        self.setEscapeBonus(
                            actor,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                20
                            } else {
                                25
                            }) as i16,
                        );
                    }
                }
            }
            2 => {
                self.dispatch(
                    self.i32(actor + field::Actor_updateKnockdown),
                    &[actor as i32],
                );
            }
            5 => {
                if self.motionEnded(actor) != 0 {
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        self.put_u64(actor + field::Actor_actionFlags, 0x20008000);
                        self.hideActor(actor);
                        self.playMotion(actor, 207, 0);
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0) {
                            self.playProfileSound(actor, 20);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x400000);
                            };
                        }
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 6);
                        return;
                    } else {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !1024);
                        };
                        self.setActorAction(actor, 91);
                        return;
                    }
                }
            }
            6 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 208, 0);
                    self.put_i16(actor + field::Actor_actionStep, 7);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                }
            }
            7 => {
                self.updateDefeatedActor(actor);
            }
            _ => {}
        }
    }
    pub(crate) fn receiveDamage(&self, actor: i32, source: i32, flags: u32, damage: f32) -> i32 {
        self.put_i32(actor + field::Actor_hitOwner, source);
        self.applyHitDamage(actor, damage, source, flags)
    }
    pub(crate) fn wallSlamHit(&self, actor: i32) {
        let locals = self.locals(16);
        let mut attacker: i32 = 0;
        let mut motion: i32 = 0;
        let mut preset: i32 = 0;
        let mut frames: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let point = locals.at(0);
        let mut entry: i32 = 0;
        attacker = self.i32(actor + field::Actor_hitOwner);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.beginRisingHit(actor);
                    if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                        motion = 54;
                        self.setDownMotions(actor, 55, 56, 63, 64, 1);
                    } else {
                        motion = 57;
                        self.setDownMotions(actor, 58, 59, 61, 62, 0);
                    }
                    self.put_u64(actor + field::Actor_actionFlags, 0x1800404);
                    self.put_f32(
                        actor + field::Actor_aimYaw,
                        self.yawBetween(
                            actor + field::Actor_hitPosition,
                            actor + field::Actor_position,
                        ),
                    );
                    if (self.u32(actor + field::Actor_flags) & 0x40000000) != 0 {
                        self.setActorYaw(actor, self.f32(actor + field::Actor_aimYaw));
                        self.put_f32(
                            actor + field::Actor_aimYaw,
                            self.wrapAngle(
                                3.1415927410125732f32
                                    + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            ),
                        );
                        preset = 22;
                    } else {
                        self.setActorYaw(
                            actor,
                            self.wrapAngle(
                                3.1415927410125732f32 + self.f32(actor + field::Actor_aimYaw),
                            ),
                        );
                        self.put_f32(
                            actor + field::Actor_aimYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        preset = 21;
                    }
                    self.put_i8(actor + field::Actor_knockdownStep, 0);
                    self.put_f32(
                        actor + field::Actor_velocityY,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_lift),
                    );
                    self.put_f32(
                        actor + field::Actor_gravity,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_gravity),
                    );
                    self.put_f32(
                        actor + field::Actor_slideSpeed,
                        self.f32((data::fallPresets + preset * 16) + field::FallPreset_speed),
                    );
                    self.beginHitMotion(actor, motion, 0, 21, 1);
                    self.trackLaunchHit(actor, attacker);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.actorEffectCue(1, 1);
                    break 'cases1;
                }
                1 => {
                    if self.landed(actor) != 0 {
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        if self.i32(actor + field::Actor_motion) == 54 {
                            self.setActorYaw(
                                actor,
                                self.wrapAngle(
                                    3.1415927410125732f32
                                        + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                ),
                            );
                        }
                        self.playMotion(actor, 60, 3);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        self.dropMissionItem(actor);
                        break 'cases1;
                    }
                    if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
                        yaw = self.lockYaw(
                            self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                            self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
                        );
                        if self.i32(actor + field::Actor_motion) == 57 {
                            yaw = self.wrapAngle(3.1415927410125732f32 + yaw);
                        }
                        if (self.wrapAngle(
                            yaw - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) as f32)
                            .abs()
                            < (3.1415927410125732f32 / 4.0f32)
                        {
                            self.setActorYaw(actor, yaw);
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_finishMotion) as i32,
                                0,
                            );
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 64);
                            };
                            self.put_f32(actor + field::Actor_velocityY, 0.0f32);
                            self.put_i16(actor + field::Actor_actionStep, 10);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) & !0x800000);
                            };
                            break 'cases1;
                        }
                    }
                    self.advanceRisingHit(actor);
                    break 'cases1;
                }
                2 => {
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.5f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x800000);
                        };
                    }
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.put_i16(actor + field::Actor_downMotion, 63);
                    self.put_i16(actor + field::Actor_riseMotion, 64);
                    self.setActorYaw(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_i8(actor + field::Actor_knockdownPhase, 1);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                    self.playMotion(actor, self.i16(actor + field::Actor_downMotion) as i32, 0);
                    frames = if self.isPlayer(actor) != 0 { 30 } else { 60 };
                    frames = frames / 2;
                    self.put_i16(actor + field::Actor_knockdownTimer, frames as i16);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                10 => {
                    self.defaultVector(point);
                    entry = self.i32(actor + field::Actor_motions)
                        + self.i32(actor + field::Actor_motion) * 6;
                    self.sampleMotionPosition(
                        point,
                        self.u16(entry + field::ActorMotion_bankIndex) as i32,
                        actor + field::Actor_model,
                        self.u16(entry + field::ActorMotion_clipIndex) as i32,
                        self.i32((actor + field::Actor_model) + field::ActorModel_frame),
                    );
                    if self.i32(actor + field::Actor_motion) == 55 {
                        if self.f32(point + field::Vec4_z) < 0.0f32 {
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        }
                    } else if self.f32(point + field::Vec4_z) > 0.0f32 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.699999988079071f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x800000);
                        };
                    }
                    if self.motionEnded(actor) != 0 {
                        if self.i32(actor + field::Actor_motion) == 55 {
                            preset = 24;
                        } else {
                            preset = 23
                        }
                        self.setLaunchVelocity(actor, preset);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                12 => {
                    if !(self.motionEnded(actor) != 0) {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !128);
                        };
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 13;
                    continue 'cases1;
                }
                13 => {
                    if self.landed(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        self.setActorYaw(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.playMotion(
                            actor,
                            self.i16(actor + field::Actor_releaseMotion) as i32,
                            0,
                        );
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        {
                            let place = actor + field::Actor_velocityY;
                            self.put_f32(
                                place,
                                self.f32(place) + self.f32(actor + field::Actor_gravity),
                            );
                        };
                        self.put_f32(
                            (actor + field::Actor_displacement) + field::Vec4_y,
                            self.f32(actor + field::Actor_velocityY),
                        );
                        {
                            let place = actor + field::Actor_slideSpeed;
                            self.put_f32(
                                place,
                                self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                            );
                        };
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            self.f32(actor + field::Actor_slideSpeed),
                        );
                    }
                    break 'cases1;
                }
                14 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn drownActor(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_u64(actor + field::Actor_actionFlags, 0x20008000);
                self.put_u16(actor + field::Actor_reaction, 1);
                self.hideActor(actor);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x4000000);
                };
                if self.f32(actor + field::Actor_health) < 1.0f32 {
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.put_f32(actor + field::Actor_health, 0.0f32);
                    self.playMotion(actor, 208, 0);
                    self.put_i16(actor + field::Actor_actionStep, 2);
                } else {
                    self.playMotion(actor, 207, 0);
                    if !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0) {
                        self.playProfileSound(actor, 20);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x400000);
                        };
                    }
                    self.put_i16(actor + field::Actor_actionStep, 1);
                }
                if self.isPlayer(actor) != 0 {
                    self.startKillCamera(actor, 0, 38);
                }
                self.put_i16(actor + field::Actor_actionSubstep, 0);
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.put_f32(actor + field::Actor_health, 0.0f32);
                    if !(self.isPlayer(actor) != 0) {
                        if !((self.u32(actor + field::Actor_flags) & 2048) != 0) {
                            self.countDefeat(actor);
                            self.showActorDamage(actor);
                        }
                        self.recordFallDeath(actor);
                    } else {
                        self.put_f32(
                            ((data::playerHud + field::PlayerHud_players)
                                + (self.i16(actor + field::Actor_slot) as i32) * 28)
                                + field::PlayerHealth_previousHealth,
                            self.f32(actor + field::Actor_previousHealth),
                        );
                        self.put_f32(
                            ((data::playerHud + field::PlayerHud_players)
                                + (self.i16(actor + field::Actor_slot) as i32) * 28)
                                + field::PlayerHealth_health,
                            self.f32(actor + field::Actor_health),
                        );
                    }
                    self.put_i8(actor + field::Actor_resetAtSpawn, 3);
                    self.playMotion(actor, 208, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                self.updateDefeatedActor(actor);
            }
            _ => {}
        }
    }
    pub(crate) fn recoilFromHit(&self, actor: i32) {
        let locals = self.locals(16);
        let mut attacker: i32 = 0;
        let position = locals.at(0);
        attacker = self.i32(actor + field::Actor_hitOwner);
        self.defaultVector(position);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_u64(actor + field::Actor_actionFlags, 0x100000);
                self.playMotion(actor, 16, 0);
                self.put_f32(
                    actor + field::Actor_slideSpeed,
                    if (self.u32(actor + field::Actor_receivedHitFlags) & 4096) != 0 {
                        -15.0f32
                    } else {
                        -7.0f32
                    },
                );
                self.playBlockSound(actor);
                if self.isLocalPlayer(actor) == 0 {
                    self.put_f32(
                        actor + field::Actor_previousHealth,
                        self.f32(actor + field::Actor_health),
                    );
                    self.showActorDamage(actor);
                }
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 32);
                };
                self.applyHitStop(0, attacker);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & ((!0x100000) as u64));
                    };
                    if (self.isPlayer(actor) != 0)
                        && ((self.u32(actor + field::Actor_inputFlags) & 1024) != 0)
                    {
                        self.setActorAction(actor, 0);
                    } else {
                        self.returnToIdle(actor, 13);
                        return;
                    }
                }
            }
            _ => {}
        }
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_slideSpeed),
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(place, self.f32(place) * 0.800000011920929f32);
        };
    }
}
