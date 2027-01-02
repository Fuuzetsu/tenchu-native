use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor30Hold(&self, actor: i32, victimAction: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        let mut height: f32 = 0.0f32;
        let mut root: i32 = 0;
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
                    self.alignGrab(actor, victim);
                    self.playMotion(actor, 186, 0);
                    root = position;
                    self.storeVector(
                        root,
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
                    if self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                            + field::Vec4_y,
                    ) > height
                    {
                        self.put_f32(position + field::Vec4_y, height);
                    } else {
                        self.put_f32(
                            position + field::Vec4_y,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                                    + field::Vec4_y,
                            ),
                        );
                    }
                    self.setModelPosition(actor + field::Actor_model, position, actor);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, victimAction) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 188, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, victim, victimAction) != 0 {
                        break 'cases1;
                    }
                    if self.i32(victim + field::Actor_motion) != 189 {
                        self.playMotion(actor, 190, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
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
    pub(crate) fn actor85Hold(&self, actor: i32, victimAction: i32) {
        let locals = self.locals(16);
        let mut victim: i32 = 0;
        let position = locals.at(0);
        let mut height: f32 = 0.0f32;
        let mut root: i32 = 0;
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
                    self.alignGrab(actor, victim);
                    self.playMotion(actor, 186, 0);
                    root = position;
                    self.storeVector(
                        root,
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
                    if self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                            + field::Vec4_y,
                    ) > height
                    {
                        self.put_f32(position + field::Vec4_y, height);
                    } else {
                        self.put_f32(
                            position + field::Vec4_y,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rootPosition)
                                    + field::Vec4_y,
                            ),
                        );
                    }
                    self.setModelPosition(actor + field::Actor_model, position, actor);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, victim, victimAction) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 188, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, victim, victimAction) != 0 {
                        break 'cases1;
                    }
                    if self.i32(victim + field::Actor_motion) != 189 {
                        self.playMotion(actor, 190, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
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
    pub(crate) fn actor30Struggle(&self, actor: i32, attack: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let pressed: u32 = self.u32(actor + field::Actor_pressed) & ((!2048) as u32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginGrabVictim(actor, attacker, 187, 0, 0);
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
                    self.startKillCamera(attacker, actor, 71);
                    break 'cases1;
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.playPartnerMotion(actor, 189, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionTimer,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                50
                            } else {
                                60
                            }) as i16,
                        );
                        self.put_i16(actor + field::Actor_strugglePresses, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if pressed != 0 {
                        self.put_i16(
                            actor + field::Actor_strugglePresses,
                            self.i16(actor + field::Actor_strugglePresses)
                                .wrapping_add(1),
                        );
                    }
                    if (self.i16(actor + field::Actor_strugglePresses) as i32) > 1 {
                        {
                            let place = actor + field::Actor_actionTimer;
                            self.put_i16(place, ((self.i16(place) as i32) - 4) as i16);
                        };
                        self.put_i16(actor + field::Actor_strugglePresses, 0);
                    }
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        >= 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.playPartnerMotion(actor, 191, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !8192);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.put_f32(actor + field::Actor_attackPower, 0.0f32);
                    self.triggerHitReaction(actor, attacker, 8256);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor85Struggle(&self, actor: i32, attack: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let pressed: u32 = self.u32(actor + field::Actor_pressed) & ((!2048) as u32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginGrabVictim(actor, attacker, 187, 0, 0);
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
                    self.startKillCamera(attacker, actor, 71);
                    break 'cases1;
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.playPartnerMotion(actor, 189, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionTimer,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                50
                            } else {
                                60
                            }) as i16,
                        );
                        self.put_i16(actor + field::Actor_strugglePresses, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if pressed != 0 {
                        self.put_i16(
                            actor + field::Actor_strugglePresses,
                            self.i16(actor + field::Actor_strugglePresses)
                                .wrapping_add(1),
                        );
                    }
                    if (self.i16(actor + field::Actor_strugglePresses) as i32) > 1 {
                        {
                            let place = actor + field::Actor_actionTimer;
                            self.put_i16(place, ((self.i16(place) as i32) - 4) as i16);
                        };
                        self.put_i16(actor + field::Actor_strugglePresses, 0);
                    }
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        >= 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.playPartnerMotion(actor, 191, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !8192);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    self.put_f32(actor + field::Actor_attackPower, 0.0f32);
                    self.triggerHitReaction(actor, attacker, 8256);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
