use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor01Grab66(&self, actor: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginLift(actor);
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
                    self.alignLift(actor, victim, 186, 0);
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
                    self.startKillCamera(actor, victim, 32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 27 {
                        self.unlinkActors(actor);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.checkGrabBreak(actor, victim, 67) != 0 {
                        break 'cases1;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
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
                    self.stopKillCamera(actor, 0x20000000);
                    self.put_i16(actor + field::Actor_actionStep, 5);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if ((self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - self.f32((victim + field::Actor_position) + field::Vec4_y))
                        as f32)
                        .abs()
                        > 220.0f32
                    {
                        self.put_i16(actor + field::Actor_stance, 0);
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.setActorYaw(
                            actor,
                            self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        if 188 != 0 {
                            self.playMotion(actor, 188, 0);
                        }
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                    break 'cases1;
                }
                6 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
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
    pub(crate) fn actor03Grab66(&self, actor: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginLift(actor);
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
                    self.alignLift(actor, victim, 186, 0);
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
                    self.startKillCamera(actor, victim, 32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 27 {
                        self.unlinkActors(actor);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.checkGrabBreak(actor, victim, 67) != 0 {
                        break 'cases1;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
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
                    self.stopKillCamera(actor, 0x20000000);
                    self.put_i16(actor + field::Actor_actionStep, 5);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if ((self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - self.f32((victim + field::Actor_position) + field::Vec4_y))
                        as f32)
                        .abs()
                        > 220.0f32
                    {
                        self.put_i16(actor + field::Actor_stance, 0);
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.setActorYaw(
                            actor,
                            self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        if 0 != 0 {
                            self.playMotion(actor, 0, 0);
                        }
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                    break 'cases1;
                }
                6 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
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
}
