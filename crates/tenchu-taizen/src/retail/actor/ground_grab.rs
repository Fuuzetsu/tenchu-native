use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn lowerGrab(&self, actor: i32, position: i32) {
        let mut height: f32 = 0.0f32;
        let probe: i32 = position;
        self.storeVector(
            probe,
            (actor + field::Actor_model) + field::ActorModel_rootPosition,
        );
        height = self.ceilingHeight(position, 0, 0x40000, 0);
        if height > -9995.0f32 {
            self.put_f32(position + field::Vec4_y, 5.0f32 + height);
        } else {
            {
                let place = position + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 200.0f32);
            };
        }
        height = self.terrainHeight(position, 0, 0x20000, 0);
        if self.f32(((actor + field::Actor_model) + field::ActorModel_rootPosition) + field::Vec4_y)
            > height
        {
            self.put_f32(position + field::Vec4_y, height);
        } else {
            self.put_f32(
                position + field::Vec4_y,
                self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_rootPosition) + field::Vec4_y,
                ),
            );
        }
        self.setModelPosition(actor + field::Actor_model, position, actor);
    }
    pub(crate) fn actor105Grab70(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if self.i32(victim + field::Actor_action) != 71 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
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
                    self.alignGrab(actor, victim);
                    self.playMotion(actor, 190, 0);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        break 'cases1;
                    }
                    if self.i32(victim + field::Actor_action) != 71 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 8, 8);
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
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
    pub(crate) fn actor09Grab70(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if self.i32(victim + field::Actor_action) != 71 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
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
                    self.alignGrab(actor, victim);
                    self.playMotion(actor, 144, 0);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, 71) != 0 {
                        break 'cases1;
                    }
                    if self.i32(victim + field::Actor_action) != 71 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 8, 8);
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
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
    pub(crate) fn actor14Grab68(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if self.i32(victim + field::Actor_action) != 69 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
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
                    self.alignGrab(actor, victim);
                    self.playMotion(actor, 143, 0);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.i32(victim + field::Actor_action) != 69 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 8, 8);
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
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
    pub(crate) fn actor54Grab68(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if self.i32(victim + field::Actor_action) != 69 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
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
                    self.alignGrab(actor, victim);
                    self.playMotion(actor, 89, 0);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.i32(victim + field::Actor_action) != 69 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 8, 8);
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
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
    pub(crate) fn actor04Grab68(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if 1 != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                    }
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
                    self.put_i16(
                        actor + field::Actor_stance,
                        (if 1 != 0 { 4 } else { 0 }) as i16,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self
                                    .f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    if 1 != 0 {
                        self.playMotionDirect(actor, 142, 2);
                        self.startFall(actor, 0.0f32, 0.0f32);
                    } else {
                        self.playMotion(actor, 142, 2);
                    }
                    self.linkActors(actor, victim);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabEscape(actor, victim) != 0 {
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
    pub(crate) fn actor07Grab68(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if 0 != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                    }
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
                    self.put_i16(
                        actor + field::Actor_stance,
                        (if 0 != 0 { 4 } else { 0 }) as i16,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self
                                    .f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    if 0 != 0 {
                        self.playMotionDirect(actor, 145, 2);
                        self.startFall(actor, 0.0f32, 0.0f32);
                    } else {
                        self.playMotion(actor, 145, 2);
                    }
                    self.linkActors(actor, victim);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabEscape(actor, victim) != 0 {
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
    pub(crate) fn actor50Grab68(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if 1 != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                    }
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
                    self.put_i16(
                        actor + field::Actor_stance,
                        (if 1 != 0 { 4 } else { 0 }) as i16,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self
                                    .f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    if 1 != 0 {
                        self.playMotionDirect(actor, 167, 2);
                        self.startFall(actor, 0.0f32, 0.0f32);
                    } else {
                        self.playMotion(actor, 167, 2);
                    }
                    self.linkActors(actor, victim);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabEscape(actor, victim) != 0 {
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
    pub(crate) fn actor103Grab68(&self, actor: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        victim = self.i32(actor + field::Actor_victim);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, 0.0f32);
        self.put_f32(position + 8, 0.0f32);
        self.put_f32(position + 12, 1.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if 0 != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                    }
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
                    self.put_i16(
                        actor + field::Actor_stance,
                        (if 0 != 0 { 4 } else { 0 }) as i16,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self
                                    .f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    if 0 != 0 {
                        self.playMotionDirect(actor, 156, 2);
                        self.startFall(actor, 0.0f32, 0.0f32);
                    } else {
                        self.playMotion(actor, 156, 2);
                    }
                    self.linkActors(actor, victim);
                    self.lowerGrab(actor, position);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, victim, 69) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabEscape(actor, victim) != 0 {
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
}
