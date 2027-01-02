use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn playMotion(&self, actor: i32, motion: i32, blend: i32) {
        let mut adjust: i32 = 1;
        let entry: i32 = self.i32(actor + field::Actor_motions) + motion * 6;
        if (self.u64(actor + field::Actor_actionFlags) & 0x20000000000000) != 0 {
            adjust = 0;
        }
        if ((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
            && !((self.u64(actor + field::Actor_actionFlags) & 64) != 0)
        {
            self.startAirClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                actor,
                1,
                adjust,
            );
        } else if (blend / 2) != 0 {
            self.blendClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                blend / 2,
                actor,
            );
        } else {
            self.startClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                actor,
            );
        }
        self.put_i32(actor + field::Actor_motion, motion);
        self.put_i8(actor + field::Actor_motionEvents, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !(4 | 0x20000000));
        };
        self.resetMotionState(
            actor + field::Actor_track,
            self.i16(entry + field::ActorMotion_bank) as i32,
            self.i16(entry + field::ActorMotion_clip) as i32,
        );
    }
    pub(crate) fn playMotionDirect(&self, actor: i32, motion: i32, blend: i32) {
        let entry: i32 = self.i32(actor + field::Actor_motions) + motion * 6;
        if (blend / 2) != 0 {
            self.blendClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                blend / 2,
                actor,
            );
        } else {
            self.startClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                actor,
            );
        }
        self.put_i32(actor + field::Actor_motion, motion);
        self.put_i8(actor + field::Actor_motionEvents, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !(4 | 0x20000000));
        };
        self.resetMotionState(
            actor + field::Actor_track,
            self.i16(entry + field::ActorMotion_bank) as i32,
            self.i16(entry + field::ActorMotion_clip) as i32,
        );
    }
    pub(crate) fn playPartnerMotion(&self, actor: i32, motion: i32, blend: i32) {
        let mut adjust: i32 = 1;
        let entry: i32 = self.i32(actor + field::Actor_partnerMotions) + motion * 6;
        if (self.u64(actor + field::Actor_actionFlags) & 0x20000000000000) != 0 {
            adjust = 0;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
            self.startAirClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                actor,
                1,
                adjust,
            );
        } else if (blend / 2) != 0 {
            self.blendClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                blend / 2,
                actor,
            );
        } else {
            self.startClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                actor,
            );
        }
        self.put_i32(actor + field::Actor_motion, motion);
        self.put_i8(actor + field::Actor_motionEvents, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !4);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x20000000);
        };
        self.resetMotionState(
            actor + field::Actor_track,
            self.i16(entry + field::ActorMotion_bank) as i32,
            self.i16(entry + field::ActorMotion_clip) as i32,
        );
    }
    pub(crate) fn hasActorAction(&self, actor: i32, action: i32) -> i32 {
        (self.i32(
            self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_actions)
                + action * 4,
        ) != 0) as i32
    }
    pub(crate) fn playPartnerMotionDirect(&self, actor: i32, motion: i32, blend: i32) {
        let entry: i32 = self.i32(actor + field::Actor_partnerMotions) + motion * 6;
        if (blend / 2) != 0 {
            self.blendClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                blend / 2,
                actor,
            );
        } else {
            self.startClip(
                actor + field::Actor_model,
                self.u16(entry + field::ActorMotion_bankIndex) as i32,
                self.u16(entry + field::ActorMotion_clipIndex) as u32,
                actor,
            );
        }
        self.put_i32(actor + field::Actor_motion, motion);
        self.put_i8(actor + field::Actor_motionEvents, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !4);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x20000000);
        };
        self.resetMotionState(
            actor + field::Actor_track,
            self.i16(entry + field::ActorMotion_bank) as i32,
            self.i16(entry + field::ActorMotion_clip) as i32,
        );
    }
    pub(crate) fn motionEnded(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_statusFlags) & 4) != 0 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !4);
            };
            return 1;
        }
        0
    }
    pub(crate) fn stopFall(&self, actor: i32) {
        if (self.u64(actor + field::Actor_statusFlags) & 32) != 0 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !224);
            };
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !4);
            };
        }
    }
    pub(crate) fn startFall(&self, actor: i32, velocity: f32, gravity: f32) {
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 120);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !128);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.put_i16(actor + field::Actor_fallStep, 0);
        self.put_f32(
            actor + field::Actor_initialVelocityY,
            self.put_f32(actor + field::Actor_velocityY, velocity),
        );
        self.put_f32(actor + field::Actor_gravity, gravity);
        self.put_f32(actor + field::Actor_fallDistance, 0.0f32);
    }
    pub(crate) fn updateFall(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
            if (self.u64(actor + field::Actor_statusFlags) & 128) != 0 {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !128);
                };
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) & !4);
                };
                self.put_f32(
                    actor + field::Actor_velocityY,
                    self.f32(actor + field::Actor_initialVelocityY),
                );
                if self.motionEnded(actor) != 0 {
                    return 1;
                }
            } else {
                if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
                    self.put_f32(actor + field::Actor_velocityY, -45.0f32);
                }
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_y;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(actor + field::Actor_velocityY),
                    );
                };
                {
                    let place = actor + field::Actor_velocityY;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(actor + field::Actor_gravity),
                    );
                };
                if self.motionEnded(actor) != 0 {
                    return 2;
                }
            }
        } else if self.motionEnded(actor) != 0 {
            return 1;
        }
        0
    }
    pub(crate) fn landed(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_statusFlags) & 128) != 0 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !192);
            };
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !4);
            };
            return 1;
        }
        0
    }
    pub(crate) fn resetActorMovement(&self, actor: i32) {
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x128000b8);
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!64) as u32));
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        if ((self.i16(actor + field::Actor_stance) as i32) != 40)
            && ((self.i16(actor + field::Actor_stance) as i32) != 41)
        {
            self.put_i16(actor + field::Actor_stance, 0);
        }
        if self.f32((actor + field::Actor_rotation) + field::Vec4_x) != 0.0f32 {
            self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 2048);
            };
        }
    }
    pub(crate) fn applyModelFlags(&self, actor: i32) {
        let model: i32 = actor + field::Actor_model;
        if self.u32(self.i32(actor + field::Actor_profile) + field::ActorProfile_modelFlags) != 0 {
            {
                let place = model + field::ActorModel_parts;
                self.put_u32(
                    place,
                    self.u32(place)
                        | self.u32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_modelFlags,
                        ),
                );
            };
        }
    }
    pub(crate) fn moveActorForward(&self, actor: i32, yaw: f32, distance: f32) {
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_x;
            self.put_f32(place, self.f32(place) - (distance * self.angleSin(yaw)));
        };
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_z;
            self.put_f32(place, self.f32(place) - (distance * self.angleCos(yaw)));
        };
    }
    pub(crate) fn turnActor(&self, actor: i32, angle: f32) {
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.wrapAngle(self.f32((actor + field::Actor_rotation) + field::Vec4_y) + angle),
        );
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 2048);
        };
    }
    pub(crate) fn setActorYaw(&self, actor: i32, yaw: f32) {
        self.put_f32((actor + field::Actor_rotation) + field::Vec4_y, yaw);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 2048);
        };
    }
    pub(crate) fn advanceFallOnMotionEnd(&self, actor: i32) -> i32 {
        if self.motionEnded(actor) != 0 {
            if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                if (self.u64(actor + field::Actor_statusFlags) & 128) != 0 {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !128);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    self.put_f32(
                        actor + field::Actor_velocityY,
                        self.f32(actor + field::Actor_initialVelocityY),
                    );
                    return 1;
                }
                if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
                    self.put_f32(actor + field::Actor_velocityY, -45.0f32);
                }
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_y;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(actor + field::Actor_velocityY),
                    );
                };
                {
                    let place = actor + field::Actor_velocityY;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(actor + field::Actor_gravity),
                    );
                };
            } else {
                return 1;
            }
        }
        0
    }
    pub(crate) fn applyScaledMovement(&self, actor: i32, yaw: f32, mut speed: f32, airScale: f32) {
        if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
            speed = speed * airScale;
        }
        self.moveActorForward(actor, yaw, speed);
    }
}
