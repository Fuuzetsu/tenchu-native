use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn beginAttack(&self, actor: i32) {
        self.setActorMode(actor, 6);
        self.put_u64(actor + field::Actor_actionFlags, 512);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
    }
    pub(crate) fn checkKillMotion(&self, actor: i32, victim: i32) {
        if self.motionEnded(actor) != 0 {
            self.put_i16(
                actor + field::Actor_actionStep,
                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
            );
        } else if (self.u32(actor + field::Actor_pressed) & 0x20000) != 0 {
            self.interruptKill(actor, 0);
        } else if (self.i32(actor + field::Actor_partner) != 0)
            && (((self
                .f32(((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y)
                - self.f32(
                    ((victim + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                )) as f32)
                .abs()
                > 90.0f32)
        {
            self.interruptKill(actor, 0);
        }
    }
    pub(crate) fn beginRecovery(&self, actor: i32, blend: i32) {
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) & !4);
        };
        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
            self.playMotion(actor, 0, blend);
        } else {
            self.playMotion(actor, 8, blend);
        }
        self.put_i16(actor + field::Actor_actionTimer, 9);
    }
    pub(crate) fn finishKill(&self, actor: i32) {
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) & !512);
        };
        self.unlinkActors(actor);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!64) as u32));
        };
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) & !4);
        };
        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
            self.setActorAction(actor, 1);
        } else {
            self.setActorAction(actor, 5);
        }
    }
    pub(crate) fn updateStealthKill(
        &self,
        actor: i32,
        motion: i32,
        blend: i32,
        camera: i32,
        airborne: i32,
    ) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 0);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginAttack(actor);
                    self.playMotion(actor, motion, 0);
                    self.linkActors(
                        self.i32(actor + field::Actor_attacker),
                        self.i32(actor + field::Actor_victim),
                    );
                    if airborne != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if camera != -1 {
                        self.startKillCamera(actor, victim, camera);
                    }
                    self.put_i16(actor + field::Actor_killFrame, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.linkActors(actor, victim);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    self.updateKillBonus(actor, victim, 0, motion, 0);
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 4) != 0 {
                        self.playSoundAtActor(57, actor);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !4) as i8);
                        };
                    } else if ((self.i8(actor + field::Actor_motionEvents) as i32) & 16) != 0 {
                        self.playSoundAtActor(
                            (self.chooseActorSound(actor, 9) as u16) as u32,
                            actor,
                        );
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !16) as i8);
                        };
                    } else if ((self.i8(actor + field::Actor_motionEvents) as i32) & 32) != 0 {
                        self.playSoundAtActor(
                            (self.chooseActorSound(actor, 0) as u16) as u32,
                            actor,
                        );
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !32) as i8);
                        };
                    }
                    self.checkKillMotion(actor, victim);
                    break 'cases1;
                }
                3 => {
                    self.beginRecovery(actor, blend);
                    self.playSoundAtActor(20, actor);
                    if self.isLocalPlayer(actor) != 0 {
                        self.startScreenFade(10, 0x20000000, 0xffffffff);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    self.finishKill(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn updateAlignedKill(
        &self,
        actor: i32,
        motion: i32,
        blend: i32,
        camera: i32,
        airborne: i32,
    ) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 0);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginAttack(actor);
                    self.setModelRotation(
                        actor + field::Actor_model,
                        victim + field::Actor_rotation,
                        actor,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        victim + field::Actor_position,
                        actor,
                    );
                    self.playMotion(actor, motion, 0);
                    self.linkActors(
                        self.i32(actor + field::Actor_attacker),
                        self.i32(actor + field::Actor_victim),
                    );
                    if airborne != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 4);
                        };
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_u16(
                        self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        ) + field::PlayerCamera_savedStance,
                        self.i16(actor + field::Actor_stance) as u16,
                    );
                    self.put_i16(actor + field::Actor_stance, 42);
                    self.put_i16(actor + field::Actor_killFrame, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.linkActors(actor, victim);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    self.updateKillBonus(actor, victim, 0, motion, 0);
                    self.checkKillMotion(actor, victim);
                    break 'cases1;
                }
                3 => {
                    self.beginRecovery(actor, blend);
                    self.put_i16(
                        actor + field::Actor_stance,
                        self.u16(
                            self.i32(
                                data::killCameras
                                    + (self.i16(actor + field::Actor_slot) as i32) * 4,
                            ) + field::PlayerCamera_savedStance,
                        ) as i16,
                    );
                    self.put_u16(
                        self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        ) + field::PlayerCamera_savedStance,
                        0xffff,
                    );
                    self.playSoundAtActor(20, actor);
                    if self.isLocalPlayer(actor) != 0 {
                        self.startScreenFade(10, 0x20000000, 0xffffffff);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    self.finishKill(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn interruptKill(&self, actor: i32, mode: i32) {
        self.put_i32(
            actor + field::Actor_updateAction,
            data::updateInterruptedKill,
        );
        self.put_i16(actor + field::Actor_actionStep, 0);
        self.put_i8(actor + field::Actor_interruptMode, mode as i8);
    }
    pub(crate) fn finishInterruptedVictim(&self, victim: i32, actor: i32) {
        let center: i32 = (victim + 80) + field::Actor_collisionCenter;
        self.storeVector(center, victim + field::Actor_position);
        self.playMotion(victim, 67, 0);
        self.put_i32(victim + field::Actor_damageSource, actor);
        if actor != 0 {
            self.put_i16(
                victim + field::Actor_damageSourceId,
                self.i16(actor + field::Actor_id),
            );
        } else {
            self.put_i16(victim + field::Actor_damageSourceId, -1);
        }
        if self.i32(victim + field::Actor_action) != 33 {
            self.setActorAction(victim, 33);
            self.put_u64(victim + field::Actor_actionFlags, 0x8000);
        }
    }
    pub(crate) fn updateInterruptedKill(&self, actor: i32) {
        let locals = self.locals(16);
        let height = locals.at(0);
        let mut canLand: i32 = 0;
        let mut victim: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.storeVector(
                        (actor + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_position,
                    );
                    if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        canLand = self.probeLandingHeight(actor, height);
                    } else {
                        self.put_f32(
                            height,
                            self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y),
                        );
                        canLand = 1;
                    }
                    if canLand != 0 {
                        if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                            self.playMotion(actor, 106, 0);
                        } else {
                            self.playMotion(actor, 0, 0);
                        }
                        self.put_f32(
                            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                            self.f32(height),
                        );
                        self.put_f32(
                            (actor + field::Actor_position) + field::Vec4_y,
                            self.f32(height),
                        );
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (actor + 80) + field::Actor_collisionCenter,
                            actor,
                        );
                    } else {
                        self.playMotion(actor, 69, 0);
                    }
                    if !(self.i8(actor + field::Actor_interruptMode) != 0) {
                        if self.i32(actor + field::Actor_victim) != 0 {
                            victim = self.i32(actor + field::Actor_victim);
                            if self.i8(victim + field::Actor_combatState) != 0 {
                                self.finishInterruptedVictim(victim, actor);
                            }
                        }
                    } else {
                        if self.i32(actor + field::Actor_victim) != 0 {
                            victim = self.i32(actor + field::Actor_victim);
                            if !((self.u64(victim + field::Actor_actionFlags) & 4) != 0) {
                                self.finishInterruptedVictim(victim, actor);
                            }
                        }
                        if self.i32(actor + field::Actor_secondVictim) != 0 {
                            victim = self.i32(actor + field::Actor_secondVictim);
                            if !((self.u64(victim + field::Actor_actionFlags) & 4) != 0) {
                                self.finishInterruptedVictim(victim, actor);
                            }
                        }
                    }
                    self.unlinkActors(actor);
                    self.put_i16(
                        actor + field::Actor_stance,
                        self.u16(
                            self.i32(
                                data::killCameras
                                    + (self.i16(actor + field::Actor_slot) as i32) * 4,
                            ) + field::PlayerCamera_savedStance,
                        ) as i16,
                    );
                    self.put_u16(
                        self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        ) + field::PlayerCamera_savedStance,
                        0xffff,
                    );
                    self.put_i16(actor + field::Actor_actionTimer, 8);
                    self.playSoundAtActor(20, actor);
                    if self.isLocalPlayer(actor) != 0 {
                        self.startScreenFade(10, 0x20000000, 0xffffffff);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !512);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    match self.i32(actor + field::Actor_motion) {
                        106 => {
                            self.setActorAction(actor, 8);
                        }
                        69 => {
                            self.setActorAction(actor, 25);
                        }
                        _ => {
                            self.setActorAction(actor, 1);
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
