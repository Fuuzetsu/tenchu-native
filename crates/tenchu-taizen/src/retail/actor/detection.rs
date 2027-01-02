use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn processDetectionEvent(&self, type_: i16, actor: i32, event: i32) {
        let mut i: u32 = 0;
        let mut player: i32 = 0;
        if (!(actor != 0) || ((self.i16(actor + field::Actor_id) as i32) <= 0))
            || ((self.i16(actor + field::Actor_id) as i32) >= 6)
        {
            match type_ as i32 {
                8 | 11 => {
                    i = 0;
                    'cycle2: while i < self.u32(data::playerCount) {
                        player = self.i32(data::players + (i as i32) * 4);
                        if (player != 0)
                            && (self.distanceSquaredXZ(
                                event + field::DetectionEvent_position,
                                (player + 80) + field::Actor_collisionCenter,
                            ) < self.f32(event + field::DetectionEvent_rangeSquared))
                        {
                            self.setDetectionState(player, 4, type_, 1);
                        }
                        i = i.wrapping_add(1);
                    }
                }
                _ => {}
            }
            return;
        }
        if ((self.i16(actor + field::Actor_id) as i32) <= 0)
            || ((self.i16(actor + field::Actor_id) as i32) >= 6)
        {
            return;
        }
        match type_ as i32 {
            0 | 1 | 2 | 3 | 4 | 5 | 6 => {
                self.setDetectionState(actor, 2, type_, 1);
            }
            7 => {
                self.setDetectionState(actor, 8, type_, 1);
            }
            8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 => {
                self.setDetectionState(actor, 4, type_, 1);
            }
            17 => {
                self.setDetectionState(actor, 16, type_, 1);
            }
            _ => {}
        }
    }
    pub(crate) fn updatePlayerAwareness(&self, actor: i32) {
        let mut i: u32 = 0;
        let mut awareness: i32 = actor + field::Actor_awareness;
        'cycle1: loop {
            if i >= self.u32(data::playerCount) {
                break 'cycle1;
            }
            self.put_i8(
                ((actor + field::Actor_awareness) + (i as i32) * 16)
                    + field::PlayerAwareness_alerted,
                (((self.i8(
                    ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                        + field::PlayerThreat_alertCount,
                ) as i32)
                    != 0) as i32) as i8,
            );
            {
                let place = ((actor + field::Actor_awareness) + (i as i32) * 16)
                    + field::PlayerAwareness_alerted;
                self.put_i8(
                    place,
                    ((self.i8(place) as i32)
                        | (((self.i16(awareness + field::PlayerAwareness_alert) as i32)
                            == self.i32(data::fullAlert)) as i32)) as i8,
                );
            };
            i = i.wrapping_add(1);
            {
                let prior_value = awareness;
                awareness = prior_value.wrapping_add(16);
            };
        }
    }
    pub(crate) fn threatScale(&self, actor: i32) -> f32 {
        let mut player: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if !(player != 0) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if player != self.i32(actor + field::Actor_target) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            return self.f32(
                ((data::roster + field::ActorRoster_playerThreat)
                    + (self.i16(player + field::Actor_slot) as i32) * 12)
                    + field::PlayerThreat_scale,
            );
            i = i.wrapping_add(1);
        }
        1.0f32
    }
    pub(crate) fn approachRange(&self, actor: i32) -> f32 {
        let mut range: f32 =
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_approachRange);
        range = range * self.threatScale(actor);
        range
    }
    pub(crate) fn retreatRange(&self, actor: i32) -> f32 {
        let mut range: f32 =
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_retreatRange);
        range = range * self.threatScale(actor);
        range
    }
    pub(crate) fn countPlayerThreat(&self, actor: i32) {
        let mut player: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if !(player != 0) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if player != self.i32(actor + field::Actor_target) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            {
                let place = ((data::roster + field::ActorRoster_playerThreat)
                    + (self.i16(player + field::Actor_slot) as i32) * 12)
                    + field::PlayerThreat_count;
                self.put_i8(place, self.i8(place).wrapping_add(1));
            };
            if (self.u16(actor + field::Actor_reaction) as i32) >= 17 {
                {
                    let place = ((data::roster + field::ActorRoster_playerThreat)
                        + (self.i16(player + field::Actor_slot) as i32) * 12)
                        + field::PlayerThreat_alertCount;
                    self.put_i8(place, self.i8(place).wrapping_add(1));
                };
            }
            break 'cycle1;
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn updatePlayerThreat(&self) {
        let mut j: u32 = 0;
        let mut actor: i32 = 0;
        let mut other: i32 = 0;
        let mut mode: i8 = 0;
        let mut distance: f32 = 0.0f32;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                    + field::PlayerThreat_count,
                self.i8(
                    ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                        + field::PlayerThreat_pendingCount,
                ),
            );
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                    + field::PlayerThreat_alertCount,
                self.i8(
                    ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                        + field::PlayerThreat_pendingAlerts,
                ),
            );
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                    + field::PlayerThreat_pendingCount,
                0,
            );
            self.put_i8(
                ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                    + field::PlayerThreat_pendingAlerts,
                0,
            );
            if (self.i8(
                ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                    + field::PlayerThreat_alertCount,
            ) as i32)
                >= 6
            {
                self.put_f32(
                    ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                        + field::PlayerThreat_scale,
                    self.f32(data::threatScales + 24),
                );
            } else {
                self.put_f32(
                    ((data::roster + field::ActorRoster_playerThreat) + (i as i32) * 12)
                        + field::PlayerThreat_scale,
                    self.f32(
                        data::threatScales
                            + (self.i8(((data::roster + field::ActorRoster_playerThreat)
                                + (i as i32) * 12)
                                + field::PlayerThreat_alertCount)
                                as i32)
                                * 4,
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < self.u32(data::playerCount) {
            actor = self.i32(data::players + (i as i32) * 4);
            if self.f32(actor + field::Actor_health) < 1.0f32 {
                i = i.wrapping_add(1);
                continue 'cycle2;
            }
            j = 0;
            'cycle3: while j < self.u32(data::playerCount) {
                other = self.i32(data::players + (j as i32) * 4);
                if self.f32(other + field::Actor_health) < 1.0f32 {
                    j = j.wrapping_add(1);
                    continue 'cycle3;
                }
                if (!(other != 0) || !(self.actorDeathState(other) != 0))
                    || (self.actorMovementMode(other) != 0)
                {
                    j = j.wrapping_add(1);
                    continue 'cycle3;
                }
                if i == j {
                    j = j.wrapping_add(1);
                    continue 'cycle3;
                }
                if ((self.u8(actor + field::Actor_faction) as i32)
                    == (self.u8(other + field::Actor_faction) as i32))
                    && (self.u8(actor + field::Actor_faction) != 0)
                {
                    j = j.wrapping_add(1);
                    continue 'cycle3;
                }
                mode = self.i8(data::currentStage + field::MissionStage_gameMode);
                distance = self.squareRoot(self.distanceSquaredXYZ(
                    actor + field::Actor_position,
                    other + field::Actor_position,
                ));
                if distance < 2000.0f32 {
                    self.recordPlayerDistance(actor, distance);
                }
                if ((mode as i32) == 1)
                    && (self.i16(
                        ((actor + field::Actor_awareness) + (j as i32) * 16)
                            + field::PlayerAwareness_alert,
                    ) != 0)
                {
                    self.setDetectionState(other, 16, 17, 1);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn detectionPriority(&self, state: i32) -> i32 {
        match state {
            1 => {
                return 0;
            }
            2 => {
                return 1;
            }
            8 => {
                return 2;
            }
            4 => {
                return 3;
            }
            16 => {
                return 4;
            }
            _ => {}
        }
        0
    }
    pub(crate) fn setDetectionState(&self, actor: i32, state: i16, event: i16, keepHigher: i32) {
        let mut current: i32 = 0;
        let mut next: i32 = 0;
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            return;
        }
        current = self.detectionPriority(self.u16(actor + field::Actor_detectionState) as i32);
        next = self.detectionPriority(state as i32);
        if (keepHigher != 0) && (next < current) {
            return;
        }
        self.put_u16(actor + field::Actor_detectionState, state as u16);
        self.put_i32(
            actor + field::Actor_detectionTimer,
            self.i32(
                ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                    + (event as i32) * 20)
                    + field::DetectionRule_playerDuration,
            ),
        );
    }
    pub(crate) fn clearDetection(&self, actor: i32) {
        self.put_u16(actor + field::Actor_detectionState, 2);
        self.put_i32(actor + field::Actor_detectionTimer, 0);
    }
    pub(crate) fn enemyDuration(&self, type_: i32) -> i32 {
        self.i32(
            ((self.i32(data::enemySettings) + field::EnemySettings_rules) + type_ * 20)
                + field::DetectionRule_enemyDuration,
        )
    }
    pub(crate) fn pollDetectionEvents(&self, actor: i32) {
        let mut event: i32 =
            self.i32((data::roster + field::ActorRoster_eventHead) + field::DetectionEvent_next);
        let reaction: u16 = self.u16(actor + field::Actor_reaction);
        if !(event != 0) {
            self.put_u16(actor + field::Actor_detectionState, reaction);
            return;
        }
        'cycle1: loop {
            if (reaction as i32) > (self.i16(event + field::DetectionEvent_type) as i32) {
                break 'cycle1;
            }
            if (self.i32(event + field::DetectionEvent_source) != actor)
                && (self.distanceSquaredXZ(
                    event + field::DetectionEvent_position,
                    (actor + 80) + field::Actor_collisionCenter,
                ) < self.f32(event + field::DetectionEvent_rangeSquared))
            {
                if (self.i16(event + field::DetectionEvent_type) as i32) == 17 {
                    self.scoreEnemyDetection(actor);
                }
                self.put_u16(
                    actor + field::Actor_detectionState,
                    self.i16(event + field::DetectionEvent_type) as u16,
                );
                self.put_i32(
                    actor + field::Actor_detectionTimer,
                    self.enemyDuration(self.i16(event + field::DetectionEvent_type) as i32),
                );
                self.put_i8(
                    event + field::DetectionEvent_listeners,
                    self.i8(event + field::DetectionEvent_listeners)
                        .wrapping_add(1),
                );
                if (self.i8(event + field::DetectionEvent_listeners) as i32)
                    >= (self.i8(event + field::DetectionEvent_maxListeners) as i32)
                {
                    self.finishEvent(event);
                }
                return;
            }
            event = self.i32(event + field::DetectionEvent_next);
            if !(event != 0) {
                break 'cycle1;
            }
        }
        self.put_u16(actor + field::Actor_detectionState, reaction);
    }
    pub(crate) fn scoreEnemyDetection(&self, actor: i32) {
        if ((!(((self.u16(data::sceneFlags) as i32) & 4) != 0)
            && (((self.i16(actor + field::Actor_id) as i32) < 5100)
                || ((self.i16(actor + field::Actor_id) as i32) >= 5301)))
            && ((self.i16(actor + field::Actor_id) as i32) != 100))
            && !((self.u32(actor + field::Actor_flags) & 0x100000) != 0)
        {
            if !(((self.u8(actor + field::Actor_scoreFlags) as i32) & 2) != 0)
                && (self.isPlayer(self.i32(actor + field::Actor_target)) != 0)
            {
                self.recordDetection(
                    self.i16(self.i32(actor + field::Actor_target) + field::Actor_slot) as i32,
                );
            }
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x100000);
            };
        }
    }
    pub(crate) fn postDetectionEvent(
        &self,
        actor: i32,
        type_: i16,
        parameter: i16,
        target: i32,
        origin: i32,
        position: i32,
    ) {
        let mut after: i32 = 0;
        let mut current: i32 = 0;
        let mut i: i32 = 0;
        let mut next: i32 = 0;
        let mut last: i32 = 0;
        let mut seen: i32 = 0;
        let mut event: i32 = 0;
        self.put_i32(
            actor + field::Actor_detectionTimer,
            self.enemyDuration(type_ as i32),
        );
        current =
            self.i32((data::roster + field::ActorRoster_eventHead) + field::DetectionEvent_next);
        if !(current != 0) {
            after = data::roster + field::ActorRoster_eventHead;
        } else {
            last = data::roster + field::ActorRoster_eventHead;
            after = 0;
            seen = 0;
            'cycle1: loop {
                if target == self.i32(current + field::DetectionEvent_target) {
                    if (self.i16(current + field::DetectionEvent_type) as i32) == (type_ as i32) {
                        event = current;
                        after = self.i32(current + field::DetectionEvent_prev);
                        break 'cycle1;
                    }
                    if (self.i16(current + field::DetectionEvent_type) as i32) > (type_ as i32) {
                        self.put_i32(
                            current + field::DetectionEvent_timer,
                            self.i32(
                                ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                                    + (self.i16(current + field::DetectionEvent_type) as i32) * 20)
                                    + field::DetectionRule_duration,
                            ),
                        );
                        return;
                    }
                    next = self.i32(current + field::DetectionEvent_next);
                    self.finishEvent(current);
                    current = next;
                } else {
                    if !(event != 0)
                        && ((self.i16(current + field::DetectionEvent_type) as i32)
                            < (type_ as i32))
                    {
                        after = current;
                        break 'cycle1;
                    }
                    last = current;
                    current = self.i32(current + field::DetectionEvent_next);
                }
                seen = seen.wrapping_add(1);
                if !(current != 0) {
                    break 'cycle1;
                }
            }
            if !(after != 0) {
                after = last;
            }
        }
        if !(event != 0) {
            i = 0;
            'cycle2: while i < 96 {
                if (self.i32(
                    ((data::roster + field::ActorRoster_detectionEvents) + i * 64)
                        + field::DetectionEvent_next,
                ) != 0)
                    || (self.i32(
                        ((data::roster + field::ActorRoster_detectionEvents) + i * 64)
                            + field::DetectionEvent_prev,
                    ) != 0)
                {
                    i = i.wrapping_add(1);
                    continue 'cycle2;
                }
                event = (data::roster + field::ActorRoster_detectionEvents) + i * 64;
                if after != 0 {
                    self.put_i32(
                        event + field::DetectionEvent_next,
                        self.i32(after + field::DetectionEvent_next),
                    );
                } else {
                    self.put_i32(event + field::DetectionEvent_next, 0);
                }
                self.put_i32(event + field::DetectionEvent_prev, after);
                if self.i32(after + field::DetectionEvent_next) != 0 {
                    self.put_i32(
                        self.i32(after + field::DetectionEvent_next) + field::DetectionEvent_prev,
                        event,
                    );
                }
                self.put_i32(after + field::DetectionEvent_next, event);
                break 'cycle2;
                i = i.wrapping_add(1);
            }
        }
        if event != 0 {
            self.put_i16(event + field::DetectionEvent_type, type_);
            self.put_i16(event + field::DetectionEvent_parameter, parameter);
            self.put_i8(event + field::DetectionEvent_listeners, 0);
            self.put_i32(event + field::DetectionEvent_source, actor);
            self.put_i32(event + field::DetectionEvent_target, target);
            self.put_i8(event + field::DetectionEvent_listeners, 0);
            self.storeVector(event + field::DetectionEvent_origin, origin);
            self.storeVector(event + field::DetectionEvent_position, position);
            self.put_i32(
                event + field::DetectionEvent_timer,
                self.i32(
                    ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                        + (type_ as i32) * 20)
                        + field::DetectionRule_duration,
                ),
            );
            self.put_f32(
                event + field::DetectionEvent_rangeSquared,
                self.f32(
                    ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                        + (type_ as i32) * 20)
                        + field::DetectionRule_rangeSquared,
                ),
            );
            if (self.i8(
                ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                    + (type_ as i32) * 20)
                    + field::DetectionRule_maxListeners,
            ) as i32)
                > 0
            {
                self.put_i8(
                    event + field::DetectionEvent_maxListeners,
                    self.i8(
                        ((self.i32(data::enemySettings) + field::EnemySettings_rules)
                            + (type_ as i32) * 20)
                            + field::DetectionRule_maxListeners,
                    ),
                );
            } else {
                self.put_i8(event + field::DetectionEvent_maxListeners, 100);
            }
        }
    }
}
