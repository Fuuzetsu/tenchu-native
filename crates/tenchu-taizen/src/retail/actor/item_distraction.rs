use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn stopApproach(&self, actor: i32) {
        self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
        self.put_i16(
            actor + field::Actor_searchTimer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                12
            } else {
                15
            }) as i16,
        );
        self.put_u16(actor + field::Actor_reaction, 1);
        self.put_u16(actor + field::Actor_reactionStep, 0);
        self.put_u16(actor + field::Actor_reactionSubstep, 0);
        self.put_i32(actor + field::Actor_reactionTimer, 0);
    }
    pub(crate) fn startApproach(&self, actor: i32) {
        self.put_i16(actor + field::Actor_chargeStep, 0);
        self.put_i32(
            actor + field::Actor_reactionTimer,
            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                (((self.randomBelow(300) + 300) / 2) * 50) / 60
            } else {
                (self.randomBelow(300) + 300) / 2
            },
        );
        self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
    }
    pub(crate) fn approachVisibleItem(&self, actor: i32) -> u32 {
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
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.startApproach(actor);
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !((self
                        .u32(data::gameFrame)
                        .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
                        & 7)
                        != 0)
                        && !(self.findVisibleItem(actor + field::Actor_alertPosition, actor) != 0)
                    {
                        self.stopApproach(actor);
                        return input;
                    }
                    input = self.approachAlertPosition(actor, 1600.0f32, 0, result);
                    match self.i32(result) {
                        1 => {
                            self.stopApproach(actor);
                            return input;
                        }
                        2 => {
                            self.put_i8(actor + field::Actor_ignoreItems, 1);
                            self.stopApproach(actor);
                            return input;
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.checkNewAlert(actor);
        input
    }
    pub(crate) fn reactToItemTimer(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if (self.i32(actor + field::Actor_motion) != 141)
            && (self.i32(actor + field::Actor_motion) != 142)
        {
            input = 0x2000000;
            return input;
        }
        if (self.u16(actor + field::Actor_detectionState) as i32) == 17 {
            self.endInvestigation(actor, 1);
            return input;
        }
        if (self.u32(actor + field::Actor_flags) & 0x1000000) != 0 {
            self.investigatePlayers(actor, 1);
            return input;
        }
        if self.itemTimer() != 0 {
            return input;
        }
        self.put_u16(actor + field::Actor_reaction, 1);
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        self.put_u16(actor + field::Actor_reactionStep, 0);
        self.put_u16(actor + field::Actor_reactionSubstep, 0);
        self.put_i32(actor + field::Actor_reactionTimer, 0);
        input
    }
    pub(crate) fn investigateTrackedItem(&self, actor: i32) -> u32 {
        let locals = self.locals(16);
        let mut input: u32 = 0;
        let point = locals.at(0);
        if {
            input = self.suppressedAlertMask(actor) as u32;
            input
        } != 0
        {
            return input;
        }
        match self.u16(actor + field::Actor_reactionStep) as i32 {
            0 => {
                self.startApproach(actor);
                self.put_u16(
                    actor + field::Actor_reactionStep,
                    self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                );
            }
            1 => {
                if (self.u32(actor + field::Actor_flags) & 256) != 0 {
                    if self.distanceSquaredXZ(
                        (actor + 80) + field::Actor_collisionCenter,
                        actor + field::Actor_alertPosition,
                    ) < ((100 * 100) as f32)
                    {
                        self.put_u16(
                            actor + field::Actor_reactionStep,
                            self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                        );
                    } else {
                        input = 16;
                        self.turnTowardYaw(
                            actor,
                            self.yawBetween(
                                actor + field::Actor_alertPosition,
                                (actor + 80) + field::Actor_collisionCenter,
                            ),
                            self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                        );
                    }
                } else {
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!256) as u32));
                };
                self.defaultVector(point);
                if self.nearestTrackedItem(point, actor) != 0 {
                    self.put_u16(actor + field::Actor_reactionStep, 3);
                } else {
                    self.put_u16(actor + field::Actor_reaction, 1);
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                }
            }
            3 => {
                if !(((self.i32(actor + field::Actor_motion) as u32) >= 150)
                    && ((self.i32(actor + field::Actor_motion) as u32) < 153))
                    && !(((self.i32(actor + field::Actor_motion) as u32) >= 148)
                        && ((self.i32(actor + field::Actor_motion) as u32) <= 149))
                {
                    input = (if self.isCivilianId(self.i16(actor + field::Actor_id)) != 0 {
                        0x1000000
                    } else {
                        0x800000
                    }) as u32;
                    return input;
                }
                self.put_i16(
                    actor + field::Actor_chargeStep,
                    ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        50
                    } else {
                        60
                    }) * 20) as i16,
                );
                self.put_u16(
                    actor + field::Actor_reactionStep,
                    self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                );
            }
            4 => {
                if ({
                    let place = actor + field::Actor_chargeStep;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0
                {
                    if (((self.i32(actor + field::Actor_motion) as u32) >= 150)
                        && ((self.i32(actor + field::Actor_motion) as u32) < 153))
                        || (self.i32(actor + field::Actor_motion) == 148)
                    {
                        input = 0x1800000;
                        return input;
                    }
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                }
            }
            5 => {
                if !((self.u32(actor + field::Actor_flags) & 0x30000) != 0) {
                    self.put_u16(actor + field::Actor_reaction, 1);
                    {
                        let place = actor + field::Actor_reactionFlags;
                        self.put_u32(place, self.u32(place) | 1024);
                    };
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    input = 0x80000000;
                }
            }
            _ => {}
        }
        self.checkNewAlert(actor);
        input
    }
}
