use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor05Grab70(&self, actor: i32) {
        let locals = self.locals(16);
        let offset = locals.at(0);
        let mut victim: i32 = 0;
        self.memset(offset, 0, 16);
        self.put_f32(offset + 0, 0.0f32);
        self.put_f32(offset + 4, 15.0f32);
        self.put_f32(offset + 8, 0.0f32);
        self.put_f32(offset + 12, 1.0f32);
        victim = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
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
                    self.put_u64(actor + field::Actor_actionFlags, 8192 | 4);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.linkActors(actor, victim);
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.playMotion(actor, 144, 0);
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
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 7 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        return;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 47 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        return;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !2) as i8);
                        };
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 125 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        return;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !2) as i8);
                        };
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 132 {
                        self.unlinkActors(actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                6 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.put_f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_x,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                                    + field::Vec4_x,
                            ),
                        );
                        self.put_f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_z,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                                    + field::Vec4_z,
                            ),
                        );
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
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
    pub(crate) fn actor101Grab70(&self, actor: i32) {
        let locals = self.locals(16);
        let offset = locals.at(0);
        let mut victim: i32 = 0;
        self.memset(offset, 0, 16);
        self.put_f32(offset + 0, 0.0f32);
        self.put_f32(offset + 4, 15.0f32);
        self.put_f32(offset + 8, 0.0f32);
        self.put_f32(offset + 12, 1.0f32);
        victim = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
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
                    self.put_u64(actor + field::Actor_actionFlags, 8192 | 4);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.linkActors(actor, victim);
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.playMotion(actor, 169, 0);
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
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 7 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        return;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 47 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        return;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !2) as i8);
                        };
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 125 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        return;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.createEffect(112, 0, 0, actor, 23);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !2) as i8);
                        };
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 132 {
                        self.unlinkActors(actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                6 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.put_f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_x,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                                    + field::Vec4_x,
                            ),
                        );
                        self.put_f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_z,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                                    + field::Vec4_z,
                            ),
                        );
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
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
}
