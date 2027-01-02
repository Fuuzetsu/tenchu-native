use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor02Grabbed67(&self, actor: i32) {
        let mut motion: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 0x40002004);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !256);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.wrapAngle(
                            self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    if 1 != 0 {
                        self.playPartnerMotionDirect(actor, 187, 0);
                    } else {
                        self.playPartnerMotion(actor, 187, 0);
                    }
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
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        self.put_f32(
                            actor + field::Actor_grabYaw,
                            self.wrapAngle(
                                self.f32((attacker + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.i32(attacker + field::Actor_action) != 66 {
                        self.separateFromCarrier(actor, attacker);
                        break 'cases1;
                    }
                    motion = self.i32(actor + field::Actor_motion);
                    self.setActorYaw(
                        actor,
                        self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                    );
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_x,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x,
                                )),
                        );
                    };
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_y,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                                )),
                        );
                    };
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_z,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z,
                                )),
                        );
                    };
                    match self.i32(attacker + field::Actor_motion) {
                        188 => {
                            motion = 189;
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        166 => {
                            motion = 167;
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        190 => {
                            motion = 171;
                            self.unlinkActors(actor);
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & !0x40000000);
                            };
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) | 4);
                            };
                            self.put_i16(actor + field::Actor_actionStep, 5);
                        }
                        39 => {
                            self.setActorYaw(
                                actor,
                                self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                            );
                            self.separateFromCarrier(actor, attacker);
                        }
                        _ => {}
                    }
                    if self.i32(actor + field::Actor_motion) != motion {
                        self.playPartnerMotion(actor, motion, 0);
                    }
                }
                5 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.put_f32(
                            (actor + field::Actor_rotation) + field::Vec4_y,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setModelRotation(
                            actor + field::Actor_model,
                            actor + field::Actor_rotation,
                            actor,
                        );
                        self.playPartnerMotion(actor, 191, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        if 1 != 0 {
                            self.startFall(actor, 0.7699999809265137f32, 0.20000000298023224f32);
                        }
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
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                }
                6 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                        self.setKnockdownTimer(actor, 30);
                        self.put_i16(actor + field::Actor_downMotion, 61);
                        self.put_i16(actor + field::Actor_riseMotion, 62);
                        self.put_i8(actor + field::Actor_knockdownPhase, 0);
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                        self.put_i16(actor + field::Actor_actionStep, 7);
                    }
                }
                7 => {
                    self.updateKnockdown(actor);
                }
                12 => {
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
                    self.setActorYaw(
                        actor,
                        self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.turnActor(actor, 3.1415927410125732f32);
                    self.triggerHitReaction(actor, attacker, 8256);
                    self.unlinkActors(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor29Grabbed67(&self, actor: i32) {
        let mut motion: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 0x40002004);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !256);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.wrapAngle(
                            self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    if 1 != 0 {
                        self.playPartnerMotionDirect(actor, 187, 0);
                    } else {
                        self.playPartnerMotion(actor, 187, 0);
                    }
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
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        self.put_f32(
                            actor + field::Actor_grabYaw,
                            self.wrapAngle(
                                self.f32((attacker + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.i32(attacker + field::Actor_action) != 66 {
                        self.separateFromCarrier(actor, attacker);
                        break 'cases1;
                    }
                    motion = self.i32(actor + field::Actor_motion);
                    self.setActorYaw(
                        actor,
                        self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                    );
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_x,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x,
                                )),
                        );
                    };
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_y,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                                )),
                        );
                    };
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_z,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z,
                                )),
                        );
                    };
                    match self.i32(attacker + field::Actor_motion) {
                        188 => {
                            motion = 189;
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        166 => {
                            motion = 167;
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        190 => {
                            motion = 171;
                            self.unlinkActors(actor);
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & !0x40000000);
                            };
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) | 4);
                            };
                            self.put_i16(actor + field::Actor_actionStep, 5);
                        }
                        39 => {
                            self.setActorYaw(
                                actor,
                                self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                            );
                            self.separateFromCarrier(actor, attacker);
                        }
                        _ => {}
                    }
                    if self.i32(actor + field::Actor_motion) != motion {
                        self.playPartnerMotion(actor, motion, 0);
                    }
                }
                5 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.put_f32(
                            (actor + field::Actor_rotation) + field::Vec4_y,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setModelRotation(
                            actor + field::Actor_model,
                            actor + field::Actor_rotation,
                            actor,
                        );
                        self.playPartnerMotion(actor, 191, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        if 0 != 0 {
                            self.startFall(actor, 0.7699999809265137f32, 0.20000000298023224f32);
                        }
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
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                }
                6 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                        self.setKnockdownTimer(actor, 30);
                        self.put_i16(actor + field::Actor_downMotion, 61);
                        self.put_i16(actor + field::Actor_riseMotion, 62);
                        self.put_i8(actor + field::Actor_knockdownPhase, 0);
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                        self.put_i16(actor + field::Actor_actionStep, 7);
                    }
                }
                7 => {
                    self.updateKnockdown(actor);
                }
                8 => {
                    self.blendToIdle(actor, 16, 16);
                }
                12 => {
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
                    self.setActorYaw(
                        actor,
                        self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.turnActor(actor, 3.1415927410125732f32);
                    self.triggerHitReaction(actor, attacker, 8256);
                    self.unlinkActors(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor49Grabbed67(&self, actor: i32) {
        let mut motion: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 0x40002004);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !256);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.wrapAngle(
                            self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    if 0 != 0 {
                        self.playPartnerMotionDirect(actor, 187, 0);
                    } else {
                        self.playPartnerMotion(actor, 187, 0);
                    }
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
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        self.put_f32(
                            actor + field::Actor_grabYaw,
                            self.wrapAngle(
                                self.f32((attacker + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.i32(attacker + field::Actor_action) != 66 {
                        self.separateFromCarrier(actor, attacker);
                        break 'cases1;
                    }
                    motion = self.i32(actor + field::Actor_motion);
                    self.setActorYaw(
                        actor,
                        self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                    );
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_x,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x,
                                )),
                        );
                    };
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_y,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                                )),
                        );
                    };
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((attacker + 80) + field::Actor_collisionCenter)
                                        + field::Vec4_z,
                                ) - self.f32(
                                    ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z,
                                )),
                        );
                    };
                    match self.i32(attacker + field::Actor_motion) {
                        188 => {
                            motion = 189;
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        166 => {
                            motion = 167;
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        190 => {
                            motion = 171;
                            self.unlinkActors(actor);
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & !0x40000000);
                            };
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) | 4);
                            };
                            self.put_i16(actor + field::Actor_actionStep, 5);
                        }
                        39 => {
                            self.setActorYaw(
                                actor,
                                self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                            );
                            self.separateFromCarrier(actor, attacker);
                        }
                        _ => {}
                    }
                    if self.i32(actor + field::Actor_motion) != motion {
                        self.playPartnerMotion(actor, motion, 0);
                    }
                }
                5 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.put_f32(
                            (actor + field::Actor_rotation) + field::Vec4_y,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setModelRotation(
                            actor + field::Actor_model,
                            actor + field::Actor_rotation,
                            actor,
                        );
                        self.playPartnerMotion(actor, 191, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        if 0 != 0 {
                            self.startFall(actor, 0.7699999809265137f32, 0.20000000298023224f32);
                        }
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
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                }
                6 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                        self.setKnockdownTimer(actor, 60);
                        self.put_i16(actor + field::Actor_downMotion, 61);
                        self.put_i16(actor + field::Actor_riseMotion, 62);
                        self.put_i8(actor + field::Actor_knockdownPhase, 0);
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                        self.put_i16(actor + field::Actor_actionStep, 7);
                    }
                }
                7 => {
                    self.updateKnockdown(actor);
                }
                8 => {
                    self.blendToIdle(actor, 16, 16);
                }
                12 => {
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
                    self.setActorYaw(
                        actor,
                        self.f32((attacker + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.turnActor(actor, 3.1415927410125732f32);
                    self.triggerHitReaction(actor, attacker, 8256);
                    self.unlinkActors(actor);
                }
                _ => {}
            }
        }
    }
}
