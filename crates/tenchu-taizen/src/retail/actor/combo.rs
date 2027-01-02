use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn inputOffAxis(&self, actor: i32, threshold: f32) -> i32 {
        let mut angle: f32 = 0.0f32;
        if (self.i16(actor + field::Actor_stick) as i32) > 1 {
            angle = self.wrapAngle(
                (self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                    - self.f32((self.i32(actor + field::Actor_view) + 16) + field::ActorView_yaw))
                    - 3.1415927410125732f32,
            );
            angle = self.wrapAngle(
                (3.1415927410125732f32 - self.f32(actor + field::Actor_inputYaw)) - angle,
            );
            if (angle as f32).abs() > threshold {
                return 1;
            }
        }
        0
    }
    pub(crate) fn beginCombo(&self, actor: i32, step: i32, index: i32, input: i32) {
        let mut i: i32 = 0;
        self.put_i32(
            actor + field::Actor_firstCombo,
            self.put_i32(actor + field::Actor_combo, step),
        );
        self.put_i32(actor + field::Actor_comboInput, input);
        self.put_i32(actor + field::Actor_nextComboInput, input);
        self.put_i16(actor + field::Actor_comboIndex, 0);
        i = 0;
        'cycle1: while i < 3 {
            self.put_i32((actor + field::Actor_hitTargets) + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn queueCombo(&self, actor: i32, step: i32, index: i32, input: i32) {
        self.put_i32(actor + field::Actor_nextCombo, step);
        self.put_i32(actor + field::Actor_nextComboInput, input);
        self.put_i16(actor + field::Actor_comboIndex, index as i16);
        if self.i32(actor + field::Actor_nextCombo) != 0 {
            self.put_i8(actor + field::Actor_branch, 1);
        }
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x20000);
        };
    }
    pub(crate) fn queueComboMotion(
        &self,
        actor: i32,
        step: i32,
        index: i32,
        input: i32,
        motion: i32,
    ) {
        self.put_i16(step + field::ComboStep_motion, motion as i16);
        self.queueCombo(actor, step, index, input);
    }
    pub(crate) fn tryComboMove(&self, actor: i32) -> i32 {
        if ((self.i16(actor + field::Actor_stick) as i32) > 0)
            && ((self.u32(actor + field::Actor_inputFlags) & 2) != 0)
        {
            self.put_i32(actor + field::Actor_nextCombo, 0);
            self.put_i32(actor + field::Actor_nextComboInput, 0);
            self.put_i8(actor + field::Actor_branch, 2);
            return 1;
        }
        0
    }
    pub(crate) fn tryComboCommand(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_commands) & 3) != 0 {
            self.put_i32(actor + field::Actor_nextCombo, 0);
            self.put_i32(actor + field::Actor_nextComboInput, 0);
            self.put_i8(actor + field::Actor_branch, 3);
            return 1;
        }
        0
    }
    pub(crate) fn updateCombo(&self, actor: i32) {
        let waitForHit: i32 = 0;
        if (self.i16(actor + field::Actor_actionStep) as i32) == 0 {
            self.setActorMode(actor, 4);
            self.playMotion(
                actor,
                self.i16(self.i32(actor + field::Actor_combo) + field::ComboStep_motion) as i32,
                0,
            );
            self.put_u64(actor + field::Actor_actionFlags, 16);
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 8);
            };
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            self.put_i16(actor + field::Actor_stance, 0);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x30000);
            };
            self.put_i32(actor + field::Actor_comboTarget, 0);
            self.put_f32(actor + field::Actor_comboTurn, 0.0f32);
            self.put_f32(actor + field::Actor_turned, 0.0f32);
            self.put_i8(actor + field::Actor_comboStep, 0);
            self.put_i8(actor + field::Actor_hitStep, 0);
            self.put_i16(
                actor + field::Actor_actionStep,
                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
            );
            self.findComboTarget(actor);
            self.startFall(actor, 10.0f32, 0.20000000298023224f32);
        } else {
            let mut choice1 = self.i8(actor + field::Actor_comboStep) as i32;
            'cases1: loop {
                match choice1 {
                    0 => {
                        self.put_i8(actor + field::Actor_branch, 0);
                        self.put_i8(
                            actor + field::Actor_comboStep,
                            self.i8(actor + field::Actor_comboStep).wrapping_add(1),
                        );
                        choice1 = 1;
                        continue 'cases1;
                    }
                    1 => {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x20000);
                        };
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 3 {
                            break 'cases1;
                        }
                        self.put_i32(
                            actor + field::Actor_comboInput,
                            self.i32(actor + field::Actor_nextComboInput),
                        );
                        self.put_i8(
                            actor + field::Actor_comboStep,
                            self.i8(actor + field::Actor_comboStep).wrapping_add(1),
                        );
                        choice1 = 2;
                        continue 'cases1;
                    }
                    2 => {
                        if self.i32(actor + field::Actor_comboInput) != 0 {
                            self.dispatch(
                                self.i32(actor + field::Actor_comboInput),
                                &[actor as i32],
                            );
                        }
                        if ((self.i32(actor + field::Actor_combo) != 0)
                            && !((self.u64(actor + field::Actor_actionFlags) & 4) != 0))
                            && (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                                >= (self.i16(
                                    self.i32(actor + field::Actor_combo)
                                        + field::ComboStep_chainFrame,
                                ) as i32))
                        {
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) & ((!0x20000) as u32));
                            };
                            match self.i8(actor + field::Actor_branch) as i32 {
                                1 => {
                                    self.put_i32(
                                        actor + field::Actor_combo,
                                        self.i32(actor + field::Actor_nextCombo),
                                    );
                                    self.playMotion(
                                        actor,
                                        self.i16(
                                            self.i32(actor + field::Actor_combo)
                                                + field::ComboStep_motion,
                                        ) as i32,
                                        self.i16(
                                            self.i32(actor + field::Actor_combo)
                                                + field::ComboStep_blend,
                                        ) as i32,
                                    );
                                    self.clearWeaponHit(actor, 0);
                                    self.clearWeaponHit(actor, 1);
                                    self.clearWeaponEffect(actor, 0);
                                    self.clearWeaponEffect(actor, 1);
                                    self.put_i8(actor + field::Actor_comboStep, 0);
                                }
                                2 => {
                                    self.stopFall(actor);
                                    self.setActorAction(actor, 11);
                                    return;
                                }
                                3 => {
                                    if self.hasActorAction(actor, 53) != 0 {
                                        self.setActorAction(actor, 53);
                                    }
                                    return;
                                }
                                4 => {
                                    if self.hasActorAction(actor, 61) != 0 {
                                        self.setActorAction(actor, 61);
                                    }
                                    return;
                                }
                                5 | 7 => {
                                    if self.hasActorAction(actor, 52) != 0 {
                                        self.setActorAction(actor, 52);
                                    }
                                    return;
                                }
                                6 => {
                                    if self.hasActorAction(actor, 51) != 0 {
                                        self.setActorAction(actor, 51);
                                    }
                                    return;
                                }
                                8 => {
                                    if self.hasActorAction(actor, 53) != 0 {
                                        self.setActorAction(actor, 53);
                                    }
                                    return;
                                }
                                9 => {
                                    if self.hasActorAction(actor, 54) != 0 {
                                        self.setActorAction(actor, 54);
                                    }
                                    return;
                                }
                                10 => {
                                    if self.hasActorAction(actor, 55) != 0 {
                                        self.setActorAction(actor, 55);
                                    }
                                    return;
                                }
                                11 => {
                                    if self.hasActorAction(actor, 56) != 0 {
                                        self.setActorAction(actor, 56);
                                    }
                                    return;
                                }
                                12 => {
                                    if self.hasActorAction(actor, 57) != 0 {
                                        self.setActorAction(actor, 57);
                                    }
                                    return;
                                }
                                13 => {
                                    if self.hasActorAction(actor, 58) != 0 {
                                        self.setActorAction(actor, 58);
                                    }
                                    return;
                                }
                                14 => {
                                    if self.hasActorAction(actor, 59) != 0 {
                                        self.setActorAction(actor, 59);
                                    }
                                    return;
                                }
                                15 => {
                                    if self.hasActorAction(actor, 60) != 0 {
                                        self.setActorAction(actor, 60);
                                    }
                                    return;
                                }
                                16 => {
                                    if self.hasActorAction(actor, 61) != 0 {
                                        self.setActorAction(actor, 61);
                                    }
                                    return;
                                }
                                17 => {
                                    if self.hasActorAction(actor, 62) != 0 {
                                        self.setActorAction(actor, 62);
                                    }
                                    return;
                                }
                                18 => {
                                    if self.hasActorAction(actor, 63) != 0 {
                                        self.setActorAction(actor, 63);
                                    }
                                    return;
                                }
                                19 => {
                                    if self.hasActorAction(actor, 64) != 0 {
                                        self.setActorAction(actor, 64);
                                    }
                                    return;
                                }
                                20 => {
                                    if self.hasActorAction(actor, 65) != 0 {
                                        self.setActorAction(actor, 65);
                                    }
                                    return;
                                }
                                21 => {}
                                _ => {}
                            }
                        }
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                            >= (self.i16(
                                self.i32(actor + field::Actor_combo) + field::ComboStep_closeFrame,
                            ) as i32)
                        {
                            self.put_i8(actor + field::Actor_comboStep, 3);
                        }
                        choice1 = 3;
                        continue 'cases1;
                    }
                    3 => {
                        match self.updateFall(actor) {
                            1 => {
                                self.stopFall(actor);
                                {
                                    let place = actor + field::Actor_actionFlags;
                                    self.put_u64(place, self.u64(place) & !16);
                                };
                                {
                                    let place =
                                        (actor + field::Actor_model) + field::ActorModel_flags;
                                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                                };
                                self.returnToIdle(actor, 4);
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
        self.updateComboTarget(actor);
        if self.i32(actor + field::Actor_comboTarget) != 0 {
            if self.f32(actor + field::Actor_comboTurn) < 0.0f32 {
                self.turnComboNegative(actor);
            } else {
                self.turnComboPositive(actor);
            }
        }
        let mut choice4 = self.i8(actor + field::Actor_hitStep) as i32;
        'cases4: loop {
            match choice4 {
                0 => {
                    if self.anyWeaponHit(actor) != 0 {
                        self.put_i8(
                            actor + field::Actor_hitStep,
                            self.i8(actor + field::Actor_hitStep).wrapping_add(1),
                        );
                    }
                    break 'cases4;
                }
                1 => {
                    if self.anyWeaponHit(actor) != 0 {
                        break 'cases4;
                    }
                    self.put_i8(
                        actor + field::Actor_hitStep,
                        self.i8(actor + field::Actor_hitStep).wrapping_add(1),
                    );
                    choice4 = 2;
                    continue 'cases4;
                }
                2 => {
                    if waitForHit == 1 {
                        break 'cases4;
                    }
                    self.put_i8(
                        actor + field::Actor_hitStep,
                        self.i8(actor + field::Actor_hitStep).wrapping_add(1),
                    );
                    choice4 = 3;
                    continue 'cases4;
                }
                3 => {
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_attackTimer) as i32) <= 1 {
            self.put_i16(actor + field::Actor_attackTimer, 2);
        }
    }
    pub(crate) fn prepareSingleAttack(&self, actor: i32, motion: i32, blend: i32) {
        self.put_i16(actor + field::Actor_singleMotion, motion as i16);
        self.put_i16(actor + field::Actor_singleBlend, blend as i16);
    }
    pub(crate) fn updateSingleAttack(&self, actor: i32, transition: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(
                    actor,
                    self.i16(actor + field::Actor_singleMotion) as i32,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                self.startFall(actor, 10.0f32, 0.20000000298023224f32);
                self.put_i8(actor + field::Actor_followUpStep, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => match self.updateFall(actor) {
                1 => {
                    self.stopFall(actor);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !16);
                    };
                    if ((self.u64(actor + field::Actor_actionFlags) & 2) != 0)
                        && (self.isPlayer(actor) != 0)
                    {
                        self.setActorAction(actor, 8);
                        self.playMotion(actor, 106, 0);
                    } else {
                        self.returnToIdle(actor, transition);
                    }
                    return;
                }
                2 => {
                    self.setActorAction(actor, 25);
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
}
