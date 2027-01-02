use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn investigationTime(&self) -> i32 {
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            (((self.randomBelow(300) + 300) / 2) * 50) / 60
        } else {
            (self.randomBelow(300) + 300) / 2
        }
    }
    pub(crate) fn guardSearchPosition(&self, actor: i32) -> u32 {
        let locals = self.locals(16);
        let mut input: u32 = 0;
        let result = locals.at(0);
        input = 0;
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if (((self.i32(actor + field::Actor_motion) as u32) >= 150)
                        && ((self.i32(actor + field::Actor_motion) as u32) < 153))
                        || (((self.i32(actor + field::Actor_motion) as u32) >= 148)
                            && ((self.i32(actor + field::Actor_motion) as u32) <= 149))
                    {
                        input = 0x1800000;
                        return input;
                    }
                    self.put_i16(actor + field::Actor_investigateDelay, 10);
                    if (self.u32(actor + field::Actor_flags) & 256) != 0 {
                        self.facePosition(
                            actor,
                            actor + field::Actor_alertPosition,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                0.20000000298023224f32 * 1.2000000476837158f32
                            } else {
                                0.20000000298023224f32
                            },
                        );
                    }
                    if {
                        input = self.suppressedAlertMask(actor) as u32;
                        input
                    } != 0
                    {
                        return input;
                    }
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i32(actor + field::Actor_reactionTimer, self.investigationTime());
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ((self.u32(actor + field::Actor_flags) & 256) != 0)
                        && !(self.facePosition(
                            actor,
                            actor + field::Actor_alertPosition,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                0.20000000298023224f32 * 1.2000000476837158f32
                            } else {
                                0.20000000298023224f32
                            },
                        ) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    input = self.approachAlertPosition(actor, 10000.0f32, 1, result);
                    if self.i32(result) != 0 {
                        self.put_u16(
                            actor + field::Actor_reactionStep,
                            self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                        input = 0x80000000;
                        self.put_u16(actor + field::Actor_reaction, 1);
                        self.put_u16(actor + field::Actor_reactionStep, 0);
                    }
                    return input;
                }
                _ => {}
            }
            break;
        }
        if self.checkNewAlert(actor) != 0 {
            return input;
        }
        if self.checkItemDistraction(actor) != 0 {
            return input;
        }
        if (self.i16(actor + field::Actor_investigateDelay) as i32) > 0 {
            self.put_i16(
                actor + field::Actor_investigateDelay,
                self.i16(actor + field::Actor_investigateDelay)
                    .wrapping_sub(1),
            );
        }
        input
    }
    pub(crate) fn guardSearchTarget(&self, actor: i32) -> u32 {
        let locals = self.locals(16);
        let mut input: u32 = 0;
        let result = locals.at(0);
        if {
            input = self.suppressedAlertMask(actor) as u32;
            input
        } != 0
        {
            return input;
        }
        match self.u16(actor + field::Actor_reactionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_chargeStep, 0);
                self.put_i16(actor + field::Actor_chargeWindow, 0);
                self.put_i32(actor + field::Actor_reactionTimer, self.investigationTime());
                match self.u32(actor + field::Actor_reactionFlags).wrapping_shr(4) & 7 {
                    0 | 3 => {
                        self.put_u16(actor + field::Actor_reactionStep, 3);
                    }
                    _ => {
                        if (self.u32(actor + field::Actor_flags) & 256) != 0 {
                            self.put_f32(
                                actor + field::Actor_searchRange,
                                0.30000001192092896f32
                                    * self.squareRoot(self.distanceSquaredXZ(
                                        (actor + 80) + field::Actor_collisionCenter,
                                        actor + field::Actor_alertPosition,
                                    )),
                            );
                            if self.f32(actor + field::Actor_searchRange) < 150.0f32 {
                                self.put_f32(actor + field::Actor_searchRange, 150.0f32);
                            }
                            {
                                let place = actor + field::Actor_searchRange;
                                self.put_f32(
                                    place,
                                    self.f32(place) * self.f32(actor + field::Actor_searchRange),
                                );
                            };
                        } else {
                            self.put_f32(actor + field::Actor_searchRange, 2000.0f32);
                        }
                        self.put_u16(
                            actor + field::Actor_reactionStep,
                            self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                        );
                    }
                }
            }
            1 => {
                input = self.approachAlertPosition(
                    actor,
                    self.f32(actor + field::Actor_searchRange),
                    3,
                    result,
                );
                if self.i32(result) != 0 {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                    input = 0x80000000;
                    self.put_u16(actor + field::Actor_reaction, 1);
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    self.playProfileSound(actor, 2);
                }
                return input;
            }
            3 => {
                if {
                    let place = actor + field::Actor_reactionTimer;
                    let prior_value = self.i32(place);
                    let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                    changed
                } < 0
                {
                    self.put_u16(actor + field::Actor_reactionStep, 2);
                }
            }
            _ => {}
        }
        if self.checkNewAlert(actor) != 0 {
            return input;
        }
        self.checkItemDistraction(actor);
        input
    }
    pub(crate) fn signalSighting(&self, actor: i32) {
        let mut entry: i32 = 0;
        let mut i: u32 = 0;
        if self.i32(actor + field::Actor_target) != 0 {
            entry = actor + field::Actor_awareness;
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                if (self.i32(actor + field::Actor_target)
                    == self.i32(entry + field::PlayerAwareness_player))
                    && (self.i16(entry + field::PlayerAwareness_alert) != 0)
                {
                    self.setDetectionState(self.i32(actor + field::Actor_target), 8, 7, 1);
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
    pub(crate) fn guardLastSighting(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        let mut position: i32 = 0;
        if {
            input = self.suppressedAlertMask(actor) as u32;
            input
        } != 0
        {
            return input;
        }
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.playProfileSound(actor, 1);
                    self.put_i32(actor + field::Actor_reactionTimer, self.suspicionDuration());
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i16(
                        actor + field::Actor_investigateDelay,
                        self.alertDuration() as i16,
                    );
                    self.put_i16(actor + field::Actor_chargeWindow, 0);
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.signalSighting(actor);
                    if (self.f32(actor + field::Actor_targetDistance)
                        < (0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_sightRange,
                            )))
                        || (self.i32(actor + field::Actor_reactionTimer) <= 0)
                    {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x80000000);
                        };
                        self.put_u16(
                            actor + field::Actor_reactionStep,
                            self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    self.signalSighting(actor);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x80000000);
                    };
                    if (self.i16(actor + field::Actor_investigateDelay) as i32) > 0 {
                        break 'cases1;
                    }
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x80000000);
                    };
                    self.turnTowardTarget(actor);
                    self.playProfileSound(actor, 8);
                    self.signalPlayerAlert(actor, 1);
                    self.put_u16(actor + field::Actor_reaction, 17);
                    position =
                        (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter;
                    self.storeVector(actor + field::Actor_alertPosition, position);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 256);
                    };
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    input = 0x4000000;
                    return input;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_investigateDelay) as i32) > 0 {
            self.put_i16(
                actor + field::Actor_investigateDelay,
                self.i16(actor + field::Actor_investigateDelay)
                    .wrapping_sub(1),
            );
        }
        if (self.i32(actor + field::Actor_reactionTimer) > 0)
            && ((self.i16(data::difficulty) as i32) > 0)
        {
            self.put_i32(
                actor + field::Actor_reactionTimer,
                self.i32(actor + field::Actor_reactionTimer).wrapping_sub(1),
            );
        }
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            self.turnTowardYaw(
                actor,
                self.yawBetween(
                    (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                    (actor + 80) + field::Actor_collisionCenter,
                ),
                self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit),
            );
            let mut choice2 = self.u32(actor + field::Actor_reactionFlags).wrapping_shr(4) & 7;
            'cases2: loop {
                match choice2 {
                    0 => {
                        break 'cases2;
                    }
                    2 => {
                        if (self.i16(data::difficulty) as i32) > 1 {
                            input = 256;
                        }
                        choice2 = 3;
                        continue 'cases2;
                    }
                    _ => {
                        if self.unsafeGround(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            30.0f32,
                        ) != 0
                        {
                            input = 0;
                            break 'cases2;
                        }
                        input = input | 16;
                        if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                            || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                        {
                            if ((!(self.facingClearOfWall(actor) != 0)
                                && !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0))
                                && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                                && (self.canAdvance(
                                    actor,
                                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                ) != 0)
                            {
                                input = input | 18;
                            }
                        } else {
                            self.put_i32(actor + field::Actor_obstacleTimer, 0);
                            if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1) & 1)
                                != 0)
                            {
                                if self.dropAhead(
                                    actor,
                                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                    20.0f32,
                                    100.0f32,
                                ) != 0
                                {
                                    input = 0;
                                }
                            } else if self.dropAhead(
                                actor,
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                20.0f32,
                                340.0f32,
                            ) != 0
                            {
                                input = 0;
                            }
                        }
                        break 'cases2;
                    }
                }
                break;
            }
        }
        if self.checkNewAlert(actor) != 0 {
            return input;
        }
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            self.turnTowardTarget(actor);
        } else {
            self.searchTargetPosition(actor, 1);
            input = 0;
        }
        input
    }
}
