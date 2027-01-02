use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn beginLift(&self, actor: i32) {
        self.setActorMode(actor, 11);
        self.put_u64(actor + field::Actor_actionFlags, 8192 | 4);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 24);
        };
        self.put_i16(actor + field::Actor_killFrame, 0);
    }
    pub(crate) fn alignLift(&self, actor: i32, victim: i32, motion: i32, direct: i32) {
        self.setModelPosition(
            actor + field::Actor_model,
            (victim + field::Actor_model) + field::ActorModel_position,
            actor,
        );
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.wrapAngle(self.f32((victim + field::Actor_rotation) + field::Vec4_y)),
        );
        self.setModelRotation(
            actor + field::Actor_model,
            actor + field::Actor_rotation,
            actor,
        );
        if direct != 0 {
            self.playMotionDirect(actor, motion, 0);
        } else {
            self.playMotion(actor, motion, 0);
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x800000);
        };
        self.linkActors(actor, victim);
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
    }
    pub(crate) fn beginLiftVictim(&self, actor: i32, attacker: i32, direct: i32) {
        self.setActorMode(actor, 12);
        self.put_u64(actor + field::Actor_actionFlags, 8192);
        self.put_f32(
            actor + field::Actor_grabYaw,
            self.bearing(
                self.f32((actor + field::Actor_position) + field::Vec4_x)
                    - self.f32((attacker + field::Actor_position) + field::Vec4_x),
                self.f32((actor + field::Actor_position) + field::Vec4_z)
                    - self.f32((attacker + field::Actor_position) + field::Vec4_z),
            ),
        );
        self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 24);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x800000);
        };
        if direct != 0 {
            self.playPartnerMotionDirect(actor, 187, 0);
        } else {
            self.playPartnerMotion(actor, 187, 0);
        }
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
        self.put_f32(
            actor + field::Actor_resumeHeight,
            self.f32((actor + field::Actor_position) + field::Vec4_y),
        );
        self.put_i16(actor + field::Actor_stance, 0);
    }
    pub(crate) fn actor01Grabbed67(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginLiftVictim(actor, attacker, 0);
                    self.startFall(
                        actor,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 27 {
                        self.applyGrabDamage(actor, attacker, 10.0f32);
                        if !(self.isPlayer(actor) != 0) {
                            self.showActorDamage(actor);
                        }
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.playPartnerMotion(actor, 189, 0);
                        self.startFall(
                            actor,
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_lift,
                            ),
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_gravity,
                            ),
                        );
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.playMotion(actor, 63, 0);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                        self.setKnockdownTimer(actor, 60);
                        self.put_i16(actor + field::Actor_downMotion, 63);
                        self.put_i16(actor + field::Actor_riseMotion, 64);
                        self.put_i8(actor + field::Actor_knockdownPhase, 1);
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                13 => {
                    self.blendToIdle(actor, 16, 16);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor03Grabbed67(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginLiftVictim(actor, attacker, 0);
                    self.startFall(
                        actor,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 2);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.startFall(
                            actor,
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_lift,
                            ),
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_gravity,
                            ),
                        );
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8192);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                        self.triggerHitReaction(actor, attacker, 0x3040);
                        self.unlinkActors(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor05Grab66(&self, actor: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginLift(actor);
                    if (self.i16(victim + field::Actor_actionStep) as i32) == 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    self.alignLift(actor, victim, 186, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    self.startKillCamera(actor, victim, 32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, victim, 67) != 0 {
                        break 'cases1;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.unlinkActors(actor);
                    self.startFall(
                        actor,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    self.stopKillCamera(actor, 0x20000000);
                    self.put_i16(actor + field::Actor_actionStep, 4);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor05Grabbed67(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.beginLiftVictim(actor, attacker, 1);
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.startFall(
                            actor,
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_lift,
                            ),
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_gravity,
                            ),
                        );
                        self.playMotion(actor, 41, 0);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.startFall(
                            actor,
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_lift,
                            ),
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_gravity,
                            ),
                        );
                        self.playMotion(actor, 42, 0);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                }
                3 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.stopFall(actor);
                        self.startFall(actor, 0.7699999809265137f32, 0.20000000298023224f32);
                        self.put_i16(actor + field::Actor_riseMotion, 62);
                        self.setKnockdownTimer(
                            actor,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                25
                            } else {
                                30
                            },
                        );
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                }
                4 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
}
