use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setKnockdownTimer(&self, actor: i32, mut frames: i32) {
        frames = frames / 2;
        self.put_i16(actor + field::Actor_knockdownTimer, frames as i16);
    }
    pub(crate) fn advanceKnockdown(&self, actor: i32) {
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 6 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.landed(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x800000);
                        };
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        self.playMotion(
                            actor,
                            self.i16(actor + field::Actor_releaseMotion) as i32,
                            0,
                        );
                        self.put_i8(actor + field::Actor_knockdownStep, 2);
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.dropMissionItem(actor);
                    } else {
                        {
                            let place = (actor + field::Actor_displacement) + field::Vec4_y;
                            self.put_f32(
                                place,
                                self.f32(place) - self.f32(actor + field::Actor_velocityY),
                            );
                        };
                        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
                            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
                        }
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
                        }
                        self.moveActorForward(
                            actor,
                            self.f32(actor + field::Actor_slideAngle),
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
                    break 'cases1;
                }
                2 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800010);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, self.i16(actor + field::Actor_downMotion) as i32, 0);
                    self.setKnockdownTimer(actor, if self.isPlayer(actor) != 0 { 60 } else { 90 });
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn advanceSlidingFall(&self, actor: i32) {
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.put_i8(actor + field::Actor_knockdownStep, 1);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.landed(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !192);
                        };
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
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
                        self.dropMissionItem(actor);
                        self.put_i8(actor + field::Actor_knockdownStep, 2);
                    } else {
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            self.f32(actor + field::Actor_slideSpeed),
                        );
                        {
                            let place = actor + field::Actor_slideSpeed;
                            self.put_f32(
                                place,
                                self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                            );
                        };
                        {
                            let place = (actor + field::Actor_displacement) + field::Vec4_y;
                            self.put_f32(
                                place,
                                self.f32(place) - self.f32(actor + field::Actor_velocityY),
                            );
                        };
                        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
                            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
                        }
                        {
                            let place = actor + field::Actor_velocityY;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                        (6.0f32 * (2.0f32 * self.f32(actor + field::Actor_gravity)))
                                            / 5.0f32
                                    } else {
                                        2.0f32 * self.f32(actor + field::Actor_gravity)
                                    }),
                            );
                        };
                        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) > 0.0f32 {
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 64);
                            };
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) & !0x800000);
                            };
                        }
                    }
                    break 'cases1;
                }
                2 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800010);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 1024);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, self.i16(actor + field::Actor_downMotion) as i32, 0);
                    self.setKnockdownTimer(actor, if self.isPlayer(actor) != 0 { 30 } else { 60 });
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn advancePullHit(&self, actor: i32) {
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.put_i8(actor + field::Actor_knockdownStep, 1);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.landed(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x8000c0);
                        };
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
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
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i8(actor + field::Actor_knockdownStep, 2);
                        self.dropMissionItem(actor);
                    } else {
                        self.moveTowardAttacker(actor);
                    }
                    break 'cases1;
                }
                2 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800010);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 1024);
                    self.playMotion(actor, self.i16(actor + field::Actor_downMotion) as i32, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.setKnockdownTimer(actor, if self.isPlayer(actor) != 0 { 0 } else { 20 });
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn moveTowardAttacker(&self, actor: i32) {
        self.moveActorForward(
            actor,
            self.f32(actor + field::Actor_dropYaw),
            self.f32(actor + field::Actor_slideSpeed),
        );
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) - self.f32(actor + field::Actor_velocityY),
            );
        };
        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
        }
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
                self.put_u64(place, self.u64(place) & !0x800000);
            };
        }
    }
    pub(crate) fn setPullArc(&self, actor: i32) {
        let frames: f32 = 35.0f32;
        let source: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut height: f32 = self.f32((source + field::Actor_position) + field::Vec4_y)
            - self.f32((actor + field::Actor_position) + field::Vec4_y);
        height = height * 2.0f32;
        height = height / frames;
        self.put_f32(
            actor + field::Actor_gravity,
            -(height - (2.0f32 * self.f32(actor + field::Actor_velocityY))) / (frames - 1.0f32),
        );
        self.put_f32(
            actor + field::Actor_slideSpeed,
            self.squareRoot(self.distanceSquaredXZ(
                source + field::Actor_position,
                actor + field::Actor_position,
            )),
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(place, self.f32(place) - 70.0f32);
        };
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(place, self.f32(place) / frames);
        };
    }
    pub(crate) fn advanceRisingHit(&self, actor: i32) {
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_slideSpeed),
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(place, self.f32(place) * 0.9800000190734863f32);
        };
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_gravity;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    0.012000000104308128f32
                                } else {
                                    0.009999999776482582f32
                                }),
                        );
                    };
                    self.put_f32(actor + field::Actor_velocityY, 0.0f32);
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    {
                        let place = actor + field::Actor_gravity;
                        self.put_f32(place, self.f32(place) * 2.0f32);
                    };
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
                    if self.f32(actor + field::Actor_gravity) < -8.0f32 {
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    {
                        let place = actor + field::Actor_gravity;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    (0.800000011920929f32 * 6.0f32) / 5.0f32
                                } else {
                                    0.800000011920929f32
                                }),
                        );
                    };
                    self.put_f32(
                        (actor + field::Actor_displacement) + field::Vec4_y,
                        self.f32(actor + field::Actor_gravity),
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) > 0.0f32 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 64);
            };
        }
    }
    pub(crate) fn beginRisingHit(&self, actor: i32) {
        self.setActorMode(actor, 10);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !1472);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x800018);
        };
        self.alertOnAttack(actor, 0, actor + field::Actor_position);
        if self.isPlayer(actor) != 0 {
            self.emitNoise(actor + field::Actor_position, (2500 * 2500) as f32, 2, 7);
        }
    }
    pub(crate) fn advanceTumblingHit(&self, actor: i32) {
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i8(actor + field::Actor_knockdownStep, 2);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !(self.landed(actor) != 0) {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800000);
                    };
                    self.put_f32(
                        ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                        self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                    );
                    self.playMotion(actor, 48, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.startFall(
                        actor,
                        self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                        self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                    );
                    self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                    self.put_i8(actor + field::Actor_knockdownStep, 3);
                    self.dropMissionItem(actor);
                    return;
                }
                3 => {
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 15)
                        && !((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
                    {
                        self.put_u64(actor + field::Actor_actionFlags, 0x10400);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800010);
                        };
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.updateFall(actor) != 1 {
                        return;
                    }
                    self.stopFall(actor);
                    self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, self.i16(actor + field::Actor_downMotion) as i32, 0);
                    self.setKnockdownTimer(actor, if self.isPlayer(actor) != 0 { 60 } else { 60 });
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.updateKnockdown(actor);
                    return;
                }
                _ => {}
            }
            break;
        }
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) - self.f32(actor + field::Actor_velocityY),
            );
        };
        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
        }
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
        }
        self.moveActorForward(
            actor,
            self.f32(actor + field::Actor_slideAngle),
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
    pub(crate) fn moveLaunchArc(&self, actor: i32) {
        let mut time: f32 = self.i16(actor + field::Actor_actionTimer) as f32;
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            time = time * 1.2000000476837158f32;
        }
        self.put_f32(
            (actor + field::Actor_displacement) + field::Vec4_y,
            -(self.f32(actor + field::Actor_velocityY)
                - (time * (self.f32(actor + field::Actor_gravity) * time))),
        );
        self.put_i16(
            actor + field::Actor_actionTimer,
            self.i16(actor + field::Actor_actionTimer).wrapping_add(1),
        );
        self.moveActorForward(
            actor,
            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            self.f32(actor + field::Actor_slideSpeed),
        );
    }
    pub(crate) fn advanceLaunchArc(&self, actor: i32) {
        self.moveLaunchArc(actor);
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) > 0.0f32 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 64);
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !0x800000);
            };
        }
    }
    pub(crate) fn lieDownAfterLaunch(&self, actor: i32) {
        self.playMotion(actor, 61, 0);
        self.put_i16(actor + field::Actor_downMotion, 61);
        self.put_i16(actor + field::Actor_riseMotion, 62);
        self.put_i8(actor + field::Actor_knockdownPhase, 0);
        self.put_i16(actor + field::Actor_actionSubstep, 0);
        self.setKnockdownTimer(actor, if self.isPlayer(actor) != 0 { 30 } else { 60 });
        self.put_i8(
            actor + field::Actor_knockdownStep,
            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
        );
    }
    pub(crate) fn advanceFrontLaunch(&self, actor: i32) {
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.playMotionDirect(actor, 49, 3);
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    self.advanceLaunchArc(actor);
                    break 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.playMotionDirect(actor, 50, 16);
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    self.advanceLaunchArc(actor);
                    break 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.playMotionDirect(actor, 51, 16);
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.landed(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x8000c0);
                        };
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        self.playMotion(actor, 42, 4);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                        self.put_i8(actor + field::Actor_knockdownStep, 4);
                        self.dropMissionItem(actor);
                    } else {
                        self.advanceLaunchArc(actor);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.put_u64(actor + field::Actor_actionFlags, 0x10400);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800010);
                    };
                    self.lieDownAfterLaunch(actor);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn advanceRearLaunch(&self, actor: i32) {
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                        self.playMotionDirect(actor, 49, 3);
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.playMotionDirect(actor, 50, 16);
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    self.advanceLaunchArc(actor);
                    break 'cases1;
                }
                2 => {
                    if self.landed(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x8000c0);
                        };
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.playMotion(actor, 42, 12);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x10400);
                        self.dropMissionItem(actor);
                        self.put_i8(actor + field::Actor_knockdownStep, 3);
                    } else {
                        self.advanceLaunchArc(actor);
                    }
                    break 'cases1;
                }
                3 => {
                    self.moveActorForward(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        6.0f32,
                    );
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !16);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.lieDownAfterLaunch(actor);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn advanceRepeatLaunch(&self, actor: i32) {
        let mut choice1 = self.i8(actor + field::Actor_knockdownStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.playMotionDirect(actor, 50, 24);
                        self.put_i8(
                            actor + field::Actor_knockdownStep,
                            self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                        );
                    }
                    self.moveLaunchArc(actor);
                    if self.f32((actor + field::Actor_displacement) + field::Vec4_y) >= 0.0f32 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 64);
                        };
                    }
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.i16(actor + field::Actor_actionTimer) as i32)
                        > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            7
                        })
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x800000);
                        };
                    }
                    if self.landed(actor) != 0 {
                        self.put_u64(actor + field::Actor_actionFlags, 0x10400);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x8000c0);
                        };
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32((actor + field::Actor_landingPoint) + field::Vec4_y),
                        );
                        self.startFall(
                            actor,
                            self.f32((data::fallPresets + 64) + field::FallPreset_lift),
                            self.f32((data::fallPresets + 64) + field::FallPreset_gravity),
                        );
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.playMotion(actor, 42, 12);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i8(actor + field::Actor_knockdownStep, 2);
                        self.dropMissionItem(actor);
                    } else {
                        self.moveLaunchArc(actor);
                        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) >= 0.0f32 {
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 64);
                            };
                        }
                    }
                    break 'cases1;
                }
                2 => {
                    if !((self.u32(actor + field::Actor_flags) & 0x40000000) != 0) {
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            6.0f32,
                        );
                    }
                    if self.updateFall(actor) != 1 {
                        break 'cases1;
                    }
                    self.stopFall(actor);
                    self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800010);
                    };
                    self.lieDownAfterLaunch(actor);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.put_i8(
                        actor + field::Actor_knockdownStep,
                        self.i8(actor + field::Actor_knockdownStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
