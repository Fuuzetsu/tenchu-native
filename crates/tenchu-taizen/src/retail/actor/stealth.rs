use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupStealthTask(&self, task: i32) -> i32 {
        self.releaseStealthKill();
        self.endTask(task);
        1
    }
    pub(crate) fn watchStealthKill(&self, task: i32) {
        let mut result: i32 = 0;
        let kill: i32 = task;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i16(kill + field::StealthTask_step, 100);
        }
        let mut choice1 = self.i16(kill + field::StealthTask_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(kill + field::StealthTask_duration, 64);
                    self.put_i16(kill + field::StealthTask_healed, 0);
                    self.put_i16(
                        kill + field::StealthTask_step,
                        self.i16(kill + field::StealthTask_step).wrapping_add(1),
                    );
                    self.put_f32(
                        kill + field::StealthTask_startHealth,
                        self.f32(
                            self.i32(kill + field::StealthTask_attacker) + field::Actor_health,
                        ),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.f32(kill + field::StealthTask_startHealth)
                        < self
                            .f32(self.i32(kill + field::StealthTask_attacker) + field::Actor_health)
                    {
                        self.put_i16(kill + field::StealthTask_healed, 1);
                    }
                    result = 0;
                    if (self.i32(kill + field::StealthTask_attack)
                        != self.i32(
                            self.i32(kill + field::StealthTask_attacker) + field::Actor_action,
                        ))
                        && !((self.u64(
                            self.i32(kill + field::StealthTask_victim) + field::Actor_statusFlags,
                        ) & 0x200000)
                            != 0)
                    {
                        if self
                            .i32(self.i32(kill + field::StealthTask_victim) + field::Actor_action)
                            != 33
                        {
                            self.playMotion(self.i32(kill + field::StealthTask_victim), 67, 0);
                            if self.put_i32(
                                self.i32(kill + field::StealthTask_victim)
                                    + field::Actor_damageSource,
                                self.i32(kill + field::StealthTask_attacker),
                            ) != 0
                            {
                                self.put_i16(
                                    self.i32(kill + field::StealthTask_victim)
                                        + field::Actor_damageSourceId,
                                    self.i16(
                                        self.i32(kill + field::StealthTask_attacker)
                                            + field::Actor_id,
                                    ),
                                );
                            } else {
                                self.put_i16(
                                    self.i32(kill + field::StealthTask_victim)
                                        + field::Actor_damageSourceId,
                                    -1,
                                );
                            }
                            self.setActorAction(self.i32(kill + field::StealthTask_victim), 33);
                        }
                        self.put_i16(kill + field::StealthTask_result, 2);
                        result = 2;
                    } else if !((self.u64(
                        self.i32(kill + field::StealthTask_attacker) + field::Actor_actionFlags,
                    ) & 512)
                        != 0)
                    {
                        self.put_i16(kill + field::StealthTask_result, 0);
                        result = 1;
                    }
                    if !(result != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        kill + field::StealthTask_step,
                        self.i16(kill + field::StealthTask_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_i16(
                        kill + field::StealthTask_step,
                        self.i16(kill + field::StealthTask_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 | 100 => {
                    {
                        let place = data::combatFlags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.releaseStealthKill();
                    self.endTask(task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn setStealthVictim(&self, victim: i32, action: i32, attacker: i32) -> i32 {
        self.put_u16((victim + field::Actor_model) + field::ActorModel_detail, 0);
        self.put_i32((victim + 80) + field::Actor_collisionMode, 0);
        self.put_u32(
            victim + field::Actor_previousHealthBits,
            self.u32(victim + field::Actor_healthBits),
        );
        self.put_f32(victim + field::Actor_health, 0.0f32);
        {
            let place = victim + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
        {
            let place = victim + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x200100);
        };
        self.put_i32(
            victim + field::Actor_partnerMotions,
            self.i32(self.i32(attacker + field::Actor_profile) + field::ActorProfile_motions),
        );
        {
            let place = victim + field::Actor_flags;
            self.put_u32(place, self.u32(place) & !0x80000000);
        };
        {
            let place = victim + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!1024) as u32));
        };
        self.put_f32(
            (victim + field::Actor_model) + field::ActorModel_lookYaw,
            0.0f32,
        );
        self.put_f32(
            (victim + field::Actor_model) + field::ActorModel_lookPitch,
            0.0f32,
        );
        self.setActorMode(victim, 6);
        {
            let place = victim + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) | 0x4000);
        };
        self.clearAilments(victim);
        self.put_i32(
            victim + field::Actor_updateAction,
            self.i32(
                self.i32(self.i32(attacker + field::Actor_profile) + field::ActorProfile_actions)
                    + action * 4,
            ),
        );
        self.put_i32(victim + field::Actor_action, action);
        self.put_i16(victim + field::Actor_actionStep, 0);
        self.put_i16(victim + field::Actor_actionSubstep, 0);
        1
    }
    pub(crate) fn startStealthKill(&self, attacker: i32, victim: i32, approach: i32) {
        let mut kill: i32 = 0;
        self.put_i32(victim + field::Actor_victim, victim);
        self.put_i32(victim + field::Actor_attacker, attacker);
        self.put_i8(victim + field::Actor_combatState, 13);
        self.put_i32(attacker + field::Actor_victim, victim);
        self.put_i32(attacker + field::Actor_attacker, attacker);
        {
            let place = attacker + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) | 512);
        };
        {
            let place = attacker + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x200100);
        };
        {
            let place = attacker + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 24);
        };
        self.setActorAction(attacker, self.i32(data::killActions + approach * 4));
        self.put_i16(attacker + field::Actor_bonusStep, 0);
        self.put_i8(attacker + field::Actor_bonusBlend, 0);
        self.put_i8(attacker + field::Actor_combatState, 13);
        self.setStealthVictim(
            victim,
            self.i32(data::deathActions + approach * 4),
            attacker,
        );
        {
            let place = victim + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x200000);
        };
        self.put_i16(
            victim + field::Actor_killBonus,
            self.rollKillBonus(100) as i16,
        );
        kill = self.createTask(
            data::watchStealthKill,
            9,
            96,
            0,
            17,
            data::stealthTaskName,
            data::cleanupStealthTask,
            data::cleanupStealthTask,
            0,
        );
        if kill != 0 {
            self.countStealthKill();
            self.put_i16(kill + field::StealthTask_step, 0);
            self.put_i32(kill + field::StealthTask_attacker, attacker);
            self.put_i32(kill + field::StealthTask_victim, victim);
            self.put_i32(
                kill + field::StealthTask_attack,
                self.i32(attacker + field::Actor_action),
            );
            match approach {
                0 => {
                    self.put_i16(kill + field::StealthTask_delay, 6);
                }
                1 => {
                    self.put_i16(kill + field::StealthTask_delay, 4);
                }
                2 => {
                    self.put_i16(kill + field::StealthTask_delay, 4);
                }
                3 => {
                    self.put_i16(kill + field::StealthTask_delay, 4);
                }
                4 => {
                    self.put_i16(kill + field::StealthTask_delay, 4);
                }
                5 => {
                    self.put_i16(kill + field::StealthTask_delay, 4);
                }
                _ => {}
            }
            if !((self.u64(victim + field::Actor_statusFlags) & 0x100000000) != 0) {
                if !(((self.u8(victim + field::Actor_scoreFlags) as i32) & 1) != 0) {
                    self.recordStealthKill(self.i16(attacker + field::Actor_slot) as i32, approach);
                }
                {
                    let place = victim + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x100000000);
                };
            }
            self.put_i16(kill + field::StealthTask_approach, approach as i16);
        }
    }
    pub(crate) fn clearPendingKill(&self, actor: i32) {
        if actor != 0 {
            self.put_u8(actor + field::Actor_killPending, 0);
            self.put_u32(actor + field::Actor_killStart, 0);
            self.put_i32(actor + field::Actor_killPartner, 0);
            self.put_u8(actor + field::Actor_killRole, 0);
        }
    }
    pub(crate) fn tryStealthKill(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let approach = locals.at(0);
        let height = locals.at(16);
        let mut target: i32 = 0;
        self.put_i32(approach, 0);
        target = self.findStealthTarget(actor, approach, height);
        if (self.i32(approach) > 0) && (self.i32(approach) <= 6) {
            self.clearPendingKill(actor);
            if !(self.u8(actor + field::Actor_killRole) != 0) {
                self.startStealthKill(actor, target, self.i32(approach) - 1);
            }
            return self.i32(approach);
        }
        0
    }
    pub(crate) fn updatePendingKill(&self, actor: i32) {
        let mut attacker: i32 = 0;
        let mut victim: i32 = 0;
        if (self.u8(actor + field::Actor_killRole) as i32) == 1 {
            return;
        }
        if (self.u8(actor + field::Actor_killRole) as i32) == 2 {
            attacker = self.i32(actor + field::Actor_killPartner);
            victim = actor;
            if self.u32(data::gameFrame) >= self.u32(actor + field::Actor_killStart) {
                self.startStealthKill(
                    attacker,
                    victim,
                    self.u8(victim + field::Actor_killApproach) as i32,
                );
                self.clearPendingKill(attacker);
                self.clearPendingKill(victim);
            }
        }
    }
    pub(crate) fn findStealthTarget(&self, actor: i32, approach: i32, height: i32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let mut list: i32 = 0;
        let mut count: i32 = 0;
        let mut other: i32 = 0;
        let mut kind: i32 = 0;
        let mut i: i32 = 0;
        let mut landing: i32 = 0;
        let delta = locals.at(240);
        let mut out: i32 = 0;
        let mut origin: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let down = locals.at(256);
        let mut point: i32 = 0;
        let mut probe: i32 = 0;
        kind = 0;
        landing = 0;
        self.defaultVector(delta);
        if self.u8(actor + field::Actor_killRole) != 0 {
            return 0;
        }
        if !(self.i8(data::profileData + field::SaveProfile_mode) != 0) {
            return 0;
        }
        if (self.u16(actor + field::Actor_detectionState) as i32) > 8 {
            return 0;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 128) != 0 {
            return 0;
        }
        self.put_f32(
            height,
            self.f32((actor + field::Actor_position) + field::Vec4_y),
        );
        count = self.i16(data::actorCount) as i32;
        list = self.i32(data::actorList);
        i = 0;
        'cycle1: while i < count {
            other = self.i32(list + i * 4);
            if (!(other != 0) || (actor == other))
                || (self.f32(other + field::Actor_health) < 1.0f32)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.i16(other + field::Actor_id) as i32) >= 10000)
                && ((self.i16(other + field::Actor_id) as i32) < 0x278e)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u64(other + field::Actor_actionFlags) & 0x1000001e224) != 0 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.i16(
                ((other + field::Actor_awareness)
                    + (self.i16(actor + field::Actor_slot) as i32) * 16)
                    + field::PlayerAwareness_suspicion,
            ) != 0)
                || (self.i8(((other + field::Actor_awareness)
                    + (self.i16(actor + field::Actor_slot) as i32) * 16)
                    + field::PlayerAwareness_touched)
                    != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u8(other + field::Actor_killEligibility) as i32) != 1 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            out = delta;
            origin = actor + field::Actor_position;
            self.subtractXYZ(out, origin, other + field::Actor_position);
            if (self.getActorActionFlags(actor) & 4) != 0 {
                if (self.f32(delta + field::Vec4_y) < 60.0f32)
                    && (self.f32(delta + field::Vec4_y) >= -250.0f32)
                {
                    distance = self.distanceSquaredXZ(
                        other + field::Actor_position,
                        actor + field::Actor_position,
                    );
                    if distance <= ((175 * 175) as f32) {
                        angle = self.relativeBearing(
                            -self.f32(delta + field::Vec4_x),
                            -self.f32(delta + field::Vec4_z),
                            3.1415927410125732f32
                                + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        if (angle as f32).abs() < 1.5707963705062866f32 {
                            self.memset(down, 0, 16);
                            self.put_f32(down + 0, 0.0f32);
                            self.put_f32(down + 4, 15.0f32);
                            self.put_f32(down + 8, 0.0f32);
                            self.put_f32(down + 12, 1.0f32);
                            distance = 5.0f32
                                + (self.f32((other + 80) + field::Actor_radius)
                                    + self.f32((actor + 80) + field::Actor_radius));
                            angle = self.bearing(
                                self.f32(delta + field::Vec4_x),
                                self.f32(delta + field::Vec4_z),
                            );
                            point = delta;
                            self.storeVector(point, other + field::Actor_position);
                            {
                                let place = delta + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place) + (distance * self.angleSin(angle)),
                                );
                            };
                            {
                                let place = delta + field::Vec4_z;
                                self.put_f32(
                                    place,
                                    self.f32(place) + (distance * self.angleCos(angle)),
                                );
                            };
                            {
                                let place = delta + field::Vec4_y;
                                self.put_f32(place, self.f32(place) - 10.0f32);
                            };
                            if self.traceTerrain(delta, down, hit, 0x20000, 0, 1) != 0 {
                                self.put_f32(
                                    height,
                                    self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
                                );
                                landing = 4 + 1;
                            } else {
                                self.put_f32(height, 10000.0f32);
                            }
                            if landing == (4 + 1) {
                                match self.u16(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_model,
                                ) as i32
                                {
                                    1 => probe = 3,
                                    _ => probe = 2,
                                }
                                if !(self.stealthPathBlocked(actor, other, probe) != 0) {
                                    kind = 4 + 1;
                                }
                            } else if !(self.stealthPathBlocked(actor, other, 4) != 0) {
                                kind = 5 + 1;
                            }
                        }
                    }
                }
            } else if self.f32(delta + field::Vec4_y).abs() < 60.0f32 {
                distance = self.distanceSquaredXZ(
                    other + field::Actor_position,
                    actor + field::Actor_position,
                );
                if distance <= ((175 * 175) as f32) {
                    angle = self.relativeBearing(
                        -self.f32(delta + field::Vec4_x),
                        -self.f32(delta + field::Vec4_z),
                        3.1415927410125732f32
                            + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    if (angle as f32).abs() < 1.5707963705062866f32 {
                        if self.f32(delta + field::Vec4_y).abs() < 10.0f32 {
                            if !(self.stealthPathBlocked(actor, other, 0) != 0) {
                                angle = self.relativeBearing(
                                    self.f32(delta + field::Vec4_x),
                                    self.f32(delta + field::Vec4_z),
                                    3.1415927410125732f32
                                        + self.f32((other + field::Actor_rotation) + field::Vec4_y),
                                );
                                if (angle as f32).abs() < (3.1415927410125732f32 / 3.0f32) {
                                    kind = 0 + 1;
                                } else if (angle as f32).abs()
                                    > ((2.0f32 * 3.1415927410125732f32) / 3.0f32)
                                {
                                    kind = 3 + 1;
                                } else if angle < 0.0f32 {
                                    kind = 1 + 1;
                                } else {
                                    kind = 2 + 1
                                }
                            }
                        } else if !(self.stealthPathBlocked(actor, other, 4) != 0) {
                            kind = 5 + 1;
                        }
                    }
                }
            }
            self.put_i32(approach, kind);
            if kind != 0 {
                return other;
            }
            i = i.wrapping_add(1);
        }
        0
    }
}
