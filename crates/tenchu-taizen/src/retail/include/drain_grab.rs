use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor05Grabbed69(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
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
                    self.playPartnerMotion(actor, 148, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_resumeHeight,
                        self.f32((actor + field::Actor_position) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 74 {
                        self.damageGrabVictim(actor, 5.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                3 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 135 {
                        self.damageGrabVictim(actor, 5.0f32);
                        self.recoverActorHealth(attacker, 5.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                4 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 150 {
                        self.damageGrabVictim(actor, 5.0f32);
                        self.recoverActorHealth(attacker, 5.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                5 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 172 {
                        if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) % 3)
                            == 0
                        {
                            self.damageGrabVictim(actor, 2.0f32);
                            self.recoverActorHealth(attacker, 2.0f32);
                        }
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 187 {
                            self.recoverActorHealth(attacker, 2.0f32);
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        }
                    }
                }
                6 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.damageGrabVictim(actor, 10.0f32);
                        self.playPartnerMotion(actor, 149, 0);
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
                }
                7 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playMotion(actor, 61, 0);
                        self.put_i16(actor + field::Actor_riseMotion, 62);
                        self.setActorYaw(
                            actor,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setKnockdownTimer(actor, 60);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                8 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor101Grabbed67(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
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
                    self.playPartnerMotion(actor, 173, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_resumeHeight,
                        self.f32((actor + field::Actor_position) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 74 {
                        self.damageGrabVictim(actor, 5.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                3 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 135 {
                        self.damageGrabVictim(actor, 5.0f32);
                        self.recoverActorHealth(attacker, 5.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                4 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 150 {
                        self.damageGrabVictim(actor, 5.0f32);
                        self.recoverActorHealth(attacker, 5.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                5 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 172 {
                        if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) % 3)
                            == 0
                        {
                            self.damageGrabVictim(actor, 2.0f32);
                            self.recoverActorHealth(attacker, 2.0f32);
                        }
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 187 {
                            self.recoverActorHealth(attacker, 2.0f32);
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        }
                    }
                }
                6 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.damageGrabVictim(actor, 10.0f32);
                        self.playPartnerMotion(actor, 174, 0);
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
                }
                7 => {
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playMotion(actor, 61, 0);
                        self.put_i16(actor + field::Actor_riseMotion, 62);
                        self.setActorYaw(
                            actor,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    + 3.1415927410125732f32,
                            ),
                        );
                        self.setKnockdownTimer(actor, 60);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                8 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
}
