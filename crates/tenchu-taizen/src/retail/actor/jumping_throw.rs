use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn launchJumpingThrow(&self, actor: i32, speed: f32) {
        self.put_f32(actor + field::Actor_velocityY, 12.0f32);
        self.put_f32(actor + field::Actor_gravity, 0.6000000238418579f32);
        self.put_f32(actor + field::Actor_slideSpeed, speed);
        self.put_f32(actor + field::Actor_slideDecay, 0.9800000190734863f32);
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn advanceJumpingAttack(&self, actor: i32) {
        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
        }
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) - self.f32(actor + field::Actor_velocityY),
            );
        };
        {
            let place = actor + field::Actor_velocityY;
            self.put_f32(
                place,
                self.f32(place) - self.f32(actor + field::Actor_gravity),
            );
        };
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) > 0.0f32 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 64);
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !256);
            };
        }
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
            self.f32(actor + field::Actor_slideSpeed),
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(
                place,
                self.f32(place) * self.f32(actor + field::Actor_slideDecay),
            );
        };
    }
    pub(crate) fn actor00Grab68(&self, actor: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 8192 | 4);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800100);
                    };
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
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.wrapAngle(
                            self.f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.playMotionDirect(actor, 141, 0);
                    self.launchJumpingThrow(actor, 8.0f32);
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    self.advanceJumpingAttack(actor);
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.landed(actor) != 0 {
                        self.unlinkActors(actor);
                        self.setActorYaw(
                            actor,
                            self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        self.playMotionDirect(actor, 143, 0);
                        self.startKillCamera(actor, victim, 31);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 512);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        self.advanceJumpingAttack(actor);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !512);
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
    pub(crate) fn actor00Grabbed69(&self, actor: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 8192 | 4);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800018);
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
                            self.f32((attacker + field::Actor_collisionRotation) + field::Vec4_y)
                                + 3.1415927410125732f32,
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    self.playPartnerMotionDirect(actor, 142, 0);
                    self.launchJumpingThrow(actor, -8.0f32);
                }
                1 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    self.advanceJumpingAttack(actor);
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, 68) != 0 {
                        break 'cases1;
                    }
                    if self.landed(actor) != 0 {
                        self.playPartnerMotionDirect(actor, 144, 0);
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
                    } else {
                        self.advanceJumpingAttack(actor);
                    }
                }
                3 => {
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
                        self.playMotion(actor, 183, 2);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.put_i16(actor + field::Actor_riseMotion, 64);
                        self.put_i8(actor + field::Actor_knockdownPhase, 1);
                        self.setKnockdownTimer(actor, 30);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                4 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor00Attack61(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_i16(actor + field::Actor_stance, 0);
                self.playMotion(actor, 90, 2);
                self.put_u64(actor + field::Actor_actionFlags, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 24);
                };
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
                    self.playMotion(actor, 91, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 16 | 4);
                    self.put_f32(actor + field::Actor_velocityY, 26.0f32);
                    self.put_f32(actor + field::Actor_gravity, 2.0f32);
                    self.put_f32(actor + field::Actor_slideSpeed, 14.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.9700000286102295f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.landed(actor) != 0 {
                    self.playMotion(actor, 145, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                } else {
                    self.advanceJumpingAttack(actor);
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
}
