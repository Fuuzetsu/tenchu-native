use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn retractCord(&self, actor: i32) {
        if self.i32(actor + field::Actor_cord) != 0 {
            self.put_i16(self.i32(actor + field::Actor_cord) + field::Cord_retract, 1);
            self.put_i32(actor + field::Actor_cord, 0);
        }
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn cordAttack(&self, actor: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30040);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 227, 0);
                    self.put_i32(actor + field::Actor_cord, self.createCord(actor, 0));
                    self.startKillCamera(actor, victim, 44);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 139 {
                        self.retractCord(actor);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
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
    pub(crate) fn caughtByCord(&self, actor: i32) {
        let owner: i32 = self.i32(actor + field::Actor_hitOwner);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.playPartnerMotion(actor, 228, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 8196);
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800018);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30040);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i32(actor + field::Actor_cord, self.createCord(actor, 1));
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 139 {
                        self.applyGrabDamage(
                            actor,
                            self.i32(actor + field::Actor_attacker),
                            20.0f32,
                        );
                        self.showActorDamage(actor);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 64);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else if self.i32(owner + field::Actor_action) != 113 {
                        self.put_i16(self.i32(actor + field::Actor_cord) + field::Cord_retract, 1);
                        self.playPartnerMotion(actor, 229, 0);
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
                        self.put_i16(actor + field::Actor_actionStep, 10);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 174 {
                        self.retractCord(actor);
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 175 {
                        self.startFall(actor, 4.0f32, 0.20000000298023224f32);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & ((!0x800010) as u64));
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x810400);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(actor + field::Actor_releaseMotion, 45);
                        self.put_i16(actor + field::Actor_downMotion, 63);
                        self.put_i16(actor + field::Actor_riseMotion, 64);
                        self.put_i8(actor + field::Actor_knockdownPhase, 1);
                        self.put_i8(actor + field::Actor_knockdownStep, 0);
                        self.playMotion(actor, self.i16(actor + field::Actor_downMotion) as i32, 0);
                        self.setKnockdownTimer(actor, 20);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        self.setActorMode(actor, 6);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x800020);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 8);
                        };
                        self.put_u16(actor + field::Actor_reaction, 0);
                        self.setActorAction(actor, 33);
                        self.put_i32(actor + field::Actor_attacker, actor);
                        self.put_i32(actor + field::Actor_victim, actor);
                        return;
                    }
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                10 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                        };
                        self.blendToIdle(actor, 8, 8);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
