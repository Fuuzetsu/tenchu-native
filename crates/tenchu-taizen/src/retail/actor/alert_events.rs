use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetReaction(&self, actor: i32) {
        self.put_u16(actor + field::Actor_reactionStep, 0);
        self.put_u16(actor + field::Actor_reactionSubstep, 0);
        self.put_i32(actor + field::Actor_reactionTimer, 0);
    }
    pub(crate) fn startInvestigation(&self, actor: i32, other: i32, point: i32, signal: i32) {
        let mut dst: i32 = 0;
        self.put_u16(actor + field::Actor_reaction, 11);
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 256);
        };
        self.resetReaction(actor);
        dst = actor + field::Actor_alertPosition;
        self.storeVector(dst, point);
        if signal != 0 {
            self.postDetectionEvent(actor, 11, 2, other, point, point);
        }
    }
    pub(crate) fn investigateActor(&self, actor: i32, signal: i32) -> i32 {
        let locals = self.locals(16);
        let mut other: i32 = 0;
        let point = locals.at(0);
        self.defaultVector(point);
        if {
            other = self.findVisibleAlly(point, actor);
            other
        } != 0
        {
            self.startInvestigation(actor, other, point, signal);
            return 1;
        }
        if {
            other = self.findVisibleFallenActor(point, actor);
            other
        } != 0
        {
            self.startInvestigation(actor, other, point, signal);
            return 1;
        }
        0
    }
    pub(crate) fn searchPosition(&self, actor: i32, position: i32, signal: i32) {
        self.put_u16(actor + field::Actor_reaction, 5);
        self.put_i16(
            actor + field::Actor_searchTimer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                150
            } else {
                180
            }) as i16,
        );
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 256);
        };
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        self.resetReaction(actor);
        self.storeVector(actor + field::Actor_alertPosition, position);
    }
    pub(crate) fn investigatePosition(&self, actor: i32, position: i32, signal: i32) {
        self.put_u16(actor + field::Actor_reaction, 8);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 256);
        };
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        self.resetReaction(actor);
        self.storeVector(actor + field::Actor_alertPosition, position);
        if signal != 0 {
            self.postDetectionEvent(actor, 8, 0, actor, position, position);
        }
    }
    pub(crate) fn investigatePlayers(&self, actor: i32, signal: i32) {
        let mut entry: i32 = 0;
        let mut i: u32 = 0;
        self.put_u16(actor + field::Actor_reaction, 9);
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        self.resetReaction(actor);
        entry = actor + field::Actor_awareness;
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if ((self.i32(entry + field::PlayerAwareness_player) != 0)
                && (self.actorDeathState(self.i32(entry + field::PlayerAwareness_player)) != 0))
                && !(self.actorMovementMode(self.i32(entry + field::PlayerAwareness_player)) != 0)
            {
                if signal != 0 {
                    self.postDetectionEvent(
                        actor,
                        9,
                        1,
                        self.i32(entry + field::PlayerAwareness_player),
                        self.i32(entry + field::PlayerAwareness_player) + field::Actor_position,
                        self.i32(entry + field::PlayerAwareness_player) + field::Actor_position,
                    );
                }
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
    pub(crate) fn signalAttack(&self, actor: i32, source: i32, point: i32, signal: i32) {
        let mut player: i32 = 0;
        if !(source != 0) {
            self.postDetectionEvent(
                actor,
                12,
                0,
                actor,
                actor + field::Actor_position,
                actor + field::Actor_position,
            );
            return;
        }
        if self.isPlayer(actor) != 0 {
            return;
        }
        if ((self.i16(source + field::Actor_id) as i32) >= 1)
            && ((self.i16(source + field::Actor_id) as i32) <= 5)
        {
            player = source;
        } else if (((self.i16(source + field::Actor_id) as i32) >= 10000)
            && ((self.i16(source + field::Actor_id) as i32) <= (10000 + 126)))
            && (self.i32((source + 80) + field::Actor_owner) != 0)
        {
            player = self.i32((source + 80) + field::Actor_owner);
        }
        if signal != 0 {
            if player != 0 {
                self.postDetectionEvent(
                    actor,
                    12,
                    0,
                    source,
                    player + field::Actor_position,
                    player + field::Actor_position,
                );
            } else {
                self.postDetectionEvent(
                    actor,
                    12,
                    0,
                    actor,
                    actor + field::Actor_position,
                    actor + field::Actor_position,
                );
            }
        }
    }
    pub(crate) fn endInvestigation(&self, actor: i32, signal: i32) {
        self.put_u16(actor + field::Actor_reaction, 13);
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!256) as u32));
        };
        self.resetReaction(actor);
        if signal != 0 {
            self.postDetectionEvent(
                actor,
                13,
                4,
                0,
                actor + field::Actor_position,
                actor + field::Actor_position,
            );
        }
    }
    pub(crate) fn searchTargetPosition(&self, actor: i32, signal: i32) {
        let mut position: i32 = 0;
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!128) as u32));
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 256);
        };
        self.put_u16(actor + field::Actor_reactionStep, 0);
        self.put_u16(actor + field::Actor_reaction, 6);
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        position = (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter;
        self.storeVector(actor + field::Actor_alertPosition, position);
        self.put_i16(
            actor + field::Actor_searchTimer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                150
            } else {
                180
            }) as i16,
        );
        if signal != 0 {
            self.raiseEnemyAlert(actor, 6, 5);
        }
    }
    pub(crate) fn signalTargetAlert(&self, actor: i32, signal: i32) {
        if signal != 0 {
            self.raiseEnemyAlert(actor, 14, 5);
            self.postDetectionEvent(
                actor,
                14,
                5,
                self.i32(actor + field::Actor_target),
                actor + field::Actor_alertPosition,
                actor + field::Actor_alertPosition,
            );
        }
    }
    pub(crate) fn signalPlayerAlert(&self, actor: i32, enabled: i32) {
        let mut entry: i32 = 0;
        let mut i: u32 = 0;
        if enabled != 0 {
            self.scoreEnemyDetection(actor);
            entry = actor + field::Actor_awareness;
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                if (((self.i32(entry + field::PlayerAwareness_player) != 0)
                    && (self.actorDeathState(self.i32(entry + field::PlayerAwareness_player))
                        != 0))
                    && !(self.actorMovementMode(self.i32(entry + field::PlayerAwareness_player))
                        != 0))
                    && (self.i16(entry + field::PlayerAwareness_alert) != 0)
                {
                    if (self.u16(actor + field::Actor_reaction) as i32) != 17 {
                        self.raiseTargetScore(actor, i as i32, 127);
                        self.choosePlayerTarget(actor, 1);
                    }
                    self.postDetectionEvent(
                        actor,
                        17,
                        5,
                        self.i32(entry + field::PlayerAwareness_player),
                        self.i32(entry + field::PlayerAwareness_player) + field::Actor_position,
                        self.i32(entry + field::PlayerAwareness_player) + field::Actor_position,
                    );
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
    }
    pub(crate) fn broadcastPlayerAlert(&self, actor: i32, enabled: i32) -> i32 {
        let mut entry: i32 = 0;
        let mut i: u32 = 0;
        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
            return 0;
        }
        if enabled != 0 {
            entry = actor + field::Actor_awareness;
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                if (((self.i32(entry + field::PlayerAwareness_player) != 0)
                    && (self.actorDeathState(self.i32(entry + field::PlayerAwareness_player))
                        != 0))
                    && !(self.actorMovementMode(self.i32(entry + field::PlayerAwareness_player))
                        != 0))
                    && (self.i16(entry + field::PlayerAwareness_alert) != 0)
                {
                    self.postDetectionEvent(
                        actor,
                        17,
                        5,
                        self.i32(entry + field::PlayerAwareness_player),
                        self.i32(entry + field::PlayerAwareness_player) + field::Actor_position,
                        actor + field::Actor_position,
                    );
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
        0x80000
    }
    pub(crate) fn suppressedAlertMask(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
            0x80000
        } else {
            0
        }
    }
    pub(crate) fn searchLastSighting(&self, actor: i32) {
        self.put_u16(actor + field::Actor_reaction, 7);
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        self.put_u16(actor + field::Actor_reactionStep, 0);
        self.put_i32(actor + field::Actor_reactionTimer, 0);
        self.put_f32(actor + field::Actor_searchRange, 800.0f32);
        self.turnTowardTarget(actor);
        self.postDetectionEvent(
            actor,
            7,
            -1,
            self.i32(actor + field::Actor_target),
            actor + field::Actor_alertPosition,
            actor + field::Actor_alertPosition,
        );
    }
    pub(crate) fn beginEnemySearch(&self, actor: i32, reset: i32) -> i32 {
        let mut entry: i32 = 0;
        let mut i: u32 = 0;
        let mut range: f32 = 0.0f32;
        let mut signals: i32 = 0;
        if self.u16(actor + field::Actor_instanceId) != 0 {
            range = 0.5f32
                * self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_sightRange);
            entry = actor + field::Actor_awareness;
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                if (self.i16(entry + field::PlayerAwareness_alert) != 0)
                    && (self.f32(entry + field::PlayerAwareness_distance) > range)
                {
                    self.signalSearchPlayer(actor);
                    signals = signals.wrapping_add(1);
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
        if reset != 0 {
            self.searchLastSighting(actor);
            self.put_u16(actor + field::Actor_reactionSubstep, 0);
        } else {
            self.searchLastSighting(actor);
        }
        1
    }
    pub(crate) fn signalSearchPlayer(&self, actor: i32) -> i32 {
        let locals = self.locals(16);
        let point = locals.at(0);
        let mut out: i32 = 0;
        let mut entry: i32 = 0;
        let mut i: u32 = 0;
        self.defaultVector(point);
        entry = actor + field::Actor_awareness;
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            if self.i16(entry + field::PlayerAwareness_alert) != 0 {
                out = point;
                self.storeVector(out, actor + field::Actor_position);
                self.postDetectionEvent(
                    actor,
                    7,
                    0,
                    self.i32(entry + field::PlayerAwareness_player),
                    self.i32(entry + field::PlayerAwareness_player) + field::Actor_position,
                    point,
                );
                return 1;
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = entry;
                    entry = prior_value.wrapping_add(16);
                }
            };
        }
        0
    }
    pub(crate) fn skipEnemyReaction(&self, actor: i32) -> i32 {
        0
    }
    pub(crate) fn alertOnAttack(&self, actor: i32, source: i32, position: i32) {
        if (!(self.isPlayer(actor) != 0)
            && (((self.u8(actor + field::Actor_faction) as i32) == 1)
                || !(self.u8(actor + field::Actor_faction) != 0)))
            && (self.f32(actor + field::Actor_health) >= 1.0f32)
        {
            if (self.u16(actor + field::Actor_reaction) as i32) <= 11 {
                self.put_u16(actor + field::Actor_reaction, 12);
                self.put_u16(actor + field::Actor_reactionStep, 0);
                self.put_i32(actor + field::Actor_reactionTimer, 0);
            }
            self.signalAttack(actor, source, position, 1);
        }
    }
}
