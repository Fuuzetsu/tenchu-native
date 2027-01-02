use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn blockEffect(&self, flags: u32) -> i32 {
        match flags & 63 {
            6 | 7 | 8 | 9 => {
                return 40;
            }
            _ => {
                return 39;
            }
        }
        0
    }
    pub(crate) fn finishProjectile(&self, source: i32) {
        let item: i32 = source;
        match self.i16(source + field::Actor_id) as i32 {
            0x2713 | 0x2717 | 0x2714 | 0x2742 | 0x276c | 0x276d | 0x276e | 0x2748 | 0x2770 => {
                self.markItemForRemoval(item);
            }
            0x273a => {
                self.setItemAction(item, data::returnLineShot);
            }
            0x276a => {
                self.setItemAction(item, data::blast10090);
            }
            _ => {}
        }
    }
    pub(crate) fn beginPairedHit(&self, actor: i32, attacker: i32, attackId: i32, reactionId: i32) {
        let attack: i32 = attackId;
        let reaction: i32 = reactionId;
        self.setActorAction(attacker, attack);
        self.setActorMode(attacker, 6);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 24);
        };
        self.put_i32(
            actor + field::Actor_partnerMotions,
            self.i32(self.i32(attacker + field::Actor_profile) + field::ActorProfile_motions),
        );
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
        self.setActorMode(actor, 6);
        self.put_i32(
            actor + field::Actor_updateAction,
            self.i32(
                self.i32(self.i32(attacker + field::Actor_profile) + field::ActorProfile_actions)
                    + reaction * 4,
            ),
        );
        self.put_i32(actor + field::Actor_action, reaction);
        self.put_i16(actor + field::Actor_actionStep, 0);
        self.put_i16(actor + field::Actor_actionSubstep, 0);
        self.put_i16(actor + field::Actor_disguiseTimer, 0);
        if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place)
                        + (self.f32((attacker + field::Actor_position) + field::Vec4_y)
                            - self.f32((actor + field::Actor_position) + field::Vec4_y)),
                );
            };
        }
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) | 0x4000);
        };
        self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 2048);
        };
        self.put_i32(attacker + field::Actor_victim, actor);
        self.put_i32(
            attacker + field::Actor_attacker,
            self.i32(actor + field::Actor_attacker),
        );
        {
            let place = attacker + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
        {
            let place = attacker + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x800000);
        };
        self.put_i8(
            ((attacker + field::Actor_weapon) + field::WeaponState_hitType) + 0,
            0,
        );
        self.put_i8(
            ((attacker + field::Actor_weapon) + field::WeaponState_hitType) + 1,
            0,
        );
    }
    pub(crate) fn guardSlide(&self, actor: i32) {
        self.setActorAction(
            actor,
            if ((self.u64(actor + field::Actor_actionFlags) & 0x4000000000000) as u32) != 0 {
                61
            } else {
                63
            },
        );
        self.setActorMode(actor, 6);
    }
    pub(crate) fn blockImpact(&self, actor: i32, source: i32, point: i32, speed: f32) {
        self.jointPosition(point, actor + field::Actor_model, 9);
        {
            let place = point + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    - (30.0f32
                        * self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
        {
            let place = point + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    - (30.0f32
                        * self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
        self.createEffect(
            self.blockEffect(self.u32(source + field::Actor_hitFlags)),
            point,
            (actor + field::Actor_model) + field::ActorModel_rotation,
            0,
            0,
        );
        self.startSlide(actor, speed, 0.800000011920929f32, 0.0f32);
    }
    pub(crate) fn takeHit(&self, actor: i32, source: i32, action: i32) {
        self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
        self.setActorAction(actor, action);
        self.setActorMode(actor, 6);
    }
    pub(crate) fn processActorHits(&self, actor: i32) -> i32 {
        let locals = self.locals(16);
        let point = locals.at(0);
        let mut source: i32 = 0;
        let mut response: i32 = 0;
        let mut i: i32 = 0;
        let mut consume: i32 = 0;
        let mut faceSource: i32 = 0;
        let mut action: i32 = 0;
        let mut mode: i32 = 0;
        let mut owner: i32 = 0;
        let mut attacker: i32 = 0;
        self.defaultVector(point);
        if (self.u64(actor + field::Actor_statusFlags) & 0x800000) != 0 {
            return 0;
        }
        if (self.i16(actor + field::Actor_recoveryTimer) as i32) > 0 {
            return 0;
        }
        if (self.u64(actor + field::Actor_actionFlags) & (32 | 0x4000)) != 0 {
            return 0;
        }
        source = self.i32(actor + field::Actor_contactActor);
        if !(source != 0) {
            return 0;
        }
        if !(self.i8(actor + field::Actor_contactKind) != 0) {
            return 0;
        }
        i = 0;
        'cycle1: while i < 3 {
            if (self.u16((actor + field::Actor_recentHits) + i * 2) as i32)
                == (self.u16(source + field::Actor_hitSerial) as i32)
            {
                return 0;
            }
            i = i.wrapping_add(1);
        }
        response = self.guardResponse(actor, source);
        if response != 0 {
            consume = 1;
            faceSource = 1;
            mode = 0;
            let mut choice2 = response;
            'cases2: loop {
                match choice2 {
                    1 => {
                        action = 29;
                        self.jointPosition(point, actor + field::Actor_model, 9);
                        self.createEffect(
                            self.blockEffect(self.u32(source + field::Actor_hitFlags)),
                            point,
                            (actor + field::Actor_model) + field::ActorModel_rotation,
                            0,
                            0,
                        );
                        break 'cases2;
                    }
                    2 => {
                        action = 31;
                        self.jointPosition(point, actor + field::Actor_model, 9);
                        self.createEffect(
                            42,
                            point,
                            (actor + field::Actor_model) + field::ActorModel_rotation,
                            0,
                            0,
                        );
                        break 'cases2;
                    }
                    9 => {
                        action = 70;
                        self.setActorMode(source, 6);
                        self.put_i32(
                            source + field::Actor_updateAction,
                            self.i32(
                                self.i32(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_actions,
                                ) + 284,
                            ),
                        );
                        self.put_i16(source + field::Actor_actionStep, 0);
                        self.put_i16(source + field::Actor_actionSubstep, 0);
                        self.put_i32(source + field::Actor_action, 71);
                        self.put_i32(
                            source + field::Actor_partnerMotions,
                            self.i32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_motions,
                            ),
                        );
                        {
                            let place = source + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 64);
                        };
                        self.put_i32(source + field::Actor_victim, source);
                        self.put_i32(source + field::Actor_attacker, actor);
                        self.put_i8(
                            ((source + field::Actor_weapon) + field::WeaponState_hitType) + 0,
                            0,
                        );
                        self.put_i8(
                            ((source + field::Actor_weapon) + field::WeaponState_hitType) + 1,
                            0,
                        );
                        mode = mode | 2;
                        faceSource = 0;
                        break 'cases2;
                    }
                    3 | 5 => {
                        action = 30;
                        self.startStagger(source, actor);
                        self.jointPosition(point, actor + field::Actor_model, 9);
                        self.createEffect(
                            43,
                            point,
                            (actor + field::Actor_model) + field::ActorModel_rotation,
                            0,
                            0,
                        );
                        mode = mode | 2;
                        break 'cases2;
                    }
                    4 => {
                        self.startStagger(source, actor);
                        return 0;
                    }
                    6 => {
                        self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                        self.jointPosition(point, actor + field::Actor_model, 9);
                        self.createEffect(
                            self.blockEffect(self.u32(source + field::Actor_hitFlags)),
                            point,
                            (actor + field::Actor_model) + field::ActorModel_rotation,
                            0,
                            0,
                        );
                        return 0;
                    }
                    7 => {
                        return 0;
                    }
                    8 => {
                        action = 60;
                        self.jointPosition(point, actor + field::Actor_model, 9);
                        self.createEffect(
                            44,
                            point,
                            (actor + field::Actor_model) + field::ActorModel_rotation,
                            0,
                            0,
                        );
                        self.changeItemOwner7(source, actor);
                        consume = 0;
                        faceSource = 0;
                        break 'cases2;
                    }
                    13 => {
                        self.guardSlide(actor);
                        choice2 = 10;
                        continue 'cases2;
                    }
                    10 => {
                        self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                        self.playBlockSound(actor);
                        if !(self.isLocalPlayer(actor) != 0) {
                            self.put_f32(
                                actor + field::Actor_previousHealth,
                                self.f32(actor + field::Actor_health),
                            );
                            self.showActorDamage(actor);
                        }
                        self.blockImpact(actor, source, point, -15.0f32);
                        return 0;
                    }
                    14 => {
                        self.guardSlide(actor);
                        choice2 = 11;
                        continue 'cases2;
                    }
                    11 => {
                        self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                        self.playBlockSound(actor);
                        if !(self.isLocalPlayer(actor) != 0) {
                            self.put_f32(
                                actor + field::Actor_previousHealth,
                                self.f32(actor + field::Actor_health),
                            );
                            self.showActorDamage(actor);
                        }
                        self.changeItemOwner8(source, actor);
                        self.blockImpact(actor, source, point, -7.0f32);
                        return 0;
                    }
                    15 => {
                        self.guardSlide(actor);
                        choice2 = 12;
                        continue 'cases2;
                    }
                    12 => {
                        self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                        self.playBlockSound(actor);
                        if !(self.isLocalPlayer(actor) != 0) {
                            self.put_f32(
                                actor + field::Actor_previousHealth,
                                self.f32(actor + field::Actor_health),
                            );
                            self.showActorDamage(actor);
                        }
                        self.setActorYaw(
                            actor,
                            self.yawBetween(
                                (source + 80) + field::Actor_collisionCenter,
                                actor + field::Actor_position,
                            ),
                        );
                        self.blockImpact(actor, source, point, -15.0f32);
                        return 0;
                    }
                    _ => {}
                }
                break;
            }
            self.setupActorHit(actor, source, mode);
            if consume != 0 {
                self.finishProjectile(source);
            }
            self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
            if faceSource != 0 {
                self.setActorYaw(
                    actor,
                    self.yawBetween(
                        (source + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_position,
                    ),
                );
            }
            self.setActorAction(actor, action);
            self.setActorMode(actor, 6);
            return 2;
        }
        response = if self.isPlayer(actor) != 0 {
            self.playerHitResponse(actor, source)
        } else {
            self.enemyHitResponse(actor, source)
        };
        if ((self.u8(actor + field::Actor_damageFlags) as i32) & 4) != 0 {
            response = 33;
        } else if ((self.u8(actor + field::Actor_damageFlags) as i32) & 16) != 0 {
            if ((((response == 31) || (response == 4)) || (response == 18)) || (response == 10))
                || (((response - 5) as u32) <= 1)
            {
                response = 0;
            }
            if response == 2 {
                self.put_i16(actor + field::Actor_hitStepTimer, 1);
            }
        }
        if ((response != 33) && (response != -1)) && (response != 21) {
            self.setupActorHit(actor, source, 0);
            self.finishProjectile(source);
            self.scoreAttackTarget(self.i32(actor + field::Actor_attacker), actor);
            self.scoreDamageSource(actor, self.i32(actor + field::Actor_attacker));
        }
        let mut choice3 = response;
        'cases3: loop {
            match choice3 {
                0 => {
                    self.takeHit(actor, source, 36);
                    break 'cases3;
                }
                1 => {
                    if self.isPlayer(actor) != 0 {
                        self.put_i32((actor + 80) + field::Actor_collisionMode, 0);
                    }
                    self.takeHit(actor, source, 32);
                    break 'cases3;
                }
                2 => {
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    if (({
                        let place = actor + field::Actor_hitStepTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        >= 4)
                        || (self.f32(actor + field::Actor_health) < 1.0f32)
                    {
                        self.setActorAction(actor, 44);
                        self.setActorMode(actor, 6);
                    }
                    break 'cases3;
                }
                22 => {
                    self.put_i16(actor + field::Actor_actionStep, 100);
                    break 'cases3;
                }
                15 => {
                    self.takeHit(actor, source, 37);
                    self.jointPosition(point, actor + field::Actor_model, 9);
                    self.createEffect(41, 0, 0, actor, 0);
                    break 'cases3;
                }
                3 => {
                    self.takeHit(actor, source, 41);
                    break 'cases3;
                }
                4 => {
                    self.takeHit(actor, source, 44);
                    break 'cases3;
                }
                18 => {
                    self.takeHit(actor, source, 45);
                    break 'cases3;
                }
                19 => {
                    self.takeHit(actor, source, 103);
                    break 'cases3;
                }
                20 => {
                    self.takeHit(actor, source, 93);
                    break 'cases3;
                }
                5 => {
                    self.put_i16(actor + field::Actor_hitStepTimer, 0);
                    self.takeHit(actor, source, 47);
                    break 'cases3;
                }
                6 => {
                    self.put_i16(
                        actor + field::Actor_hitStepTimer,
                        self.i16(actor + field::Actor_hitStepTimer).wrapping_add(1),
                    );
                    self.takeHit(actor, source, 47);
                    break 'cases3;
                }
                31 => {
                    self.takeHit(actor, source, 107);
                    break 'cases3;
                }
                8 => {
                    self.takeHit(actor, source, 48);
                    break 'cases3;
                }
                9 => {
                    self.put_i16(
                        actor + field::Actor_hitStepTimer,
                        self.i16(actor + field::Actor_hitStepTimer).wrapping_add(1),
                    );
                    self.takeHit(actor, source, 47);
                    break 'cases3;
                }
                10 => {
                    self.takeHit(actor, source, 46);
                    break 'cases3;
                }
                11 => {
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    self.beginPairedHit(actor, self.i32(actor + field::Actor_attacker), 68, 69);
                    break 'cases3;
                }
                12 => {
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    self.beginPairedHit(actor, self.i32(actor + field::Actor_attacker), 70, 71);
                    break 'cases3;
                }
                13 => {
                    owner = self.i32(actor + field::Actor_hitOwner);
                    self.setActorMode(owner, 6);
                    self.setActorAction(owner, 113);
                    self.put_i32(owner + field::Actor_victim, actor);
                    self.put_i32(owner + field::Actor_attacker, owner);
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !448);
                    };
                    self.put_i32(
                        actor + field::Actor_updateAction,
                        self.i32(
                            self.i32(
                                self.i32(owner + field::Actor_profile)
                                    + field::ActorProfile_actions,
                            ) + 456,
                        ),
                    );
                    self.put_i32(actor + field::Actor_action, 114);
                    self.put_i32(
                        actor + field::Actor_partnerMotions,
                        self.i32(
                            self.i32(owner + field::Actor_profile) + field::ActorProfile_motions,
                        ),
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 0);
                    self.put_i16(actor + field::Actor_disguiseTimer, 0);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    break 'cases3;
                    choice3 = 14;
                    continue 'cases3;
                }
                14 => {
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    self.beginPairedHit(actor, self.i32(actor + field::Actor_attacker), 68, 69);
                    break 'cases3;
                }
                28 | 29 => {
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    attacker = self.i32(actor + field::Actor_attacker);
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !448);
                    };
                    self.put_i32(
                        actor + field::Actor_updateAction,
                        self.i32(
                            self.i32(
                                self.i32(attacker + field::Actor_profile)
                                    + field::ActorProfile_actions,
                            ) + 440,
                        ),
                    );
                    self.put_i32(actor + field::Actor_action, 110);
                    self.put_i32(
                        actor + field::Actor_partnerMotions,
                        self.i32(
                            self.i32(attacker + field::Actor_profile) + field::ActorProfile_motions,
                        ),
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 0);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(actor + field::Actor_disguiseTimer, 0);
                    {
                        let place = attacker + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x200000000);
                    };
                    break 'cases3;
                    choice3 = 30;
                    continue 'cases3;
                }
                30 => {
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !448);
                    };
                    self.put_i16(actor + field::Actor_disguiseTimer, 0);
                    self.setActorAction(actor, 106);
                    self.attachSpinningItem(source, actor, 11);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x200000000);
                    };
                    break 'cases3;
                }
                16 => {
                    self.takeHit(actor, source, 43);
                    self.jointPosition(point, actor + field::Actor_model, 9);
                    self.createEffect(
                        56,
                        point,
                        (actor + field::Actor_model) + field::ActorModel_rotation,
                        actor,
                        0,
                    );
                    break 'cases3;
                }
                17 => {
                    self.takeHit(actor, source, 42);
                    break 'cases3;
                }
                21 => {
                    if (self.u32(source + field::Actor_hitFlags) & 0x40000) != 0 {
                        self.applyAilment(
                            actor,
                            20,
                            0,
                            2,
                            if self.i32((source + 80) + field::Actor_owner) != 0 {
                                self.i32((source + 80) + field::Actor_owner)
                            } else {
                                source
                            },
                        );
                    }
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    self.showActorDamage(actor);
                    return 0;
                }
                23 => {
                    self.takeHit(actor, source, 49);
                    break 'cases3;
                }
                24 => {
                    self.takeHit(actor, source, 39);
                    break 'cases3;
                }
                25 => {
                    self.takeHit(actor, source, 34);
                    break 'cases3;
                }
                26 => {
                    self.takeHit(actor, source, 35);
                    break 'cases3;
                }
                27 => {
                    self.takeHit(actor, source, 40);
                    break 'cases3;
                }
                32 => {
                    self.takeHit(actor, source, 108);
                    break 'cases3;
                }
                33 => {
                    self.takeHit(actor, source, 42);
                    break 'cases3;
                }
                _ => {
                    return 0;
                }
            }
            break;
        }
        2
    }
}
