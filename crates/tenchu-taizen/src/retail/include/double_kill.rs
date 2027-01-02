use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn doubleDropKill(
        &self,
        actor: i32,
        motion: i32,
        blend: i32,
        secondCamera: i32,
        firstCamera: i32,
    ) {
        let locals = self.locals(16);
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let position = locals.at(0);
        let mut entry: i32 = 0;
        let mut offset: f32 = 0.0f32;
        first = self.i32(actor + field::Actor_victim);
        second = self.i32(actor + field::Actor_secondVictim);
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 0);
        self.defaultVector(position);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                if !(1 != 0) {
                    self.put_i16(actor + field::Actor_killFrame, 0);
                }
                self.put_u64(actor + field::Actor_actionFlags, 512);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_f32(
                    actor + field::Actor_grabYaw,
                    self.directionFromVictim(actor, first),
                );
                self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                entry = self.i32(actor + field::Actor_motions) + motion * 6;
                self.sampleMotionPosition(
                    position,
                    self.u16(entry + field::ActorMotion_bankIndex) as i32,
                    actor + field::Actor_model,
                    self.u16(entry + field::ActorMotion_clipIndex) as i32,
                    0,
                );
                self.put_f32(
                    position + field::Vec4_x,
                    self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                );
                {
                    let place = position + field::Vec4_y;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + self.f32(
                                ((first + field::Actor_model) + field::ActorModel_position)
                                    + field::Vec4_y,
                            ),
                    );
                };
                self.put_f32(
                    position + field::Vec4_z,
                    self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                );
                self.setModelPosition(actor + field::Actor_model, position, actor);
                self.playMotion(actor, motion, 0);
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 4);
                };
                self.put_i16(actor + field::Actor_killFrame, 0);
                self.startKillCamera(actor, first, firstCamera);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
                return;
            }
            1 => {
                self.updateKillBonus(actor, first, second, motion, 0);
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, self.i16(actor + field::Actor_singleMotion) as i32, 0);
                    match self.i16(actor + field::Actor_singleMotion) as i32 {
                        176 => offset = 3.1415927410125732f32,
                        _ => offset = 0.0f32,
                    }
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.directionFromVictim(actor, second),
                    );
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.wrapAngle(self.f32(actor + field::Actor_grabYaw) - offset),
                    );
                    if 1 != 0 {
                        self.put_f32(
                            (actor + field::Actor_position) + field::Vec4_x,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_position)
                                    + field::Vec4_x,
                            ),
                        );
                        self.put_f32(
                            (actor + field::Actor_position) + field::Vec4_z,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_position)
                                    + field::Vec4_z,
                            ),
                        );
                        self.setModelPosition(
                            actor + field::Actor_model,
                            actor + field::Actor_position,
                            actor,
                        );
                    } else {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (actor + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.put_i16(actor + field::Actor_bonusStep, 0);
                    self.startKillCamera(actor, second, secondCamera);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                if (self.u32(actor + field::Actor_pressed) & 0x20000) != 0 {
                    self.interruptKill(actor, 1);
                }
            }
            2 => {
                self.updateKillBonus(actor, second, first, motion, 1);
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !512);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x200000);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    if 1 != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                    }
                    self.blendToIdle(actor, blend, blend);
                } else if (self.u32(actor + field::Actor_pressed) & 0x20000) != 0 {
                    self.interruptKill(actor, 1);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn doubleKill(
        &self,
        actor: i32,
        motion: i32,
        blend: i32,
        secondCamera: i32,
        firstCamera: i32,
    ) {
        let mut offset: f32 = 0.0f32;
        let first: i32 = self.i32(actor + field::Actor_victim);
        let second: i32 = self.i32(actor + field::Actor_secondVictim);
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 0);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                if !(0 != 0) {
                    self.put_i16(actor + field::Actor_killFrame, 0);
                }
                self.put_u64(actor + field::Actor_actionFlags, 512);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_f32(
                    actor + field::Actor_grabYaw,
                    self.directionFromVictim(actor, first),
                );
                self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                self.playMotion(actor, motion, 0);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.startKillCamera(actor, first, firstCamera);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
                return;
            }
            1 => {
                self.updateKillBonus(actor, first, second, motion, 0);
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, self.i16(actor + field::Actor_singleMotion) as i32, 0);
                    match self.i16(actor + field::Actor_singleMotion) as i32 {
                        168 => offset = 3.1415927410125732f32,
                        _ => offset = 0.0f32,
                    }
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.directionFromVictim(actor, second),
                    );
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.wrapAngle(self.f32(actor + field::Actor_grabYaw) - offset),
                    );
                    if 0 != 0 {
                        self.put_f32(
                            (actor + field::Actor_position) + field::Vec4_x,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_position)
                                    + field::Vec4_x,
                            ),
                        );
                        self.put_f32(
                            (actor + field::Actor_position) + field::Vec4_z,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_position)
                                    + field::Vec4_z,
                            ),
                        );
                        self.setModelPosition(
                            actor + field::Actor_model,
                            actor + field::Actor_position,
                            actor,
                        );
                    } else {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (actor + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.put_i16(actor + field::Actor_bonusStep, 0);
                    self.startKillCamera(actor, second, secondCamera);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                if (self.u32(actor + field::Actor_pressed) & 0x20000) != 0 {
                    self.interruptKill(actor, 1);
                }
            }
            2 => {
                self.updateKillBonus(actor, second, first, motion, 1);
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !512);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x200000);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    if 0 != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                    }
                    self.blendToIdle(actor, blend, blend);
                } else if (self.u32(actor + field::Actor_pressed) & 0x20000) != 0 {
                    self.interruptKill(actor, 1);
                }
            }
            _ => {}
        }
    }
}
