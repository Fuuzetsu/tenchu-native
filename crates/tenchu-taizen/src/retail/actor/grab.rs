use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateGrab(&self, actor: i32, motion: i32, blend: i32, victimAction: i32) {
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    if self.i32(victim + field::Actor_action) != victimAction {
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
                    self.playMotion(actor, motion, blend);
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
                    if self.checkGrabBreak(actor, victim, victimAction) != 0 {
                        break 'cases1;
                    }
                    if self.i32(victim + field::Actor_action) != victimAction {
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
    pub(crate) fn updateGrabVictim(&self, actor: i32, motion: i32, blend: i32, camera: i32) {
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.beginGrabVictim(actor, attacker, motion, blend, 4);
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
                1 => {
                    if camera != -1 {
                        self.startKillCamera(attacker, actor, camera);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                2 => {
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        self.setActorAction(actor, 32);
                        break 'cases1;
                    }
                    if self.tryGrabEscape(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        self.blendToIdle(actor, 4, 4);
                    }
                }
                _ => {}
            }
        }
    }
    pub(crate) fn waitGrabMotion(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn recoverFromGrab(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.updateKnockdown(actor);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn checkGrabEscape(&self, actor: i32, victim: i32) -> i32 {
        if self.i32(victim + field::Actor_action) != 72 {
            return 0;
        }
        self.setActorAction(actor, 73);
        1
    }
    pub(crate) fn fallFromBrokenGrab(&self, actor: i32) {
        self.setActorAction(actor, 32);
        self.startFall(
            actor,
            self.f32(
                (data::fallPresets + self.i32(data::grabFallIndex) * 16) + field::FallPreset_lift,
            ),
            self.f32(
                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                    + field::FallPreset_gravity,
            ),
        );
    }
    pub(crate) fn knockAwayFromGrab(&self, actor: i32, other: i32, flags: u32) {
        self.put_f32(actor + field::Actor_attackPower, 0.0f32);
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) | 4);
        };
        self.triggerHitReaction(actor, other, flags);
    }
    pub(crate) fn landFromBrokenGrab(&self, actor: i32, down: i32) {
        self.put_i16(actor + field::Actor_downMotion, down as i16);
        self.put_i16(actor + field::Actor_riseMotion, (down + 1) as i16);
        self.setKnockdownTimer(actor, 30);
        self.playMotion(actor, self.i16(actor + field::Actor_downMotion) as i32, 0);
        self.put_i32(actor + field::Actor_updateAction, data::recoverFromGrab);
        self.put_i16(actor + field::Actor_actionStep, 0);
    }
    pub(crate) fn checkGrabBreak(&self, actor: i32, other: i32, action: i32) -> i32 {
        let mut motion: i32 = 0;
        let mut block_id = 61;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    self.put_i32(actor + field::Actor_updateAction, data::waitGrabMotion);
                    self.put_i16(actor + field::Actor_actionStep, 0);
                    block_id = 18;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.playMotion(actor, 39, 4);
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    return 1;
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.knockAwayFromGrab(actor, other, 8256);
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    self.triggerHitReaction(actor, other, 0x3000);
                    block_id = 39;
                    continue 'jump;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.put_f32(actor + field::Actor_attackPower, 0.0f32);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    self.triggerHitReaction(actor, other, 8192);
                    block_id = 45;
                    continue 'jump;
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    self.put_f32(actor + field::Actor_attackPower, 0.0f32);
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    block_id = 57;
                    continue 'jump;
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    self.landFromBrokenGrab(actor, 63);
                    return 1;
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    self.landFromBrokenGrab(actor, 61);
                    return 1;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    self.landFromBrokenGrab(actor, 63);
                    return 1;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.landFromBrokenGrab(actor, 61);
                    return 1;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    self.knockAwayFromGrab(actor, other, 8384);
                    return 1;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.knockAwayFromGrab(actor, other, 8256);
                    return 1;
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    return 1;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    self.fallFromBrokenGrab(actor);
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = if !(self.f32(actor + field::Actor_health) < 1.0f32) {
                        20
                    } else {
                        19
                    };
                }
                22 => {
                    self.stopFall(actor);
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    return 1;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    self.fallFromBrokenGrab(actor);
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    self.setActorAction(actor, 73);
                    block_id = 24;
                    continue 'jump;
                }
                27 => {
                    block_id = if self.f32(actor + field::Actor_health) < 1.0f32 {
                        25
                    } else {
                        26
                    };
                }
                28 => {
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    block_id = 4;
                    continue 'jump;
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = if (self.u16(motion + field::ActorMotion_clipIndex) as i32) == 0xffff
                    {
                        29
                    } else {
                        28
                    };
                }
                31 => {
                    motion = self.i32(actor + field::Actor_motions) + 1158;
                    self.stopFall(actor);
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    return 1;
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    self.fallFromBrokenGrab(actor);
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    self.setActorAction(actor, 31);
                    block_id = 33;
                    continue 'jump;
                }
                36 => {
                    block_id = if self.f32(actor + field::Actor_health) < 1.0f32 {
                        34
                    } else {
                        35
                    };
                }
                37 => {
                    self.stopFall(actor);
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    return 1;
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    self.fallFromBrokenGrab(actor);
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    block_id = 6;
                    continue 'jump;
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    block_id = if !(self.f32(actor + field::Actor_health) < 1.0f32) {
                        41
                    } else {
                        40
                    };
                }
                43 => {
                    self.stopFall(actor);
                    block_id = 42;
                    continue 'jump;
                }
                44 => {
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    return 1;
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    self.fallFromBrokenGrab(actor);
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = if !(self.f32(actor + field::Actor_health) < 1.0f32) {
                        47
                    } else {
                        46
                    };
                }
                49 => {
                    self.stopFall(actor);
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    return 1;
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    self.fallFromBrokenGrab(actor);
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    self.blendToIdle(actor, 4, 4);
                    block_id = 50;
                    continue 'jump;
                }
                53 => {
                    block_id = if self.f32(actor + field::Actor_health) < 1.0f32 {
                        51
                    } else {
                        52
                    };
                }
                54 => {
                    self.stopFall(actor);
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    block_id = match self.i8(actor + field::Actor_combatState) as i32 {
                        12 => 11,
                        11 => 12,
                        10 => 13,
                        9 => 14,
                        8 => 15,
                        7 => 16,
                        6 => 22,
                        5 => 32,
                        4 => 37,
                        3 => 43,
                        2 => 49,
                        1 => 54,
                        _ => 10,
                    };
                }
                56 => {
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    return 0;
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    block_id = 55;
                    continue 'jump;
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    block_id = if (self.i32(other + field::Actor_action) != action)
                        || (((self.f32(
                            ((other + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_y,
                        ) - self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_y,
                        )) as f32)
                            .abs()
                            > 60.0f32)
                    {
                        59
                    } else {
                        58
                    };
                }
                61 => {
                    block_id = 60;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
