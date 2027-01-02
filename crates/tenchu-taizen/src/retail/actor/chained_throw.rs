use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor00Grabbed67(&self, actor: i32) {
        let locals = self.locals(16);
        let mut attacker: i32 = 0;
        let mut damage: f32 = 0.0f32;
        let position = locals.at(0);
        attacker = self.i32(actor + field::Actor_attacker);
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 12);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 8192 | 4);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x800018);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !256);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.faceGrabAttacker(actor, attacker, 187, 0);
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
                    self.put_i16(actor + field::Actor_grabFollowUp, 0);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(actor + field::Actor_bonusStep, 0);
                }
                1 => {
                    if self.tryGrabEscape(actor) != 0 {
                        return;
                    }
                    if self.checkGrabBreak(actor, attacker, 66) != 0 {
                        break 'cases1;
                    }
                    match self.i16(actor + field::Actor_grabFollowUp) as i32 {
                        0 => {}
                        1 => {
                            self.setActorYaw(
                                actor,
                                self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                            );
                            self.playPartnerMotion(actor, 189, 0);
                            self.setModelPosition(
                                actor + field::Actor_model,
                                (actor + 80) + field::Actor_collisionCenter,
                                actor,
                            );
                            self.put_i16(actor + field::Actor_actionTimer, 1);
                            self.put_i16(actor + field::Actor_grabFollowUp, 0);
                        }
                        2 => {
                            self.setActorYaw(
                                actor,
                                self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                            );
                            self.playPartnerMotion(actor, 191, 0);
                            self.setModelPosition(
                                actor + field::Actor_model,
                                (actor + 80) + field::Actor_collisionCenter,
                                actor,
                            );
                            self.put_i16(actor + field::Actor_actionTimer, 2);
                            self.put_i16(actor + field::Actor_grabFollowUp, 0);
                        }
                        _ => {}
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 64) != 0 {
                        damage = 15.0f32;
                        if attacker != 0 {
                            if (self.u64(attacker + field::Actor_statusFlags) & 0x200000000) != 0 {
                                self.defaultVector(position);
                                self.createEffect(76, 0, 0, 0, 0);
                                self.jointPosition(position, actor + field::Actor_model, 10);
                                self.put_f32(position + field::Vec4_w, 1.0f32);
                                self.createEffect(
                                    36,
                                    position,
                                    actor + field::Actor_collisionRotation,
                                    actor,
                                    0,
                                );
                                if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0
                                {
                                    self.playSoundAtActor(45, actor);
                                }
                                if self.showThrowImpact(self.u16(
                                    (actor + field::Actor_model) + field::ActorModel_resourceIndex,
                                ) as i32)
                                    != 0
                                {
                                    self.put_f32(
                                        position + field::Vec4_y,
                                        self.f32((actor + field::Actor_position) + field::Vec4_y)
                                            - 1.0f32,
                                    );
                                    self.createEffect(34, position, 0, actor, 0);
                                    if self.i8(data::profileData + field::SaveProfile_bloodEffects)
                                        != 0
                                    {
                                        self.playSoundAtActor(46, actor);
                                    }
                                }
                                damage = 100.0f32;
                            }
                            {
                                let place = attacker + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) & !0x200000000);
                            };
                        }
                        self.damageGrabVictim(actor, damage);
                        self.showActorDamage(actor);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !64) as i8);
                        };
                    }
                    if self.updateFall(actor) == 1 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 0x810000);
                        };
                        self.playMotion(actor, 182, 0);
                        self.stopFall(actor);
                        if (self.f32(actor + field::Actor_health) < 1.0f32)
                            && ((self.i16(actor + field::Actor_actionTimer) as i32) == 2)
                        {
                            self.setActorAction(actor, 33);
                            self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                            break 'cases1;
                        }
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
                        match self.i32(actor + field::Actor_motion) {
                            184 | 185 => {
                                self.put_i16(actor + field::Actor_riseMotion, 62);
                            }
                            _ => {
                                self.put_i16(actor + field::Actor_riseMotion, 64);
                            }
                        }
                        self.setKnockdownTimer(actor, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                }
                2 => {
                    self.updateKnockdown(actor);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn showThrowImpact(&self, model: i32) -> i32 {
        1
    }
    pub(crate) fn actor00Grab66(&self, actor: i32) {
        let mut victim: i32 = 0;
        let mut inReach: i32 = 0;
        let mut block_id = 86;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 19;
                    continue 'jump;
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.put_i16(actor + field::Actor_actionStep, 10);
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    inReach = 1;
                    block_id = 41;
                    continue 'jump;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    inReach = 0;
                    block_id = 41;
                    continue 'jump;
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = if self.yawBetween(
                        actor + field::Actor_position,
                        victim + field::Actor_position,
                    ) > 2500.0f32
                    {
                        6
                    } else {
                        5
                    };
                }
                8 => {
                    block_id = 19;
                    continue 'jump;
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    self.put_i16(actor + field::Actor_actionStep, 10);
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    inReach = 1;
                    block_id = 61;
                    continue 'jump;
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    inReach = 0;
                    block_id = 61;
                    continue 'jump;
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    block_id = if self.yawBetween(
                        actor + field::Actor_position,
                        victim + field::Actor_position,
                    ) > 2500.0f32
                    {
                        11
                    } else {
                        10
                    };
                }
                13 => {
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    return;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 19;
                    continue 'jump;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.startKillCamera(actor, victim, 28);
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    return;
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = if self.checkGrabBreak(actor, victim, 67) != 0 {
                        18
                    } else {
                        17
                    };
                }
                20 => {
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = 20;
                    continue 'jump;
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                    };
                    self.blendToIdle(actor, 4, 4);
                    return;
                    block_id = 21;
                    continue 'jump;
                }
                23 => block_id = if self.motionEnded(actor) != 0 { 22 } else { 21 },
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x200000000);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 11);
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    block_id = if (self.u32(actor + field::Actor_pressed) & 1) != 0 {
                        28
                    } else {
                        27
                    };
                }
                30 => {
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    self.put_i16(actor + field::Actor_actionStep, 11);
                    block_id = 26;
                    continue 'jump;
                }
                32 => {
                    block_id = if (self.u32(actor + field::Actor_pressed) & 1) != 0 {
                        31
                    } else {
                        26
                    };
                }
                33 => {
                    block_id = if ((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0 {
                        30
                    } else {
                        32
                    };
                }
                34 => {
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    block_id = if (self.u32(actor + field::Actor_abilities) & 8) != 0 {
                        34
                    } else {
                        25
                    };
                }
                36 => {
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    block_id = 20;
                    continue 'jump;
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    self.put_i16(actor + field::Actor_actionStep, 10);
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    self.setActorYaw(
                        actor,
                        self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                    );
                    self.playMotion(actor, 190, 0);
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (actor + 80) + field::Actor_collisionCenter,
                        actor,
                    );
                    self.startKillCamera(actor, victim, 30);
                    self.put_i16(victim + field::Actor_grabFollowUp, 2);
                    block_id = 39;
                    continue 'jump;
                }
                41 => block_id = if inReach != 0 { 40 } else { 39 },
                42 => {
                    inReach = 0;
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = 7;
                    continue 'jump;
                    block_id = 42;
                    continue 'jump;
                }
                44 => {
                    block_id = if !(((self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                    ) - self.f32(
                        ((victim + field::Actor_model) + field::ActorModel_position)
                            + field::Vec4_y,
                    )) as f32)
                        .abs()
                        > 60.0f32)
                    {
                        43
                    } else {
                        42
                    };
                }
                45 => {
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    block_id = if self.i16(actor + field::Actor_queueThrow) != 0 {
                        45
                    } else {
                        38
                    };
                }
                47 => {
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = 37;
                    continue 'jump;
                }
                49 => {
                    self.put_i16(actor + field::Actor_queueThrow, 1);
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    block_id = if (self.u32(actor + field::Actor_commands) & 0x4000000) != 0 {
                        49
                    } else {
                        48
                    };
                }
                51 => {
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    block_id = 4;
                    continue 'jump;
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    block_id = if (self.u32(actor + field::Actor_commands) & 0x3000000) != 0 {
                        52
                    } else {
                        51
                    };
                }
                54 => {
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    block_id =
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 42 {
                            54
                        } else {
                            37
                        };
                }
                56 => {
                    block_id =
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 45 {
                            47
                        } else {
                            55
                        };
                }
                57 => {
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    block_id = 20;
                    continue 'jump;
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    self.setActorYaw(
                        actor,
                        self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                    );
                    self.playMotion(actor, 188, 0);
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (actor + 80) + field::Actor_collisionCenter,
                        actor,
                    );
                    self.startKillCamera(actor, victim, 29);
                    self.put_i16(actor + field::Actor_actionStep, 4);
                    self.put_i16(victim + field::Actor_grabFollowUp, 1);
                    self.put_i16(actor + field::Actor_queueThrow, 0);
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    block_id = 9;
                    continue 'jump;
                    block_id = 59;
                    continue 'jump;
                }
                61 => block_id = if !(inReach != 0) { 60 } else { 59 },
                62 => {
                    inReach = 0;
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    block_id = 12;
                    continue 'jump;
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    block_id = if !(((self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                    ) - self.f32(
                        ((victim + field::Actor_model) + field::ActorModel_position)
                            + field::Vec4_y,
                    )) as f32)
                        .abs()
                        > 60.0f32)
                    {
                        63
                    } else {
                        62
                    };
                }
                65 => {
                    block_id = 64;
                    continue 'jump;
                }
                66 => {
                    block_id = 9;
                    continue 'jump;
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    block_id = if !(self.i16(actor + field::Actor_queueThrow) != 0)
                        || !((self.u32(actor + field::Actor_abilities) & 4) != 0)
                    {
                        66
                    } else {
                        65
                    };
                }
                68 => {
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    self.put_i16(actor + field::Actor_queueThrow, 1);
                    block_id = 58;
                    continue 'jump;
                }
                70 => {
                    block_id = if (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        > 30)
                        && ((self.u32(actor + field::Actor_commands) & 0x3000000) != 0)
                    {
                        69
                    } else {
                        58
                    };
                }
                71 => {
                    block_id =
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 45 {
                            68
                        } else {
                            70
                        };
                }
                72 => {
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = 14;
                    continue 'jump;
                    block_id = 72;
                    continue 'jump;
                }
                74 => {
                    block_id = if self.checkGrabEscape(actor, victim) != 0 {
                        73
                    } else {
                        72
                    };
                }
                75 => {
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    return;
                    block_id = 75;
                    continue 'jump;
                }
                77 => {
                    block_id = 16;
                    continue 'jump;
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    block_id = if !(self.checkGrabEscape(actor, victim) != 0) {
                        77
                    } else {
                        76
                    };
                }
                79 => {
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        (actor + field::Actor_rotation) + field::Vec4_y,
                        self.wrapAngle(self.f32((victim + field::Actor_rotation) + field::Vec4_y)),
                    );
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (victim + field::Actor_model) + field::ActorModel_position,
                        actor,
                    );
                    self.playMotion(actor, 186, 0);
                    self.linkActors(actor, victim);
                    self.put_i16(actor + field::Actor_queueThrow, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 20;
                    continue 'jump;
                    block_id = 79;
                    continue 'jump;
                }
                81 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 80;
                    continue 'jump;
                }
                82 => {
                    block_id = 20;
                    continue 'jump;
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    block_id = if !(self.i16(victim + field::Actor_actionStep) != 0) {
                        82
                    } else {
                        81
                    };
                }
                84 => {
                    self.setActorMode(actor, 11);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x200000000);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!0x800100) as u64));
                    };
                    block_id = 83;
                    continue 'jump;
                }
                85 => {
                    block_id = match self.i16(actor + field::Actor_actionStep) as i32 {
                        11 => 24,
                        10 => 36,
                        4 => 57,
                        3 => 75,
                        2 => 79,
                        1 => 80,
                        0 => 84,
                        _ => 20,
                    };
                }
                86 => {
                    victim = self.i32(actor + field::Actor_victim);
                    block_id = 85;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
}
