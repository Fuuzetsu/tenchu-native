use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor06Thrown(&self, actor: i32, attack: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginGrabVictim(actor, attacker, 187, 0, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.startKillCamera(attacker, actor, 67);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if (self.i32(attacker + field::Actor_action) != attack)
                        || !(self.i32(actor + field::Actor_partner) != 0)
                    {
                        if self.f32(actor + field::Actor_health) >= 1.0f32 {
                            self.blendToIdle(actor, 16, 16);
                        }
                        return;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 47 {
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
                    }
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) != 0 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playPartnerMotion(actor, 188, 0);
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
                    }
                    break 'cases1;
                }
                4 => {
                    if self.updateFall(actor) != 0 {
                        self.stopFall(actor);
                        self.playMotion(actor, 182, 2);
                        self.put_i16(actor + field::Actor_riseMotion, 64);
                        self.setKnockdownTimer(actor, 100);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor102Thrown(&self, actor: i32, attack: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginGrabVictim(actor, attacker, 187, 0, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.startKillCamera(attacker, actor, 67);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if (self.i32(attacker + field::Actor_action) != attack)
                        || !(self.i32(actor + field::Actor_partner) != 0)
                    {
                        if self.f32(actor + field::Actor_health) >= 1.0f32 {
                            self.blendToIdle(actor, 16, 16);
                        }
                        return;
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 47 {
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
                    }
                    break 'cases1;
                }
                3 => {
                    if self.checkGrabBreak(actor, attacker, attack) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) != 0 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playPartnerMotion(actor, 188, 0);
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
                    }
                    break 'cases1;
                }
                4 => {
                    if self.updateFall(actor) != 0 {
                        self.stopFall(actor);
                        self.playMotion(actor, 182, 2);
                        self.put_i16(actor + field::Actor_riseMotion, 64);
                        self.setKnockdownTimer(actor, 100);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
