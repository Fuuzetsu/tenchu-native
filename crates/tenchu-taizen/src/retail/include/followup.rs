use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor101Attack53(&self, actor: i32) {
        let mut i: i32 = 0;
        let mut target: i32 = 0;
        let mut angle: f32 = 0.0f32;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.beginCombo(actor, data::actor101AltSteps, 0, data::actor101AltChain2);
                    i = 0;
                    'cycle2: while i < 3 {
                        self.put_i32((actor + field::Actor_hitTargets) + i * 4, 0);
                        i = i.wrapping_add(1);
                    }
                    self.put_i8(actor + field::Actor_followUpStep, 0);
                    self.put_i8(actor + field::Actor_hitStep, 0);
                }
                1 => {
                    if ((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
                        || !((self.u32(actor + field::Actor_abilities) & 512) != 0)
                    {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 16 {
                        if (self.u32(actor + field::Actor_recentPresses) & 4) != 0 {
                            self.put_i8(actor + field::Actor_followUpStep, 1);
                        }
                        if ((self.i32(actor + field::Actor_lastContact) != 0)
                            && (self.isCombatantId(self.i16(
                                self.i32(actor + field::Actor_lastContact) + field::Actor_id,
                            )) != 0))
                            && ((self.i8(actor + field::Actor_hitStep) as i32) <= 2)
                        {
                            i = 0;
                            'cycle3: while i < 3 {
                                if self.i32((actor + field::Actor_hitTargets) + i * 4)
                                    != self.i32(actor + field::Actor_lastContact)
                                {
                                    self.put_i32(
                                        (actor + field::Actor_hitTargets)
                                            + ({
                                                let place = actor + field::Actor_hitStep;
                                                let prior_value = self.i8(place);
                                                self.put_i8(place, prior_value.wrapping_add(1));
                                                prior_value
                                            }
                                                as i32)
                                                * 4,
                                        self.i32(actor + field::Actor_lastContact),
                                    );
                                }
                                i = i.wrapping_add(1);
                            }
                        }
                    } else if self.i8(actor + field::Actor_followUpStep) != 0 {
                        i = 2;
                        'cycle4: while i >= 0 {
                            if self.i32((actor + field::Actor_hitTargets) + i * 4) == 0 {
                                i = i.wrapping_sub(1);
                                continue 'cycle4;
                            }
                            target = self.i32((actor + field::Actor_hitTargets) + i * 4);
                            if (self.u64(target + field::Actor_actionFlags) & 2048) != 0 {
                                angle = self.facingOffset(
                                    self.f32((target + field::Actor_position) + field::Vec4_x)
                                        - self.f32((actor + field::Actor_position) + field::Vec4_x),
                                    self.f32((target + field::Actor_position) + field::Vec4_z)
                                        - self.f32((actor + field::Actor_position) + field::Vec4_z),
                                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                );
                                if (angle >= -1.5707963705062866f32)
                                    && (angle <= 1.5707963705062866f32)
                                {
                                    self.put_f32(
                                        actor + field::Actor_followUpYaw,
                                        self.yawToPoint(
                                            self.f32(
                                                (target + field::Actor_position) + field::Vec4_x,
                                            ),
                                            self.f32(
                                                (target + field::Actor_position) + field::Vec4_z,
                                            ),
                                            self.f32(
                                                (actor + field::Actor_position) + field::Vec4_x,
                                            ),
                                            self.f32(
                                                (actor + field::Actor_position) + field::Vec4_z,
                                            ),
                                        ),
                                    );
                                    if self.tryActorCommand(actor, 0x273a) == 0 {
                                        i = i.wrapping_sub(1);
                                        continue 'cycle4;
                                    }
                                    return;
                                } else {
                                    self.put_i32((actor + field::Actor_hitTargets) + i * 4, 0);
                                }
                            }
                            i = i.wrapping_sub(1);
                        }
                    }
                }
                _ => {}
            }
        }
        self.updateCombo(actor);
    }
    pub(crate) fn commonAttack53(&self, actor: i32) {
        let mut i: i32 = 0;
        let mut target: i32 = 0;
        let mut angle: f32 = 0.0f32;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.prepareSingleAttack(actor, 93, 0);
                    i = 0;
                    'cycle2: while i < 3 {
                        self.put_i32((actor + field::Actor_hitTargets) + i * 4, 0);
                        i = i.wrapping_add(1);
                    }
                    self.put_i8(actor + field::Actor_followUpStep, 0);
                    self.put_i8(actor + field::Actor_hitStep, 0);
                }
                1 => {
                    if ((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
                        || !((self.u32(actor + field::Actor_abilities) & 512) != 0)
                    {
                        break 'cases1;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 16 {
                        if (self.u32(actor + field::Actor_recentPresses) & 4) != 0 {
                            self.put_i8(actor + field::Actor_followUpStep, 1);
                        }
                        if ((self.i32(actor + field::Actor_lastContact) != 0)
                            && (self.isCombatantId(self.i16(
                                self.i32(actor + field::Actor_lastContact) + field::Actor_id,
                            )) != 0))
                            && ((self.i8(actor + field::Actor_hitStep) as i32) <= 2)
                        {
                            i = 0;
                            'cycle3: while i < 3 {
                                if self.i32((actor + field::Actor_hitTargets) + i * 4)
                                    != self.i32(actor + field::Actor_lastContact)
                                {
                                    self.put_i32(
                                        (actor + field::Actor_hitTargets)
                                            + ({
                                                let place = actor + field::Actor_hitStep;
                                                let prior_value = self.i8(place);
                                                self.put_i8(place, prior_value.wrapping_add(1));
                                                prior_value
                                            }
                                                as i32)
                                                * 4,
                                        self.i32(actor + field::Actor_lastContact),
                                    );
                                }
                                i = i.wrapping_add(1);
                            }
                        }
                    } else if self.i8(actor + field::Actor_followUpStep) != 0 {
                        i = 2;
                        'cycle4: while i >= 0 {
                            if self.i32((actor + field::Actor_hitTargets) + i * 4) == 0 {
                                i = i.wrapping_sub(1);
                                continue 'cycle4;
                            }
                            target = self.i32((actor + field::Actor_hitTargets) + i * 4);
                            if (self.u64(target + field::Actor_actionFlags) & 2048) != 0 {
                                angle = self.facingOffset(
                                    self.f32((target + field::Actor_position) + field::Vec4_x)
                                        - self.f32((actor + field::Actor_position) + field::Vec4_x),
                                    self.f32((target + field::Actor_position) + field::Vec4_z)
                                        - self.f32((actor + field::Actor_position) + field::Vec4_z),
                                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                );
                                if (angle >= -1.5707963705062866f32)
                                    && (angle <= 1.5707963705062866f32)
                                {
                                    self.put_f32(
                                        actor + field::Actor_followUpYaw,
                                        self.yawToPoint(
                                            self.f32(
                                                (target + field::Actor_position) + field::Vec4_x,
                                            ),
                                            self.f32(
                                                (target + field::Actor_position) + field::Vec4_z,
                                            ),
                                            self.f32(
                                                (actor + field::Actor_position) + field::Vec4_x,
                                            ),
                                            self.f32(
                                                (actor + field::Actor_position) + field::Vec4_z,
                                            ),
                                        ),
                                    );
                                    if self.tryActorCommand(actor, 0x273a) == 0 {
                                        i = i.wrapping_sub(1);
                                        continue 'cycle4;
                                    }
                                    return;
                                } else {
                                    self.put_i32((actor + field::Actor_hitTargets) + i * 4, 0);
                                }
                            }
                            i = i.wrapping_sub(1);
                        }
                    }
                }
                _ => {}
            }
        }
        self.updateSingleAttack(actor, 9);
    }
}
