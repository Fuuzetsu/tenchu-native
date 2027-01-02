use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn carryBody(&self, actor: i32) {
        let mut angle: f32 = 0.0f32;
        let mut turn: f32 = 0.0f32;
        let body: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 6);
                    self.put_u64(actor + field::Actor_actionFlags, 0x40000000);
                    if !(self.i16(body + field::Actor_actionStep) != 0) {
                        return;
                    }
                    self.playSoundAtActor(83, actor);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.forgetSeenActor(self.u16(body + field::Actor_instanceId) as i32);
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (body + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            self.f32((body + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    self.playMotion(actor, 211, 2);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.linkActors(actor, body);
                    self.put_i16(actor + field::Actor_carryStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                2 => {
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.playMotion(actor, 217, 2);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.i16(actor + field::Actor_stick) != 0 {
                        self.playMotion(actor, 215, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    if self.i32(body + field::Actor_action) != 65 {
                        self.put_i16(actor + field::Actor_actionStep, 7);
                    } else if self.i16(actor + field::Actor_stick) != 0 {
                        angle = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        if angle <= (-5.0f32 * 0.01745329238474369f32) {
                            turn = -5.0f32 * 0.01745329238474369f32;
                        } else if angle >= (5.0f32 * 0.01745329238474369f32) {
                            turn = 5.0f32 * 0.01745329238474369f32;
                        } else {
                            turn = angle
                        }
                        self.turnActor(actor, turn);
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            4.800000190734863f32,
                        );
                    } else {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                6 | 7 => {
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 8);
                    choice1 = 8;
                    continue 'cases1;
                }
                8 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.playMotion(actor, 106, 2);
                    self.setActorAction(actor, 8);
                    return;
                }
                _ => {}
            }
            break;
        }
        if (!((self.u32(actor + field::Actor_inputFlags) & 8) != 0)
            || !((self.u32(actor + field::Actor_inputFlags) & 512) != 0))
            || (((self.u16(data::sceneFlags) as i32) & 512) != 0)
        {
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            self.playMotion(actor, 213, 0);
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !0x40000000);
            };
            self.put_i16(actor + field::Actor_actionStep, 6);
        }
    }
    pub(crate) fn carriedBody(&self, body: i32) {
        let mut motion: i32 = 0;
        let carrier: i32 = self.i32(body + field::Actor_attacker);
        let mut choice1 = self.i16(body + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(body, 6);
                    self.put_i16(body + field::Actor_stance, 0);
                    self.unregisterNearbyTarget(body);
                    self.setModelPosition(
                        body + field::Actor_model,
                        carrier + field::Actor_position,
                        body,
                    );
                    self.put_u64(body + field::Actor_actionFlags, 0x40000000 | 32);
                    {
                        let place = body + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800018);
                    };
                    {
                        let place = body + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (body + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        body + field::Actor_grabYaw,
                        self.wrapAngle(self.f32((carrier + field::Actor_rotation) + field::Vec4_y)),
                    );
                    self.setActorYaw(body, self.f32(body + field::Actor_grabYaw));
                    self.playPartnerMotion(body, 212, 2);
                    self.startFall(
                        body,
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
                        body + field::Actor_actionStep,
                        self.i16(body + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32(carrier + field::Actor_action) != 64 {
                        {
                            let place = body + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x40000000);
                        };
                        self.playPartnerMotion(body, 214, 0);
                        {
                            let place = body + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                        self.unlinkActors(body);
                        {
                            let place = (body + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(body + field::Actor_actionStep, 5);
                        break 'cases1;
                    }
                    motion = self.i32(body + field::Actor_motion);
                    self.setActorYaw(
                        body,
                        self.f32((carrier + field::Actor_rotation) + field::Vec4_y),
                    );
                    {
                        let place = (body + field::Actor_displacement) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((carrier + 80) + field::Actor_collisionCenter) + field::Vec4_x,
                                ) - self.f32(
                                    ((body + 80) + field::Actor_collisionCenter) + field::Vec4_x,
                                )),
                        );
                    };
                    {
                        let place = (body + field::Actor_displacement) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((carrier + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                                ) - self.f32(
                                    ((body + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                                )),
                        );
                    };
                    {
                        let place = (body + field::Actor_displacement) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(
                                    ((carrier + 80) + field::Actor_collisionCenter) + field::Vec4_z,
                                ) - self.f32(
                                    ((body + 80) + field::Actor_collisionCenter) + field::Vec4_z,
                                )),
                        );
                    };
                    match self.i32(carrier + field::Actor_motion) {
                        217 => {
                            motion = 218;
                            {
                                let place = (body + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        215 => {
                            motion = 216;
                            {
                                let place = (body + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        213 => {
                            motion = 214;
                            {
                                let place = (body + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                            {
                                let place = body + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & !0x40000000);
                            };
                            {
                                let place = body + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) | 4);
                            };
                            self.put_i16(body + field::Actor_actionStep, 5);
                        }
                        _ => {}
                    }
                    if self.i32(body + field::Actor_motion) != motion {
                        self.playPartnerMotion(body, motion, 0);
                    }
                    break 'cases1;
                }
                5 => {
                    if self.f32((body + field::Actor_model) + field::ActorModel_motionTime)
                        < (0.5f32
                            * self
                                .f32((body + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        break 'cases1;
                    }
                    self.unlinkActors(body);
                    self.startFall(
                        body,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    self.put_i16(body + field::Actor_actionSubstep, 0);
                    {
                        let place = body + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !0x40000000);
                    };
                    self.put_i16(
                        body + field::Actor_actionStep,
                        self.i16(body + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.updateDefeatedActor(body);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
