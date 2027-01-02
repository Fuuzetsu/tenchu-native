use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetHitTimers(&self, actor: i32) {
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
        self.resetAttackTimer(
            actor,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                50
            } else {
                60
            }) as i16,
        );
    }
    pub(crate) fn updateKnockdown(&self, actor: i32) {
        let locals = self.locals(16);
        let mut roll: i32 = 0;
        let mut motion: i32 = 0;
        let mut chance: i32 = 0;
        let offsets = locals.at(0);
        let mut choice1 = self.i16(actor + field::Actor_actionSubstep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.startFall(
                        actor,
                        10.0f32,
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 16);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        self.setActorMode(actor, 6);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x800000);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                        if (self.i16(actor + field::Actor_riseMotion) as i32) == 64 {
                            self.playMotion(actor, 67, 0);
                            if self.isPlayer(actor) != 0 {
                                self.startKillCamera(actor, 0, 39);
                            }
                        } else {
                            self.playMotion(actor, 68, 0);
                            if self.isPlayer(actor) != 0 {
                                self.startKillCamera(actor, 0, 40);
                            }
                        }
                        self.put_i32(actor + field::Actor_attacker, actor);
                        self.put_i32(actor + field::Actor_victim, actor);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 32);
                        };
                        self.setActorAction(actor, 33);
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0) {
                            self.playProfileSound(actor, 20);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x400000);
                            };
                        }
                        break 'cases1;
                    }
                    self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                    if (self.i16(actor + field::Actor_knockdownTimer) as i32) >= 0 {
                        self.put_i16(
                            actor + field::Actor_actionTimer,
                            self.i16(actor + field::Actor_knockdownTimer),
                        );
                        self.put_i16(actor + field::Actor_knockdownTimer, -1);
                    }
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if (self.updateFall(actor) != 1)
                        || (({
                            let place = actor + field::Actor_actionTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                            changed
                        } as i32)
                            > 0)
                    {
                        break 'cases1;
                    }
                    roll = 0;
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !0x10000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800000);
                    };
                    self.playMotion(actor, self.i16(actor + field::Actor_riseMotion) as i32, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.i16(actor + field::Actor_riseMotion) as i32) == 62 {
                            80
                        } else {
                            116
                        }) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        (if self.isPlayer(actor) != 0 { 3 } else { 4 }) as i16,
                    );
                    if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x80000000);
                        };
                    }
                    if self.isPlayer(actor) != 0 {
                        if (self.i16(actor + field::Actor_stick) as i32) > 1 {
                            self.put_f32(
                                actor + field::Actor_aimYaw,
                                self.wrapAngle(
                                    self.f32(actor + field::Actor_moveYaw)
                                        - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                ),
                            );
                            self.put_f32(
                                actor + field::Actor_evadeAngle,
                                self.f32(actor + field::Actor_moveYaw),
                            );
                            roll = 1;
                        }
                    } else if self.i32(actor + field::Actor_target) != 0 {
                        chance = self.i8(data::rollChance
                            + (self.u16(actor + field::Actor_spawnVariant) as i32) * 1)
                            as i32;
                        if self.randomBelow(100) < chance {
                            self.memset(offsets, 0, 16);
                            self.put_f32(offsets + 0, 0.0f32);
                            self.put_f32(offsets + 4, -1.5707963705062866f32);
                            self.put_f32(offsets + 8, 1.5707963705062866f32);
                            self.put_f32(offsets + 12, 0.0f32);
                            self.put_f32(
                                actor + field::Actor_evadeAngle,
                                self.bearing(
                                    self.f32(
                                        ((self.i32(actor + field::Actor_target) + 80)
                                            + field::Actor_collisionCenter)
                                            + field::Vec4_x,
                                    ) - self.f32((actor + field::Actor_position) + field::Vec4_x),
                                    self.f32(
                                        ((self.i32(actor + field::Actor_target) + 80)
                                            + field::Actor_collisionCenter)
                                            + field::Vec4_z,
                                    ) - self.f32((actor + field::Actor_position) + field::Vec4_z),
                                ),
                            );
                            self.put_f32(
                                actor + field::Actor_evadeAngle,
                                self.wrapAngle(
                                    self.f32(actor + field::Actor_evadeAngle)
                                        + self.f32(offsets + self.randomBelow(3) * 4),
                                ),
                            );
                            self.put_f32(
                                actor + field::Actor_aimYaw,
                                self.wrapAngle(
                                    self.f32(actor + field::Actor_evadeAngle)
                                        - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                ),
                            );
                            roll = 1;
                        }
                    }
                    if roll != 0 {
                        if ((-3.1415927410125732f32 / 4.0f32)
                            < self.f32(actor + field::Actor_aimYaw))
                            && (self.f32(actor + field::Actor_aimYaw)
                                < (3.1415927410125732f32 / 4.0f32))
                        {
                            motion = 257;
                        } else if ((3.1415927410125732f32 / 4.0f32)
                            <= self.f32(actor + field::Actor_aimYaw))
                            && (self.f32(actor + field::Actor_aimYaw)
                                < ((3.1415927410125732f32 * 3.0f32) / 4.0f32))
                        {
                            motion = 260;
                        } else if (((-3.1415927410125732f32 * 3.0f32) / 4.0f32)
                            < self.f32(actor + field::Actor_aimYaw))
                            && (self.f32(actor + field::Actor_aimYaw)
                                <= (-3.1415927410125732f32 / 4.0f32))
                        {
                            motion = 259;
                        } else {
                            motion = 258
                        }
                        self.playMotion(actor, motion, 4);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_f32(
                            actor + field::Actor_slideSpeed,
                            self.f32((data::fallPresets + 432) + field::FallPreset_speed),
                        );
                        self.put_f32(
                            actor + field::Actor_slideDecay,
                            self.f32((data::fallPresets + 432) + field::FallPreset_decay),
                        );
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 64);
                        };
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 432) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 432) + field::FallPreset_gravity),
                        );
                        self.put_i16(actor + field::Actor_actionSubstep, 10);
                    }
                    break 'cases1;
                }
                3 => {
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        > ((self.i16(actor + field::Actor_actionTimer) as i32) / 2))
                        && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 2);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !1024);
                        };
                        if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                            self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                        }
                        self.setActorAction(actor, 51);
                    } else if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x800400);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.returnToIdle(actor, 22);
                        self.resetHitTimers(actor);
                    }
                    break 'cases1;
                }
                4 => {
                    if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
                        if ((self.i16(actor + field::Actor_id) as i32) >= 9000)
                            && ((self.i16(actor + field::Actor_id) as i32) <= 9600)
                        {
                            self.turnTowardTarget(actor);
                        } else {
                            self.trackTargetInArc(actor, 3.054326057434082f32);
                        }
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !1024);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.alertOnAttack(actor, 0, actor + field::Actor_position);
                        self.put_i16(actor + field::Actor_hitStepTimer, 0);
                        self.returnToIdle(actor, 22);
                        self.resetHitTimers(actor);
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
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800008);
                    };
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 7 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 16 {
                        if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                            if self.tryFallingAttack(actor) != 0 {
                                break 'cases1;
                            }
                        } else if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                            if !(self.tryStealthOrAction55(actor) != 0) {
                                {
                                    let place = actor + field::Actor_actionFlags;
                                    self.put_u64(place, self.u64(place) & !2);
                                };
                                if self.hasActorAction(actor, 54) != 0 {
                                    self.setActorAction(actor, 54);
                                }
                            }
                            return;
                        }
                    }
                    match self.updateFall(actor) {
                        1 => {
                            self.stopFall(actor);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 16);
                            };
                            if self.isPlayer(actor) != 0 {
                                if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                                    self.setRecoveryTimer(
                                        actor,
                                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                            8
                                        } else {
                                            10
                                        }) as i16,
                                    );
                                    {
                                        let place = actor + field::Actor_statusFlags;
                                        self.put_u64(place, self.u64(place) & !0x800000);
                                    };
                                    self.playMotion(actor, 106, 0);
                                    self.setActorAction(actor, 8);
                                } else {
                                    self.put_i16(actor + field::Actor_actionSubstep, 3);
                                }
                            } else {
                                self.put_i16(actor + field::Actor_actionSubstep, 4);
                            }
                            return;
                        }
                        2 => {
                            self.setActorAction(actor, 25);
                            return;
                        }
                        _ => {}
                    }
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.5f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !16);
                        };
                    }
                    self.applyScaledMovement(
                        actor,
                        self.f32(actor + field::Actor_evadeAngle),
                        self.f32(actor + field::Actor_slideSpeed),
                        0.30000001192092896f32,
                    );
                    {
                        let place = actor + field::Actor_slideSpeed;
                        self.put_f32(
                            place,
                            self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                        );
                    };
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
