use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn grabWithVolley(&self, actor: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if !(self.i16(victim + field::Actor_actionStep) != 0) {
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
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.startVolley10112(actor, self.i32(actor + field::Actor_action) as i16),
                    );
                    self.startKillCamera(actor, victim, 43);
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.setModelRotation(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_rotation,
                        actor,
                    );
                    self.playMotion(actor, 233, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !512);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x4000);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, victim, 105) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn reactToVolleyGrab(&self, actor: i32) {
        let locals = self.locals(16);
        let mut attacker: i32 = 0;
        let noise = locals.at(0);
        attacker = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 0x40000000000);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.bearing(
                            self.f32((attacker + field::Actor_position) + field::Vec4_x)
                                - self.f32((actor + field::Actor_position) + field::Vec4_x),
                            self.f32((attacker + field::Actor_position) + field::Vec4_z)
                                - self.f32((actor + field::Actor_position) + field::Vec4_z),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    self.playPartnerMotion(actor, 234, 0);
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
                    self.put_u16(actor + field::Actor_reaction, 1);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if self.checkGrabBreak(actor, attacker, 104) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.playMotion(actor, 225, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !512);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, 104) != 0 {
                        break 'cases1;
                    }
                    self.defaultVector(noise);
                    if ((self.u32(actor + field::Actor_flags) & 0x1000000) != 0)
                        || (self.hearNoise(actor, noise) == 2)
                    {
                        self.playMotion(actor, 226, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 4, 4);
                    }
                }
                _ => {}
            }
        }
    }
}
