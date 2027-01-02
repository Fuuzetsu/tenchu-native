use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn canSeeActor(&self, actor: i32, other: i32) -> i32 {
        let locals = self.locals(48);
        let mut visible: i32 = 0;
        let delta = locals.at(0);
        let target = locals.at(16);
        let eye = locals.at(32);
        let mut out: i32 = 0;
        let mut end: i32 = 0;
        let mut center: i32 = 0;
        visible = 0;
        self.defaultVector(delta);
        self.defaultVector(target);
        self.defaultVector(eye);
        self.jointPosition(eye, actor + field::Actor_model, 9);
        center = target;
        self.storeVector(center, (other + 80) + field::Actor_collisionCenter);
        {
            let place = target + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 30.0f32);
        };
        out = delta;
        end = target;
        self.subtractXYZ(out, end, eye);
        self.put_f32(delta + field::Vec4_w, 1.0f32);
        if self.clearSight(eye, delta, (!16) as u32, 16) != 0 {
            visible = 1;
        }
        visible
    }
    pub(crate) fn updateTargetDistances(&self, actor: i32) {
        let mut center: i32 = 0;
        let mut entry: i32 = actor + field::Actor_awareness;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            center = (self.i32(entry + field::PlayerAwareness_player) + 80)
                + field::Actor_collisionCenter;
            self.put_f32(
                entry + field::PlayerAwareness_distance,
                self.squareRoot(
                    self.distanceSquaredXYZ((actor + 80) + field::Actor_collisionCenter, center),
                ),
            );
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = entry;
                    entry = prior_value.wrapping_add(16);
                }
            };
        }
    }
    pub(crate) fn assignPlayerTarget(&self, actor: i32, slot: i32) {
        let index: i32 = 0;
        self.put_i32(
            actor + field::Actor_target,
            self.i32(data::players + slot * 4),
        );
        {
            let place = ((actor + field::Actor_awareness) + index * 16)
                + field::PlayerAwareness_targetScore;
            self.put_i16(place, self.i16(place).wrapping_add(1));
        };
    }
    pub(crate) fn raiseTargetScore(&self, actor: i32, slot: i32, bonus: i16) {
        let mut excess: i16 = 0;
        let mut high: i16 = -1;
        let mut entry: i32 = actor + field::Actor_awareness;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if (high as i32) < (self.i16(entry + field::PlayerAwareness_targetScore) as i32) {
                high = self.i16(entry + field::PlayerAwareness_targetScore);
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = entry;
                    entry = prior_value.wrapping_add(16);
                }
            };
        }
        excess = (((high as i32) + (bonus as i32)) - 1000) as i16;
        if (excess as i32) > 0 {
            entry = actor + field::Actor_awareness;
            i = 0;
            'cycle2: loop {
                if i >= self.u32(data::playerCount) {
                    break 'cycle2;
                }
                self.put_i16(
                    entry + field::PlayerAwareness_targetScore,
                    (if ((self.i16(entry + field::PlayerAwareness_targetScore) as i32)
                        - (excess as i32))
                        > 0
                    {
                        (self.i16(entry + field::PlayerAwareness_targetScore) as i32)
                            - (excess as i32)
                    } else {
                        0
                    }) as i16,
                );
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = entry;
                        entry = prior_value.wrapping_add(16);
                    }
                };
            }
            self.put_i16(
                ((actor + field::Actor_awareness) + slot * 16) + field::PlayerAwareness_targetScore,
                1000,
            );
        } else {
            self.put_i16(
                ((actor + field::Actor_awareness) + slot * 16) + field::PlayerAwareness_targetScore,
                ((high as i32) + (bonus as i32)) as i16,
            );
        }
    }
    pub(crate) fn resetTargetScores(&self, actor: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i16(
                ((actor + field::Actor_awareness) + i * 16) + field::PlayerAwareness_targetScore,
                0,
            );
            self.put_i16(
                ((actor + field::Actor_awareness) + i * 16) + field::PlayerAwareness_alert,
                0,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn initTargetScores(&self, actor: i32) {
        let mut entry: i32 = actor + field::Actor_awareness;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            self.put_i32(
                entry + field::PlayerAwareness_player,
                self.i32(data::players + (i as i32) * 4),
            );
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = entry;
                    entry = prior_value.wrapping_add(16);
                }
            };
        }
        self.put_i16(actor + field::Actor_targetingTimer, 0);
        self.put_i32(
            actor + field::Actor_targeting,
            data::targetingRules
                + (self.i16(
                    self.i32(actor + field::Actor_profile) + field::ActorProfile_targetingIndex,
                ) as i32)
                    * 12,
        );
        self.resetTargetScores(actor);
    }
    pub(crate) fn scoreAttackTarget(&self, mut attacker: i32, target: i32) {
        let mut slot: i32 = 0;
        let mut bonus: i16 = 0;
        if self.i32((attacker + 80) + field::Actor_owner) != 0 {
            attacker = self.i32((attacker + 80) + field::Actor_owner);
        }
        if self.i32((target + 80) + field::Actor_owner) != 0 {
            attacker = self.i32((target + 80) + field::Actor_owner);
        }
        if !(((((self.i16(attacker + field::Actor_id) as i32) >= 1)
            && ((self.i16(attacker + field::Actor_id) as i32) < 6))
            || (((self.i16(attacker + field::Actor_id) as i32) >= 1000)
                && ((self.i16(attacker + field::Actor_id) as i32) < 9601)))
            || (((self.i16(attacker + field::Actor_id) as i32) >= 9000)
                && ((self.i16(attacker + field::Actor_id) as i32) <= 9600)))
        {
            return;
        }
        if !(((((self.i16(target + field::Actor_id) as i32) >= 1)
            && ((self.i16(target + field::Actor_id) as i32) < 6))
            || (((self.i16(target + field::Actor_id) as i32) >= 1000)
                && ((self.i16(target + field::Actor_id) as i32) < 9601)))
            || (((self.i16(target + field::Actor_id) as i32) >= 9000)
                && ((self.i16(target + field::Actor_id) as i32) <= 9600)))
        {
            return;
        }
        if self.isPlayer(attacker) != 0 {
            return;
        }
        if !(self.isPlayer(target) != 0) {
            return;
        }
        slot = self.i16(target + field::Actor_slot) as i32;
        bonus = self
            .i16(self.i32(attacker + field::Actor_targeting) + field::TargetingRules_attackBonus);
        if (bonus as i32) > 999 {
            self.raiseTargetScore(attacker, slot, 127);
        } else {
            {
                let place = ((attacker + field::Actor_awareness) + slot * 16)
                    + field::PlayerAwareness_targetScore;
                self.put_i16(place, ((self.i16(place) as i32) + (bonus as i32)) as i16);
            };
        }
    }
    pub(crate) fn scoreDamageSource(&self, victim: i32, mut source: i32) {
        let mut slot: i32 = 0;
        let mut bonus: i16 = 0;
        if self.i32((source + 80) + field::Actor_owner) != 0 {
            source = self.i32((source + 80) + field::Actor_owner);
        }
        if self.i32((victim + 80) + field::Actor_owner) != 0 {
            source = self.i32((victim + 80) + field::Actor_owner);
        }
        if !(((((self.i16(source + field::Actor_id) as i32) >= 1)
            && ((self.i16(source + field::Actor_id) as i32) < 6))
            || (((self.i16(source + field::Actor_id) as i32) >= 1000)
                && ((self.i16(source + field::Actor_id) as i32) < 9601)))
            || (((self.i16(source + field::Actor_id) as i32) >= 9000)
                && ((self.i16(source + field::Actor_id) as i32) <= 9600)))
        {
            return;
        }
        if !(((((self.i16(victim + field::Actor_id) as i32) >= 1)
            && ((self.i16(victim + field::Actor_id) as i32) < 6))
            || (((self.i16(victim + field::Actor_id) as i32) >= 1000)
                && ((self.i16(victim + field::Actor_id) as i32) < 9601)))
            || (((self.i16(victim + field::Actor_id) as i32) >= 9000)
                && ((self.i16(victim + field::Actor_id) as i32) <= 9600)))
        {
            return;
        }
        if self.isPlayer(victim) != 0 {
            return;
        }
        if !(self.isPlayer(source) != 0) {
            return;
        }
        slot = self.i16(source + field::Actor_slot) as i32;
        bonus =
            self.i16(self.i32(victim + field::Actor_targeting) + field::TargetingRules_damageBonus);
        if (bonus as i32) > 999 {
            self.raiseTargetScore(victim, slot, 127);
        } else {
            {
                let place = ((victim + field::Actor_awareness) + slot * 16)
                    + field::PlayerAwareness_targetScore;
                self.put_i16(place, ((self.i16(place) as i32) + (bonus as i32)) as i16);
            };
        }
    }
    pub(crate) fn updateTargetScores(&self, actor: i32) {
        let mut entry: i32 = actor + field::Actor_awareness;
        let mut i: u32 = 0;
        'cycle1: loop {
            if i >= self.u32(data::playerCount) {
                break 'cycle1;
            }
            if !(self.i32(entry + field::PlayerAwareness_player) != 0) {
                self.put_i16(entry + field::PlayerAwareness_targetScore, 0);
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = entry;
                        entry = prior_value.wrapping_add(16);
                    }
                };
                continue 'cycle1;
            }
            if self.f32(self.i32(entry + field::PlayerAwareness_player) + field::Actor_health)
                < 1.0f32
            {
                self.put_i16(entry + field::PlayerAwareness_targetScore, 0);
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = entry;
                        entry = prior_value.wrapping_add(16);
                    }
                };
                continue 'cycle1;
            }
            if ((self.u8(self.i32(entry + field::PlayerAwareness_player) + field::Actor_faction)
                as i32)
                == (self.u8(actor + field::Actor_faction) as i32))
                && (self.u8(self.i32(entry + field::PlayerAwareness_player) + field::Actor_faction)
                    != 0)
            {
                self.put_i16(entry + field::PlayerAwareness_targetScore, 0);
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = entry;
                        entry = prior_value.wrapping_add(16);
                    }
                };
                continue 'cycle1;
            }
            if ((self.i32(entry + field::PlayerAwareness_player) != 0)
                && (self.actorDeathState(self.i32(entry + field::PlayerAwareness_player)) != 0))
                && !(self.actorMovementMode(self.i32(entry + field::PlayerAwareness_player)) != 0)
            {
                if self.f32(entry + field::PlayerAwareness_distance)
                    < (1.2999999523162842f32
                        * self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_closeRange,
                        ))
                {
                    {
                        let place = entry + field::PlayerAwareness_targetScore;
                        self.put_i16(place, ((self.i16(place) as i32) + 2) as i16);
                    };
                } else if self.f32(entry + field::PlayerAwareness_distance)
                    < (1.5f32 * self.approachRange(actor))
                {
                    self.put_i16(
                        entry + field::PlayerAwareness_targetScore,
                        self.i16(entry + field::PlayerAwareness_targetScore)
                            .wrapping_add(1),
                    );
                } else if self.f32(entry + field::PlayerAwareness_distance) < 1000.0f32 {
                    {
                        let place = entry + field::PlayerAwareness_targetScore;
                        self.put_i16(place, ((self.i16(place) as i32) - 10) as i16);
                    };
                } else if self.f32(entry + field::PlayerAwareness_distance) < 1500.0f32 {
                    {
                        let place = entry + field::PlayerAwareness_targetScore;
                        self.put_i16(place, ((self.i16(place) as i32) - 100) as i16);
                    };
                }
                self.put_i16(
                    entry + field::PlayerAwareness_targetScore,
                    (if (self.i16(entry + field::PlayerAwareness_targetScore) as i32) < 0 {
                        0
                    } else if (self.i16(entry + field::PlayerAwareness_targetScore) as i32) > 1000 {
                        1000
                    } else {
                        self.i16(entry + field::PlayerAwareness_targetScore) as i32
                    }) as i16,
                );
            } else {
                {
                    let place = entry + field::PlayerAwareness_targetScore;
                    self.put_i16(place, ((self.i16(place) as i32) - 10) as i16);
                };
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = entry;
                    entry = prior_value.wrapping_add(16);
                }
            };
        }
    }
    pub(crate) fn choosePlayerTarget(&self, actor: i32, force: i32) {
        let mut entry: i32 = 0;
        let mut best: i16 = 0;
        let mut i: u32 = 0;
        let mut target: i32 = 0;
        let mut selected: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut alternate: f32 = 0.0f32;
        let mut center: i32 = 0;
        if !(force != 0) {
            self.updatePlayerAwareness(actor);
            self.updateTargetScores(actor);
            if self.i32(actor + field::Actor_action)
                == self.i32(actor + field::Actor_previousAction)
            {
                return;
            }
            if (self.i8(actor + field::Actor_mode) as i32) == 4 {
                return;
            }
        }
        selected = 0;
        entry = actor + field::Actor_awareness;
        best = -1;
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if (best as i32) < (self.i16(entry + field::PlayerAwareness_targetScore) as i32) {
                best = self.i16(entry + field::PlayerAwareness_targetScore);
                selected = entry;
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = entry;
                    entry = prior_value.wrapping_add(16);
                }
            };
        }
        if selected != 0 {
            target = self.i32(selected + field::PlayerAwareness_player);
            if self.i32(target + field::Actor_alternateTarget) != 0 {
                distance = self.squareRoot(self.distanceSquaredXYZ(
                    (actor + 80) + field::Actor_collisionCenter,
                    (target + 80) + field::Actor_collisionCenter,
                ));
                center = (self.i32(target + field::Actor_alternateTarget) + 80)
                    + field::Actor_collisionCenter;
                alternate = self.squareRoot(
                    self.distanceSquaredXYZ((actor + 80) + field::Actor_collisionCenter, center),
                );
                if alternate < distance {
                    target = self.i32(target + field::Actor_alternateTarget);
                    self.put_f32(selected + field::PlayerAwareness_distance, alternate);
                } else {
                    self.put_f32(selected + field::PlayerAwareness_distance, distance);
                }
            }
            if self.i32(actor + field::Actor_target) != target {
                self.signalPlayerAlert(actor, 0);
            }
            self.put_i32(actor + field::Actor_target, target);
            self.put_f32(
                actor + field::Actor_targetDistance,
                self.f32(selected + field::PlayerAwareness_distance),
            );
        } else {
            self.put_f32(actor + field::Actor_targetDistance, 10000000.0f32);
        }
    }
}
