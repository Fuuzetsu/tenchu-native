use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor03Attack56(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut rate: f32 = 0.0f32;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.playMotion(actor, 86, 2);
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
                    break 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        break 'cases1;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, 87, 2);
                    self.put_i16(actor + field::Actor_chargedStrike, 0);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_f32(actor + field::Actor_moveSpeed, 12.0f32);
                    self.put_f32(actor + field::Actor_strikePower, 10.0f32);
                    self.put_f32(actor + field::Actor_strikeAngle, 10.0f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    rate = 2.0f32;
                    if !((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                        || ((self.i16(actor + field::Actor_actionSubstep) as i32) >= 3)
                    {
                        match self.i16(actor + field::Actor_actionSubstep) as i32 {
                            0 => {
                                motion = 88;
                                self.put_i16(actor + field::Actor_chargedStrike, 0);
                            }
                            1 => {
                                motion = 89;
                                self.put_i16(actor + field::Actor_chargedStrike, 1);
                            }
                            _ => {
                                motion = 89;
                                self.put_i16(actor + field::Actor_chargedStrike, 1);
                            }
                        }
                        self.playMotion(actor, motion, 2);
                        self.put_u64(actor + field::Actor_actionFlags, 16);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 8);
                        };
                        self.findComboTarget(actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        return;
                    }
                    let mut choice3 = self.i16(actor + field::Actor_actionSubstep) as i32;
                    'cases3: loop {
                        match choice3 {
                            0 => {
                                if (self.i16(actor + field::Actor_actionTimer) as i32) < 7 {
                                    break 'cases3;
                                }
                                {
                                    let place = actor + field::Actor_moveSpeed;
                                    self.put_f32(place, self.f32(place) + 3.0f32);
                                };
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                                choice3 = 1;
                                continue 'cases3;
                            }
                            1 => {
                                {
                                    let place = actor + field::Actor_moveSpeed;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikePower;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikeAngle;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                if (self.i16(actor + field::Actor_actionTimer) as i32) < 30 {
                                    break 'cases3;
                                }
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                                choice3 = 2;
                                continue 'cases3;
                            }
                            2 => {
                                {
                                    let place = actor + field::Actor_moveSpeed;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikePower;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikeAngle;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                if (self.i16(actor + field::Actor_actionTimer) as i32) < 90 {
                                    break 'cases3;
                                }
                                self.put_f32(actor + field::Actor_strikePower, 100.0f32);
                                self.put_f32(actor + field::Actor_strikeAngle, 100.0f32);
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                                choice3 = 3;
                                continue 'cases3;
                            }
                            3 => {
                                return;
                            }
                            _ => {}
                        }
                        break;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.createEffect(103, 0, 0, actor, 0);
                    }
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        self.i16(actor + field::Actor_actionTimer).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.setupWeaponHit(
                            actor,
                            0,
                            7,
                            0,
                            0,
                            35.0f32,
                            80.0f32,
                            0.0f32,
                            -140.0f32,
                            80.0f32,
                            (if (self.i16(actor + field::Actor_chargedStrike) as i32) == 0 {
                                0x402006
                            } else if 0 != 0 {
                                0x402046
                            } else {
                                0x402106
                            }) as u32,
                            self.f32(actor + field::Actor_strikePower),
                            self.f32(actor + field::Actor_strikeAngle) as i16,
                        );
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !2) as i8);
                        };
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 4) != 0 {
                        self.clearWeaponHit(actor, 0);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !4) as i8);
                        };
                    }
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5)
                        && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 10)
                    {
                        self.applyScaledMovement(
                            actor,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rotation)
                                    + field::Vec4_y,
                            ),
                            if self.f32(actor + field::Actor_moveSpeed) > 45.0f32 {
                                45.0f32
                            } else {
                                self.f32(actor + field::Actor_moveSpeed)
                            },
                            0.30000001192092896f32,
                        );
                        {
                            let place = actor + field::Actor_moveSpeed;
                            self.put_f32(place, self.f32(place) * 0.699999988079071f32);
                        };
                    }
                    if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0) {
                        if !(self.i16(actor + field::Actor_actionSubstep) != 0) {
                            if (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                                >= 11)
                                && (self
                                    .i32((actor + field::Actor_model) + field::ActorModel_frame)
                                    < 14)
                            {
                                self.put_i8(actor + field::Actor_branch, 3);
                            } else {
                                self.put_i8(actor + field::Actor_branch, 0);
                            }
                        }
                        if self.isPlayer(actor) != 0 {
                            self.updateComboTarget(actor);
                        }
                    }
                    match self.updateFall(actor) {
                        1 => {
                            self.stopFall(actor);
                            self.blendToIdle(actor, 4, 4);
                            return;
                        }
                        2 => {
                            self.setActorAction(actor, 25);
                            return;
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor99Attack56(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut rate: f32 = 0.0f32;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.playMotion(actor, 86, 2);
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
                    break 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        break 'cases1;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, 87, 2);
                    self.put_i16(actor + field::Actor_chargedStrike, 0);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_f32(actor + field::Actor_moveSpeed, 12.0f32);
                    self.put_i16(
                        actor + field::Actor_chargeTime,
                        (30.0f32 + ((self.nextRandom() % 90) as f32)) as i16,
                    );
                    self.put_f32(actor + field::Actor_strikePower, 10.0f32);
                    self.put_f32(actor + field::Actor_strikeAngle, 10.0f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    rate = 2.0f32;
                    if ((({
                        let place = actor + field::Actor_chargeTime;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32) as f32)
                        <= 0.0f32)
                        || ((self.i16(actor + field::Actor_actionSubstep) as i32) >= 3)
                    {
                        match self.i16(actor + field::Actor_actionSubstep) as i32 {
                            0 => {
                                motion = 88;
                                self.put_i16(actor + field::Actor_chargedStrike, 0);
                            }
                            1 => {
                                motion = 89;
                                self.put_i16(actor + field::Actor_chargedStrike, 1);
                            }
                            _ => {
                                motion = 89;
                                self.put_i16(actor + field::Actor_chargedStrike, 1);
                            }
                        }
                        self.playMotion(actor, motion, 2);
                        self.put_u64(actor + field::Actor_actionFlags, 16);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 8);
                        };
                        self.findComboTarget(actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        return;
                    }
                    let mut choice3 = self.i16(actor + field::Actor_actionSubstep) as i32;
                    'cases3: loop {
                        match choice3 {
                            0 => {
                                if ((self.i16(actor + field::Actor_actionTimer) as i32) as f32)
                                    < 7.5f32
                                {
                                    break 'cases3;
                                }
                                {
                                    let place = actor + field::Actor_moveSpeed;
                                    self.put_f32(place, self.f32(place) + 3.0f32);
                                };
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                                choice3 = 1;
                                continue 'cases3;
                            }
                            1 => {
                                {
                                    let place = actor + field::Actor_moveSpeed;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikePower;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikeAngle;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                if ((self.i16(actor + field::Actor_actionTimer) as i32) as f32)
                                    < 30.0f32
                                {
                                    break 'cases3;
                                }
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                                choice3 = 2;
                                continue 'cases3;
                            }
                            2 => {
                                {
                                    let place = actor + field::Actor_moveSpeed;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikePower;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                {
                                    let place = actor + field::Actor_strikeAngle;
                                    self.put_f32(place, self.f32(place) + (0.5f32 * rate));
                                };
                                if ((self.i16(actor + field::Actor_actionTimer) as i32) as f32)
                                    < 90.0f32
                                {
                                    break 'cases3;
                                }
                                self.put_f32(actor + field::Actor_strikePower, 100.0f32);
                                self.put_f32(actor + field::Actor_strikeAngle, 100.0f32);
                                self.put_i16(
                                    actor + field::Actor_actionSubstep,
                                    self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                                );
                                choice3 = 3;
                                continue 'cases3;
                            }
                            3 => {
                                return;
                            }
                            _ => {}
                        }
                        break;
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.createEffect(103, 0, 0, actor, 0);
                    }
                    {
                        let place = actor + field::Actor_actionTimer;
                        self.put_i16(place, ((self.i16(place) as f32) + 1.0f32) as i16);
                    };
                    break 'cases1;
                }
                3 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        self.setupWeaponHit(
                            actor,
                            0,
                            7,
                            0,
                            0,
                            35.0f32,
                            80.0f32,
                            0.0f32,
                            -140.0f32,
                            80.0f32,
                            (if (self.i16(actor + field::Actor_chargedStrike) as i32) == 0 {
                                0x402006
                            } else if 1 != 0 {
                                0x402046
                            } else {
                                0x402106
                            }) as u32,
                            self.f32(actor + field::Actor_strikePower),
                            self.f32(actor + field::Actor_strikeAngle) as i16,
                        );
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !2) as i8);
                        };
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 4) != 0 {
                        self.clearWeaponHit(actor, 0);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !4) as i8);
                        };
                    }
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5)
                        && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 10)
                    {
                        self.applyScaledMovement(
                            actor,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rotation)
                                    + field::Vec4_y,
                            ),
                            if self.f32(actor + field::Actor_moveSpeed) > 45.0f32 {
                                45.0f32
                            } else {
                                self.f32(actor + field::Actor_moveSpeed)
                            },
                            0.30000001192092896f32,
                        );
                        {
                            let place = actor + field::Actor_moveSpeed;
                            self.put_f32(place, self.f32(place) * 0.699999988079071f32);
                        };
                    }
                    if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0) {
                        self.faceActorTarget(actor, 1.0f32);
                    }
                    match self.updateFall(actor) {
                        1 => {
                            self.stopFall(actor);
                            self.blendToIdle(actor, 4, 4);
                            return;
                        }
                        2 => {
                            self.setActorAction(actor, 25);
                            return;
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
