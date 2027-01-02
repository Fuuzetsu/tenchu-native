use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor68ThrownBack(&self, actor: i32, riseMotion: i32, camera: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.prepareGrabVictim(actor, 0);
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.bearing(
                            self.f32((attacker + field::Actor_position) + field::Vec4_x)
                                - self.f32((actor + field::Actor_position) + field::Vec4_x),
                            self.f32((attacker + field::Actor_position) + field::Vec4_z)
                                - self.f32((actor + field::Actor_position) + field::Vec4_z),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    self.playPartnerMotion(actor, 155, 0);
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
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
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
                    if self.checkGrabBreak(actor, attacker, 77) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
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
                        self.playPartnerMotion(actor, 156, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.put_i16(actor + field::Actor_riseMotion, riseMotion as i16);
                        self.setKnockdownTimer(actor, 30);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn thrownBack(&self, actor: i32, riseMotion: i32, camera: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.prepareGrabVictim(actor, 0);
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.bearing(
                            self.f32((attacker + field::Actor_position) + field::Vec4_x)
                                - self.f32((actor + field::Actor_position) + field::Vec4_x),
                            self.f32((attacker + field::Actor_position) + field::Vec4_z)
                                - self.f32((actor + field::Actor_position) + field::Vec4_z),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    self.playPartnerMotion(actor, 155, 0);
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
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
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
                    if self.checkGrabBreak(actor, attacker, 77) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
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
                        self.playPartnerMotion(actor, 156, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.put_i16(actor + field::Actor_riseMotion, riseMotion as i16);
                        self.setKnockdownTimer(actor, 30);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
