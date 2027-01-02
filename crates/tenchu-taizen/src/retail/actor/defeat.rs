use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateDefeatedActor(&self, actor: i32) {
        let locals = self.locals(48);
        let impact = locals.at(0);
        let position = locals.at(16);
        let position2 = locals.at(32);
        self.defaultVector(impact);
        let mut choice1 = self.i16(actor + field::Actor_actionSubstep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.clearAilments(actor);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x8000);
                    };
                    self.put_i16(actor + field::Actor_dropStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x4000000) != 0) {
                            self.jointPosition(impact, actor + field::Actor_model, 20);
                            self.put_f32(impact + field::Vec4_w, 1.0f32);
                            self.createEffect(
                                36,
                                impact,
                                actor + field::Actor_collisionRotation,
                                actor,
                                0,
                            );
                            if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0 {
                                self.playSoundAtActor(45, actor);
                            }
                            if self.showThrowImpact(
                                self.u16(
                                    (actor + field::Actor_model) + field::ActorModel_resourceIndex,
                                ) as i32,
                            ) != 0
                            {
                                self.put_f32(
                                    impact + field::Vec4_y,
                                    self.f32((actor + field::Actor_position) + field::Vec4_y)
                                        - 1.0f32,
                                );
                                self.createEffect(34, impact, 0, actor, 0);
                                if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0
                                {
                                    self.playSoundAtActor(46, actor);
                                }
                            }
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x4000000);
                            };
                        }
                        self.put_u16(actor + field::Actor_reaction, 0);
                        self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_state;
                            self.put_u32(place, self.u32(place) | 0x80080);
                        };
                        self.registerNearbyTarget(actor);
                        self.put_i16(
                            actor + field::Actor_actionTimer,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                50
                            } else {
                                60
                            }) as i16,
                        );
                        self.put_i16(
                            actor + field::Actor_actionSubstep,
                            self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                        );
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 64);
                        };
                        self.hideActor(actor);
                    }
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.6600000262260437f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        self.dropActorInventory(actor);
                    }
                    break 'cases1;
                }
                2 => {
                    if !(self.dropActorInventory(actor) != 0) {
                        break 'cases1;
                    }
                    if !(self.isPlayer(actor) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 0x400000) != 0)
                    {
                        self.defaultVector(position);
                        self.jointPosition(position, actor + field::Actor_model, 1);
                        match self.u16(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_weaponId,
                        ) as i32
                        {
                            22 => {
                                self.dropWeaponItem(actor, position, 0x2765);
                                {
                                    let place = actor + field::Actor_flags;
                                    self.put_u32(place, self.u32(place) | 0x400000);
                                };
                            }
                            21 => {
                                self.dropWeaponItem(actor, position, 0x2766);
                                {
                                    let place = actor + field::Actor_flags;
                                    self.put_u32(place, self.u32(place) | 0x400000);
                                };
                            }
                            32 => {
                                self.dropWeaponItem(actor, position, 0x2767);
                                {
                                    let place = actor + field::Actor_flags;
                                    self.put_u32(place, self.u32(place) | 0x400000);
                                };
                            }
                            _ => {}
                        }
                    }
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & 0x7cfcffff);
                    };
                    self.clearPlayerContacts(actor);
                    if self.tryRevival(actor) != 0 {
                        return;
                    }
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x40000000);
                    };
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.isPlayer(actor) != 0 {
                        self.requestAction89(self.i32(actor + field::Actor_hitOwner));
                    }
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                6 => {
                    if self.isPlayer(actor) != 0 {
                        if !(self.action89Finished() != 0) {
                            break 'cases1;
                        }
                        self.startKillCamera(actor, 0, 41);
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 32);
                    };
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                7 => {
                    if !((self.u64(actor + field::Actor_statusFlags) & 0x4000) != 0) {
                        self.put_f32(actor + field::Actor_bobPhase, 0.0f32);
                        self.put_f32(actor + field::Actor_bobRate, 0.01745329238474369f32);
                        self.put_i16(actor + field::Actor_actionTimer, 300);
                        self.put_i16(actor + field::Actor_actionSubstep, 100);
                    } else {
                        self.put_i16(
                            actor + field::Actor_actionSubstep,
                            self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                8 => {
                    if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0) {
                        break 'cases1;
                    }
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 64);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!0x4000) as u64));
                    };
                    self.put_f32(
                        actor + field::Actor_velocityY,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            0.0f32
                        } else {
                            0.0f32
                        },
                    );
                    self.put_i16(
                        actor + field::Actor_actionSubstep,
                        self.i16(actor + field::Actor_actionSubstep).wrapping_add(1),
                    );
                    choice1 = 9;
                    continue 'cases1;
                }
                9 => {
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    if (self.u64(actor + field::Actor_statusFlags) & 128) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & ((!192) as u64));
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.put_i16(actor + field::Actor_actionSubstep, 7);
                    } else {
                        {
                            let place = actor + field::Actor_velocityY;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                        1.600000023841858f32 * 1.2000000476837158f32
                                    } else {
                                        1.600000023841858f32
                                    }),
                            );
                        };
                        {
                            let place = (actor + field::Actor_displacement) + field::Vec4_y;
                            self.put_f32(
                                place,
                                self.f32(place) + self.f32(actor + field::Actor_velocityY),
                            );
                        };
                    }
                    break 'cases1;
                }
                100 => {
                    if self.i32(actor + field::Actor_motion) == 208 {
                        self.put_f32(
                            (actor + field::Actor_displacement) + field::Vec4_y,
                            0.10000000149011612f32
                                * self.angleSin(self.f32(actor + field::Actor_bobPhase)),
                        );
                        self.put_f32(
                            actor + field::Actor_bobPhase,
                            self.wrapAngle(
                                self.f32(actor + field::Actor_bobPhase)
                                    + self.f32(actor + field::Actor_bobRate),
                            ),
                        );
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x10000000);
                        };
                        if ({
                            let place = actor + field::Actor_actionTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                            changed
                        } as i32)
                            <= 0
                        {
                            self.defaultVector(position2);
                            self.jointPosition(position2, actor + field::Actor_model, 1);
                            self.put_i16(actor + field::Actor_actionTimer, 360);
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn tryRevival(&self, actor: i32) -> i32 {
        if ((self.isPlayer(actor) != 0)
            && !((self.u32(actor + field::Actor_flags) & 0x10000000) != 0))
            && (self.removeItem(0x2734, actor + field::Actor_inventory) != 0)
        {
            self.setActorAction(actor, 101);
            return 1;
        }
        0
    }
}
