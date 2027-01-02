use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn tryVolleyGrab(&self, actor: i32) -> i32 {
        let locals = self.locals(16);
        let delta = locals.at(0);
        let mut list: i32 = 0;
        let mut other: i32 = 0;
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        let mut out: i32 = 0;
        let mut origin: i32 = 0;
        self.defaultVector(delta);
        count = self.i16(data::actorCount) as i32;
        list = self.i32(data::actorList);
        i = 0;
        'cycle1: while i < count {
            other = self.i32(list + i * 4);
            if !(other != 0) || (self.f32(other + field::Actor_health) < 1.0f32) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.i16(other + field::Actor_id) as i32) >= 900)
                && ((self.i16(other + field::Actor_id) as i32) <= 901)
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
            if ((actor == other)
                || ((self.u64(other + field::Actor_actionFlags) & 0x5000001e224) != 0))
                || ((self.u32(other + field::Actor_flags) & 0x8000) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            out = delta;
            origin = actor + field::Actor_position;
            self.subtractXYZ(out, origin, other + field::Actor_position);
            if (((self.f32(delta + field::Vec4_y).abs() < 60.0f32)
                && (self.distanceSquaredXZ(
                    other + field::Actor_position,
                    actor + field::Actor_position,
                ) <= ((175 * 175) as f32)))
                && ((self.relativeBearing(
                    -self.f32(delta + field::Vec4_x),
                    -self.f32(delta + field::Vec4_z),
                    3.1415927410125732f32
                        + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                ) as f32)
                    .abs()
                    < 1.5707963705062866f32))
                && !(self.stealthPathBlocked(actor, other, 0) != 0)
            {
                self.put_i32(other + field::Actor_victim, other);
                self.put_i32(other + field::Actor_attacker, actor);
                self.put_i32(actor + field::Actor_victim, other);
                self.put_i32(actor + field::Actor_attacker, actor);
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 512);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x200100);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 24);
                };
                self.setActorAction(actor, 104);
                {
                    let place = other + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_i32(
                    other + field::Actor_partnerMotions,
                    self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_motions),
                );
                {
                    let place = other + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & !0x80000000);
                };
                {
                    let place = other + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!1024) as u32));
                };
                self.put_f32(
                    (other + field::Actor_model) + field::ActorModel_lookYaw,
                    0.0f32,
                );
                self.put_f32(
                    (other + field::Actor_model) + field::ActorModel_lookPitch,
                    0.0f32,
                );
                self.put_u16(other + field::Actor_reaction, 1);
                self.put_u16(other + field::Actor_reactionStep, 0);
                self.put_u16(other + field::Actor_reactionSubstep, 0);
                {
                    let place = other + field::Actor_reactionFlags;
                    self.put_u32(place, self.u32(place) | 1024);
                };
                self.setActorMode(other, 6);
                {
                    let place = other + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 0x40000000000);
                };
                self.clearAilments(other);
                self.put_i32(
                    other + field::Actor_updateAction,
                    self.i32(
                        self.i32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_actions,
                        ) + 420,
                    ),
                );
                self.put_i32(other + field::Actor_action, 105);
                self.put_i16(other + field::Actor_actionStep, 0);
                self.put_i16(other + field::Actor_actionSubstep, 0);
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn tryEnemyStealthKill(&self, actor: i32) -> i32 {
        let mut player: i32 = 0;
        let mut result: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if (player != 0)
                && ({
                    result = self.ambushPlayer(actor, player);
                    result
                } != 0)
            {
                return result;
            }
            i = i.wrapping_add(1);
        }
        result
    }
    pub(crate) fn ambushPlayer(&self, enemy: i32, player: i32) -> i32 {
        let locals = self.locals(16);
        let delta = locals.at(0);
        let mut out: i32 = 0;
        let mut origin: i32 = 0;
        self.defaultVector(delta);
        if !(player != 0) {
            return 0;
        }
        if (self.i16(data::roster + field::ActorRoster_alertDelay) as i32) <= 0 {
            return 0;
        }
        if (self.i8(self.i32(enemy + field::Actor_profile) + field::ActorProfile_stealthDifficulty)
            as i32)
            < (self.i16(data::difficulty) as i32)
        {
            return 0;
        }
        if (self.u64(player + field::Actor_actionFlags) & 0xa00de3a4) != 0 {
            return 0;
        }
        if self.actorMovementMode(player) != 0 {
            return 0;
        }
        out = delta;
        origin = player + field::Actor_position;
        self.subtractXYZ(out, origin, enemy + field::Actor_position);
        if ((((self.f32(delta + field::Vec4_y).abs() < 10.0f32)
            && (self.distanceSquaredXZ(
                enemy + field::Actor_position,
                player + field::Actor_position,
            ) <= ((175 * 175) as f32)))
            && ((self.relativeBearing(
                -self.f32(delta + field::Vec4_x),
                -self.f32(delta + field::Vec4_z),
                3.1415927410125732f32 + self.f32((enemy + field::Actor_rotation) + field::Vec4_y),
            ) as f32)
                .abs()
                > 1.5707963705062866f32))
            && ((self.relativeBearing(
                self.f32(delta + field::Vec4_x),
                self.f32(delta + field::Vec4_z),
                3.1415927410125732f32 + self.f32((player + field::Actor_rotation) + field::Vec4_y),
            ) as f32)
                .abs()
                < 1.5707963705062866f32))
            && !(self.stealthPathBlocked(enemy, player, 0) != 0)
        {
            self.put_i32(enemy + field::Actor_attacker, enemy);
            self.put_i32(enemy + field::Actor_victim, player);
            {
                let place = enemy + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) | 512);
            };
            {
                let place = enemy + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !0x200100);
            };
            {
                let place = enemy + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 24);
            };
            {
                let place = enemy + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!1024) as u32));
            };
            self.put_f32(
                (enemy + field::Actor_model) + field::ActorModel_lookYaw,
                0.0f32,
            );
            self.put_f32(
                (enemy + field::Actor_model) + field::ActorModel_lookPitch,
                0.0f32,
            );
            {
                let place = enemy + field::Actor_flags;
                self.put_u32(place, self.u32(place) & !0x80000000);
            };
            self.setActorAction(enemy, 77);
            self.setActorMode(enemy, 6);
            {
                let place = enemy + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x38040);
            };
            self.put_i8(enemy + field::Actor_combatState, 0);
            self.signalPlayerAlert(enemy, 1);
            self.put_u16(enemy + field::Actor_reaction, 17);
            self.put_i16(enemy + field::Actor_killFrame, 0);
            self.put_i32(player + field::Actor_attacker, enemy);
            self.put_i32(player + field::Actor_victim, player);
            {
                let place = player + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) | 0x4000);
            };
            {
                let place = player + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 24);
            };
            {
                let place = player + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !0x200000);
            };
            self.put_i32(
                player + field::Actor_partnerMotions,
                self.i32(self.i32(enemy + field::Actor_profile) + field::ActorProfile_motions),
            );
            self.put_i32(
                player + field::Actor_updateAction,
                self.i32(
                    self.i32(self.i32(enemy + field::Actor_profile) + field::ActorProfile_actions)
                        + 312,
                ),
            );
            self.put_i32(player + field::Actor_action, 78);
            self.put_i16(player + field::Actor_actionStep, 0);
            self.put_i16(player + field::Actor_actionSubstep, 0);
            {
                let place = player + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 64);
            };
            self.put_i16(player + field::Actor_killFrame, 0);
            self.put_i8(player + field::Actor_combatState, 0);
            self.linkActors(
                self.i32(enemy + field::Actor_attacker),
                self.i32(enemy + field::Actor_victim),
            );
            return 1;
        }
        0
    }
}
