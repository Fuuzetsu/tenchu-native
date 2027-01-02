use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn finishEnemySearch(&self, actor: i32, sound: i32) -> i32 {
        let locals = self.locals(16);
        let point = locals.at(0);
        self.defaultVector(point);
        if self.skipEnemyReaction(actor) != 0 {
            return 1;
        }
        if (self.u32(actor + field::Actor_flags) & 0x81000000) != 0 {
            if self.reserveAttacker(actor) != 0 {
                self.playProfileSound(actor, 10);
                self.signalPlayerAlert(actor, 1);
                self.put_u16(actor + field::Actor_reaction, 17);
                self.put_u16(actor + field::Actor_reactionStep, 0);
                self.put_u16(actor + field::Actor_reactionSubstep, 0);
                self.put_i32(actor + field::Actor_reactionTimer, 0);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x80000000);
                };
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!256) as u32));
                };
                {
                    let place = actor + field::Actor_reactionFlags;
                    self.put_u32(place, self.u32(place) | 1024);
                };
                return 1;
            }
            self.turnTowardTarget(actor);
            return 0;
        }
        if !((self
            .u32(data::gameFrame)
            .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
            & 15)
            != 0)
            && (((self.u16(actor + field::Actor_reactionSubstep) as i32) < 50)
                || ((self.u16(actor + field::Actor_reactionSubstep) as i32) >= 150))
        {
            if self.investigateActor(actor, 1) != 0 {
                return 1;
            }
        }
        if (((self.u16(actor + field::Actor_reactionSubstep) as i32) < 50)
            || ((self.u16(actor + field::Actor_reactionSubstep) as i32) >= 150))
            && (self.hearNoise(actor, point) != 0)
        {
            if ((self.u16(actor + field::Actor_reaction) as i32) != 8)
                || !(self.i16(actor + field::Actor_investigateDelay) != 0)
            {
                self.investigatePosition(actor, point, 1);
            }
            return 1;
        }
        if !(self.i32(actor + field::Actor_detectionTimer) != 0) {
            if ((self.u16(data::roster + field::ActorRoster_controlFlags) as i32) & 2) != 0 {
                self.playProfileSound(actor, 5);
            } else {
                self.playProfileSound(actor, sound);
            }
            self.put_u16(actor + field::Actor_reaction, 1);
            self.put_u16(actor + field::Actor_reactionStep, 0);
            self.put_u16(actor + field::Actor_reactionSubstep, 0);
            self.put_i32(actor + field::Actor_reactionTimer, 0);
            {
                let place = actor + field::Actor_routeFlags;
                self.put_u32(place, self.u32(place) & !0x80000000);
            };
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!0x80100) as u32));
            };
            {
                let place = actor + field::Actor_reactionFlags;
                self.put_u32(place, self.u32(place) | 1024);
            };
            return 1;
        }
        0
    }
    pub(crate) fn checkNewAlert(&self, actor: i32) -> i32 {
        let locals = self.locals(16);
        let point = locals.at(0);
        self.defaultVector(point);
        if self.skipEnemyReaction(actor) != 0 {
            return 1;
        }
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            match self.u16(actor + field::Actor_reaction) as i32 {
                3 | 4 | 7 | 0 | 17 => {}
                1 | 2 | 5 | 6 => {
                    if self.beginEnemySearch(actor, 1) != 0 {
                        return 1;
                    }
                }
                _ => {
                    self.turnTowardTarget(actor);
                    self.signalPlayerAlert(actor, 1);
                    self.put_u16(actor + field::Actor_reaction, 17);
                    {
                        let place = actor + field::Actor_reactionFlags;
                        self.put_u32(place, self.u32(place) | 1024);
                    };
                    self.put_u16(actor + field::Actor_reactionStep, 0);
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    return 1;
                }
            }
        }
        if !((self
            .u32(data::gameFrame)
            .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
            & 15)
            != 0)
            && (self.investigateActor(actor, 1) != 0)
        {
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !64) as u16);
            };
            return 1;
        }
        match self.hearNoise(actor, point) {
            1 => {
                if (self.u16(actor + field::Actor_reaction) as i32) < 7 {
                    if ((self.u16(actor + field::Actor_reaction) as i32) != 5)
                        || !(self.i16(actor + field::Actor_investigateDelay) != 0)
                    {
                        self.searchPosition(actor, point, 1);
                        {
                            let place = data::roster + field::ActorRoster_controlFlags;
                            self.put_u16(place, ((self.u16(place) as i32) & !64) as u16);
                        };
                    }
                    return 1;
                }
            }
            2 => {
                self.investigatePosition(actor, point, 1);
                {
                    let place = data::roster + field::ActorRoster_controlFlags;
                    self.put_u16(place, ((self.u16(place) as i32) & !64) as u16);
                };
                return 1;
            }
            _ => {}
        }
        if (self.u16(actor + field::Actor_detectionState) as i32) == 17 {
            self.endInvestigation(actor, 1);
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !64) as u16);
            };
            return 1;
        }
        if (self.u32(actor + field::Actor_flags) & 0x1000000) != 0 {
            self.investigatePlayers(actor, 1);
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !64) as u16);
            };
            return 1;
        }
        0
    }
    pub(crate) fn checkItemDistraction(&self, actor: i32) -> i32 {
        if ((self.u16(actor + field::Actor_reaction) as i32) < 5)
            && (self.nearestTrackedItem(actor + field::Actor_alertPosition, actor) != 0)
        {
            self.put_u16(actor + field::Actor_reaction, 3);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
            self.put_u16(actor + field::Actor_reactionStep, 0);
            self.put_u16(actor + field::Actor_reactionSubstep, 0);
            self.put_i32(actor + field::Actor_reactionTimer, 0);
            return 1;
        }
        if !((self
            .u32(data::gameFrame)
            .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
            & 15)
            != 0)
            && (self.findVisibleItem(actor + field::Actor_alertPosition, actor) != 0)
        {
            self.put_u16(actor + field::Actor_reaction, 2);
            self.put_u16(actor + field::Actor_reactionStep, 0);
            self.put_u16(actor + field::Actor_reactionSubstep, 0);
            self.put_i32(actor + field::Actor_reactionTimer, 0);
            return 1;
        }
        if (self.itemTimer() != 0) && !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0) {
            self.put_u16(actor + field::Actor_reaction, 4);
            self.put_u16(actor + field::Actor_reactionStep, 0);
            self.put_u16(actor + field::Actor_reactionSubstep, 0);
            self.put_i32(actor + field::Actor_reactionTimer, 0);
            return 1;
        }
        0
    }
    pub(crate) fn alertWhilePatrolling(&self, actor: i32) {
        self.turnTowardTarget(actor);
        self.signalPlayerAlert(actor, 1);
        self.put_u16(actor + field::Actor_reaction, 17);
        {
            let place = actor + field::Actor_reactionFlags;
            self.put_u32(place, self.u32(place) | 1024);
        };
        self.put_u16(actor + field::Actor_reactionStep, 0);
        self.put_i32(actor + field::Actor_reactionTimer, 0);
    }
    pub(crate) fn checkPatrolAlert(&self, actor: i32) -> i32 {
        let locals = self.locals(16);
        let point = locals.at(0);
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            self.alertWhilePatrolling(actor);
            return 1;
        }
        if (self.u32(actor + field::Actor_flags) & 0x1000000) != 0 {
            self.alertWhilePatrolling(actor);
            return 1;
        }
        if (self.u16(actor + field::Actor_detectionState) as i32) > 7 {
            self.investigatePlayers(actor, 1);
            return 1;
        }
        if (self.u16(actor + field::Actor_detectionState) as i32) == 17 {
            self.endInvestigation(actor, 1);
            return 1;
        }
        if !((self
            .u32(data::gameFrame)
            .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
            & 31)
            != 0)
            && (self.investigateActor(actor, 1) != 0)
        {
            return 1;
        }
        match self.hearNoise(actor, point) {
            1 => {
                if (self.u16(actor + field::Actor_reaction) as i32) < 7 {
                    if ((self.u16(actor + field::Actor_reaction) as i32) != 5)
                        || !(self.i16(actor + field::Actor_investigateDelay) != 0)
                    {
                        self.searchPosition(actor, point, 1);
                    }
                    return 1;
                }
            }
            2 => {
                self.investigatePosition(actor, point, 1);
                return 1;
            }
            _ => {}
        }
        0
    }
}
