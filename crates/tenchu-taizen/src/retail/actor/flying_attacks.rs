use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor10ReverseAttack(&self, actor: i32) {
        let locals = self.locals(96);
        let shot = locals.at(0);
        let mut dest: i32 = 0;
        self.memset(shot, 0, 96);
        self.put_f32(shot + 0, 0.0f32);
        self.put_f32(shot + 4, 0.0f32);
        self.put_f32(shot + 8, 0.0f32);
        self.put_f32(shot + 12, 1.0f32);
        self.put_f32(shot + 16, 0.0f32);
        self.put_f32(shot + 20, 0.0f32);
        self.put_f32(shot + 24, 0.0f32);
        self.put_f32(shot + 28, 1.0f32);
        self.put_f32(shot + 32, 0.0f32);
        self.put_f32(shot + 36, 0.0f32);
        self.put_f32(shot + 40, 0.0f32);
        self.put_f32(shot + 44, 1.0f32);
        self.put_i32(shot + 48, 0);
        self.put_u32(shot + 52, 0x22016);
        self.put_f32(shot + 56, 10.0f32);
        self.put_f32(shot + 60, 30.0f32);
        self.put_f32(shot + 64, -200.0f32);
        self.put_i16(shot + 68, 0x4e20);
        self.put_i16(shot + 70, 0);
        self.put_i32(shot + 72, 0x278d);
        self.put_i32(shot + 76, 107);
        self.put_i32(shot + 80, 107);
        self.put_i32(shot + 84, 0);
        self.put_i32(shot + 88, 13);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 148, 2);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 148 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_x,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleSin(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_y,
                        0.0f32,
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_z,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleCos(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_w,
                        1.0f32,
                    );
                    dest = shot + field::FlyingHitSpec_rotation;
                    self.storeVector(
                        dest,
                        (actor + field::Actor_model) + field::ActorModel_rotation,
                    );
                    dest = shot + field::FlyingHitSpec_position;
                    self.storeVector(dest, (actor + 80) + field::Actor_collisionCenter);
                    self.put_i32(shot + field::FlyingHitSpec_owner, actor);
                    self.spawnFlyingHit(shot);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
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
    pub(crate) fn actor106Attack53(&self, actor: i32) {
        let locals = self.locals(96);
        let shot = locals.at(0);
        let mut dest: i32 = 0;
        self.memset(shot, 0, 96);
        self.put_f32(shot + 0, 0.0f32);
        self.put_f32(shot + 4, 0.0f32);
        self.put_f32(shot + 8, 0.0f32);
        self.put_f32(shot + 12, 1.0f32);
        self.put_f32(shot + 16, 0.0f32);
        self.put_f32(shot + 20, 0.0f32);
        self.put_f32(shot + 24, 0.0f32);
        self.put_f32(shot + 28, 1.0f32);
        self.put_f32(shot + 32, 0.0f32);
        self.put_f32(shot + 36, 0.0f32);
        self.put_f32(shot + 40, 0.0f32);
        self.put_f32(shot + 44, 1.0f32);
        self.put_i32(shot + 48, 0);
        self.put_u32(shot + 52, 0x22016);
        self.put_f32(shot + 56, 10.0f32);
        self.put_f32(shot + 60, 30.0f32);
        self.put_f32(shot + 64, -200.0f32);
        self.put_i16(shot + 68, 0x4e20);
        self.put_i16(shot + 70, 0);
        self.put_i32(shot + 72, 0x278d);
        self.put_i32(shot + 76, 107);
        self.put_i32(shot + 80, 107);
        self.put_i32(shot + 84, 0);
        self.put_i32(shot + 88, 13);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 173, 2);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 173 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_x,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleSin(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_y,
                        0.0f32,
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_z,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleCos(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_w,
                        1.0f32,
                    );
                    dest = shot + field::FlyingHitSpec_rotation;
                    self.storeVector(
                        dest,
                        (actor + field::Actor_model) + field::ActorModel_rotation,
                    );
                    dest = shot + field::FlyingHitSpec_position;
                    self.storeVector(dest, (actor + 80) + field::Actor_collisionCenter);
                    self.put_i32(shot + field::FlyingHitSpec_owner, actor);
                    self.spawnFlyingHit(shot);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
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
    pub(crate) fn actor13Attack61(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 148, 2);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.put_f32(
                        (data::actor13Shot + field::FlyingHitSpec_velocity) + field::Vec4_x,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleSin(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (data::actor13Shot + field::FlyingHitSpec_velocity) + field::Vec4_y,
                        0.0f32,
                    );
                    self.put_f32(
                        (data::actor13Shot + field::FlyingHitSpec_velocity) + field::Vec4_z,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleCos(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (data::actor13Shot + field::FlyingHitSpec_velocity) + field::Vec4_w,
                        1.0f32,
                    );
                    self.jointPosition(
                        data::actor13Shot + field::FlyingHitSpec_position,
                        actor + field::Actor_model,
                        6,
                    );
                    self.put_i32(data::actor13Shot + field::FlyingHitSpec_owner, actor);
                    self.spawnFlyingHit(data::actor13Shot);
                    self.put_i16(actor + field::Actor_shotTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if ({
                    let place = actor + field::Actor_shotTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_add(1));
                    changed
                } as i32)
                    >= (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        20
                    } else {
                        24
                    })
                {
                    self.playMotion(actor, 148 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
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
    pub(crate) fn actor109Attack61(&self, actor: i32) {
        let locals = self.locals(96);
        let shot = locals.at(0);
        self.memset(shot, 0, 96);
        self.put_f32(shot + 0, 0.0f32);
        self.put_f32(shot + 4, 0.0f32);
        self.put_f32(shot + 8, 0.0f32);
        self.put_f32(shot + 12, 1.0f32);
        self.put_f32(shot + 16, 0.0f32);
        self.put_f32(shot + 20, 0.0f32);
        self.put_f32(shot + 24, 0.0f32);
        self.put_f32(shot + 28, 1.0f32);
        self.put_f32(shot + 32, 0.0f32);
        self.put_f32(shot + 36, 0.0f32);
        self.put_f32(shot + 40, 0.0f32);
        self.put_f32(shot + 44, 1.0f32);
        self.put_i32(shot + 48, 0);
        self.put_u32(shot + 52, 0x22016);
        self.put_f32(shot + 56, 10.0f32);
        self.put_f32(shot + 60, 30.0f32);
        self.put_f32(shot + 64, 30.0f32);
        self.put_i16(shot + 68, 0x4e20);
        self.put_i16(shot + 70, 0);
        self.put_i32(shot + 72, 0x278d);
        self.put_i32(shot + 76, 108);
        self.put_i32(shot + 80, -1);
        self.put_i32(shot + 84, 24);
        self.put_i32(shot + 88, 35);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 173, 2);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_x,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleSin(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_y,
                        0.0f32,
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_z,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            72.0f32
                        } else {
                            60.0f32
                        }) * -self.angleCos(self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        )),
                    );
                    self.put_f32(
                        (shot + field::FlyingHitSpec_velocity) + field::Vec4_w,
                        1.0f32,
                    );
                    self.jointPosition(
                        shot + field::FlyingHitSpec_position,
                        actor + field::Actor_model,
                        6,
                    );
                    self.put_i32(shot + field::FlyingHitSpec_owner, actor);
                    self.spawnFlyingHit(shot);
                    self.put_i16(actor + field::Actor_shotTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if ({
                    let place = actor + field::Actor_shotTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_add(1));
                    changed
                } as i32)
                    >= (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        20
                    } else {
                        24
                    })
                {
                    self.playMotion(actor, 173 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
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
