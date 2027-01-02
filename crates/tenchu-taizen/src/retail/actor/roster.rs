use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn reserveAttacker(&self, mut actor: i32) -> i32 {
        if self.practice.independent {
            return 1;
        }
        let mut i: i32 = 0;
        let mut current: i32 = 0;
        let mut accepted: i32 = 0;
        if self.u8(actor + field::Actor_faction) != 0 {
            return 1;
        }
        i = 0;
        'cycle1: loop {
            if (self.i32((data::roster + field::ActorRoster_attackers) + i * 4) != 0)
                && ((self.u16(actor + field::Actor_instanceId) as i32)
                    == (self.u16(
                        self.i32((data::roster + field::ActorRoster_attackers) + i * 4)
                            + field::Actor_instanceId,
                    ) as i32))
            {
                return 1;
            }
            if !({
                let prior_value = i;
                i = prior_value.wrapping_add(1);
                i
            } < 6)
            {
                break 'cycle1;
            }
        }
        i = 0;
        'cycle2: loop {
            current = self.i32((data::roster + field::ActorRoster_attackers) + i * 4);
            if current != 0 {
                if ((self.f32(current + field::Actor_health) < 1.0f32)
                    || ((self.u32(current + field::Actor_flags) & 0x4000) != 0))
                    || (self.f32(current + field::Actor_targetDistance) < 0.0f32)
                {
                    self.put_f32(current + field::Actor_targetDistance, 10000000.0f32);
                }
                if self.f32(current + field::Actor_targetDistance)
                    > self.f32(actor + field::Actor_targetDistance)
                {
                    self.put_i32((data::roster + field::ActorRoster_attackers) + i * 4, actor);
                    accepted = 1;
                    actor = current;
                }
            } else {
                self.put_i32((data::roster + field::ActorRoster_attackers) + i * 4, actor);
                return 1;
            }
            if !({
                let prior_value = i;
                i = prior_value.wrapping_add(1);
                i
            } < 6)
            {
                break 'cycle2;
            }
        }
        accepted
    }
    pub(crate) fn releaseAttacker(&self, actor: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 6 {
            if self.i32((data::roster + field::ActorRoster_attackers) + i * 4) == actor {
                self.put_i32((data::roster + field::ActorRoster_attackers) + i * 4, 0);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn hearNoise(&self, actor: i32, position: i32) -> i32 {
        let mut i: i32 = 0;
        let state: i32 = data::roster;
        if !(self.i8((data::roster + field::ActorRoster_ignoreNoise)
            + (self.u16(actor + field::Actor_team) as i32) * 1)
            != 0)
        {
            i = 0;
            'cycle1: while i < 4 {
                if (self.i16((state + field::ActorRoster_noiseTypes) + i * 2) != 0)
                    && (self.f32((state + field::ActorRoster_noiseRanges) + i * 4)
                        >= self.distanceSquaredXZ(
                            (state + field::ActorRoster_noisePositions) + i * 16,
                            actor + field::Actor_position,
                        ))
                {
                    self.storeVector(
                        position,
                        (state + field::ActorRoster_noisePositions) + i * 16,
                    );
                    return self.i16((state + field::ActorRoster_noiseTypes) + i * 2) as i32;
                }
                i = i.wrapping_add(1);
            }
        }
        0
    }
    pub(crate) fn emitNoise(&self, position: i32, rangeSquared: f32, type_: i16, levels: i32) {
        let state: i32 = data::roster;
        if (levels & (1 as i32).wrapping_shl((self.i16(data::difficulty) as i32) as u32)) != 0 {
            self.put_i16(
                (state + field::ActorRoster_noiseTypes)
                    + (self.i8(state + field::ActorRoster_nextNoise) as i32) * 2,
                type_,
            );
            self.put_i16(
                (state + field::ActorRoster_noiseTimers)
                    + (self.i8(state + field::ActorRoster_nextNoise) as i32) * 2,
                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    1
                } else {
                    2
                }) as i16,
            );
            self.put_f32(
                (state + field::ActorRoster_noiseRanges)
                    + (self.i8(state + field::ActorRoster_nextNoise) as i32) * 4,
                rangeSquared,
            );
            self.storeVector(
                (state + field::ActorRoster_noisePositions)
                    + (self.i8(state + field::ActorRoster_nextNoise) as i32) * 16,
                position,
            );
            if ({
                let place = state + field::ActorRoster_nextNoise;
                let prior_value = self.i8(place);
                let changed = self.put_i8(place, prior_value.wrapping_add(1));
                changed
            } as i32)
                >= 4
            {
                self.put_i8(state + field::ActorRoster_nextNoise, 0);
            }
        }
    }
    pub(crate) fn attackerDelay(&self, actor: i32) -> i32 {
        let mut actor2: i32 = 0;
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 6 {
            if !({
                actor2 = self.i32((data::roster + field::ActorRoster_attackers) + i * 4);
                actor2
            } != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.f32(actor2 + field::Actor_health) < 1.0f32)
                || ((self.u32(actor2 + field::Actor_flags) & 0x4000) != 0))
                || (self.f32(actor2 + field::Actor_targetDistance) < 0.0f32)
            {
                self.put_i32((data::roster + field::ActorRoster_attackers) + i * 4, 0);
            } else {
                count = count.wrapping_add(1)
            }
            i = i.wrapping_add(1);
        }
        (count - 1)
            * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                8
            } else {
                10
            })
    }
    pub(crate) fn enemyScriptCue(&self, state: i32, actor: i32, parameter: i32) {}
    pub(crate) fn forgetSeenActor(&self, id: i32) {
        let mask: u32 = !(1 as u32).wrapping_shl((id & 31) as u32);
        let mut i: u32 = 0;
        'cycle1: while i < 64 {
            if self.i32((data::roster + field::ActorRoster_actors) + (i as i32) * 4) != 0 {
                {
                    let place = self
                        .i32((data::roster + field::ActorRoster_actors) + (i as i32) * 4)
                        + field::Actor_seenActors;
                    self.put_u32(place, self.u32(place) & mask);
                };
            }
            i = i.wrapping_add(1);
        }
    }
}
