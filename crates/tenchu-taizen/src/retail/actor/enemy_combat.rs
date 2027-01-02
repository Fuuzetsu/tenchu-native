use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkAttackerTurn(&self, actor: i32) -> i32 {
        let mut flags: u32 = 0;
        if (!(self.reserveAttacker(actor) != 0)
            && ((self.u16(actor + field::Actor_reactionSubstep) as i32) != 40))
            && ((self.u16(actor + field::Actor_reactionSubstep) as i32) != 41)
        {
            self.signalTargetAlert(actor, 1);
            self.put_u16(actor + field::Actor_reaction, 13);
            self.playProfileSound(actor, 9);
            self.put_u16(actor + field::Actor_reactionStep, 1);
            self.put_u16(actor + field::Actor_reactionSubstep, 40);
            self.put_i32(actor + field::Actor_reactionTimer, 0);
            return 0;
        }
        if self.i32(actor + field::Actor_target) != 0 {
            flags = self.getActorActionFlags(self.i32(actor + field::Actor_target)) as u32;
            if ((flags & 0x8000) != 0) || ((flags & 32) != 0) {
                return 0;
            }
        }
        1
    }
    pub(crate) fn wallTurnAngles(
        &self,
        actor: i32,
        heading: i32,
        tangent: i32,
        target: i32,
    ) -> i32 {
        if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x) == 0.0f32)
            && (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) == 0.0f32)
        {
            return 0;
        }
        self.put_f32(
            heading,
            self.bearing(
                -self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                -self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
            ),
        );
        if self
            .wrapAngle(self.yawBetween(target, actor + field::Actor_position) - self.f32(heading))
            < 0.0f32
        {
            self.put_f32(
                tangent,
                self.wrapAngle(self.f32(heading) - 1.5707963705062866f32),
            );
        } else {
            self.put_f32(
                tangent,
                self.wrapAngle(1.5707963705062866f32 + self.f32(heading)),
            );
        }
        1
    }
    pub(crate) fn checkLowHealthRetreat(&self, actor: i32, input: i32) -> i32 {
        self.put_i32(input, 0);
        if !(((self.u16(data::sceneFlags) as i32) & 4) != 0) {
            if !(self.i8(actor + field::Actor_retreatState) != 0) {
                if self.f32(actor + field::Actor_health)
                    < (0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth))
                {
                    if self.randomBelow(100) < 20 {
                        if self.f32(self.i32(actor + field::Actor_target) + field::Actor_health)
                            > (0.4000000059604645f32
                                * self.f32(
                                    self.i32(actor + field::Actor_target) + field::Actor_maxHealth,
                                ))
                        {
                            self.put_i16(actor + field::Actor_retreatTimer, 0);
                            self.put_i8(actor + field::Actor_retreatState, 1);
                            self.put_i8(actor + field::Actor_retreatStep, 0);
                            return 1;
                        }
                    } else {
                        self.put_i8(actor + field::Actor_retreatState, -1);
                    }
                }
            } else if (self.i8(actor + field::Actor_retreatState) as i32) > 0 {
                if ({
                    let place = actor + field::Actor_retreatTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_add(1));
                    changed
                } as i32)
                    >= (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        250
                    } else {
                        300
                    })
                {
                    self.put_i8(actor + field::Actor_retreatState, -1);
                } else {
                    self.put_i32(input, self.retreatInput(actor, 0));
                    return 1;
                }
            }
        }
        0
    }
    pub(crate) fn trackAttackContact(&self, actor: i32) -> i32 {
        let mut result: u16 = 0;
        let mut choice1 = self.i8(actor + field::Actor_contactStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(actor + field::Actor_trackedContact, 0);
                    self.put_i8(
                        actor + field::Actor_contactStep,
                        self.i8(actor + field::Actor_contactStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.i32(actor + field::Actor_lastContact) != 0)
                        && (self.isCombatantId(
                            self.i16(self.i32(actor + field::Actor_lastContact) + field::Actor_id),
                        ) != 0)
                    {
                        self.put_i32(
                            actor + field::Actor_trackedContact,
                            self.i32(actor + field::Actor_lastContact),
                        );
                        self.put_i8(
                            actor + field::Actor_contactStep,
                            self.i8(actor + field::Actor_contactStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if self.i32(actor + field::Actor_trackedContact) != 0 {
                        result = ((result as i32) | 1) as u16;
                        if (self.u64(
                            self.i32(actor + field::Actor_trackedContact)
                                + field::Actor_actionFlags,
                        ) & 1024)
                            != 0
                        {
                            result = ((result as i32) | 2) as u16;
                        }
                        if (self.u64(
                            self.i32(actor + field::Actor_trackedContact)
                                + field::Actor_actionFlags,
                        ) & 0x100000)
                            != 0
                        {
                            result = ((result as i32) | 4) as u16;
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        result as i32
    }
    pub(crate) fn nearbyBehind(
        &self,
        actor: i32,
        other: i32,
        rangeSquared: f32,
        angle: f32,
    ) -> i32 {
        let mut yaw: f32 = 0.0f32;
        if !(other != 0) {
            return 0;
        }
        if self.distanceSquaredXYZ(other + field::Actor_position, actor + field::Actor_position)
            < rangeSquared
        {
            yaw = self.bearing(
                self.f32((actor + field::Actor_position) + field::Vec4_x)
                    - self.f32((other + field::Actor_position) + field::Vec4_x),
                self.f32((actor + field::Actor_position) + field::Vec4_z)
                    - self.f32((other + field::Actor_position) + field::Vec4_z),
            );
            yaw = self.wrapAngle(
                3.1415927410125732f32
                    + (yaw - self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            if (yaw as f32).abs() > 1.5707963705062866f32 {
                return 1;
            }
        }
        0
    }
    pub(crate) fn initEnemyCombat(&self, actor: i32) {
        if self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_fallbackItem) != 0
        {
            self.addItem(
                0x276b,
                actor + field::Actor_inventory,
                self.u16(
                    self.i32(actor + field::Actor_profile) + field::ActorProfile_fallbackQuantity,
                ) as i32,
            );
        }
        self.put_i8(
            actor + field::Actor_objectCount,
            self
                .i8(
                    self.i32(actor + field::Actor_profile)
                        + field::ActorProfile_initialObjectCount,
                ),
        );
    }
    pub(crate) fn checkNearbyPlayers(&self, actor: i32) {
        let mut player: i32 = 0;
        let mut slot: u32 = 0;
        'cycle1: while slot < self.u32(data::playerCount) {
            player = self.i32(data::players + (slot as i32) * 4);
            if (((player != 0) && ((self.u32(actor + field::Actor_flags) & 32) != 0))
                && !((self.u64(player + field::Actor_actionFlags) & 16) != 0))
                && (self.f32(
                    ((actor + field::Actor_awareness) + (slot as i32) * 16)
                        + field::PlayerAwareness_distance,
                ) < 200.0f32)
            {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!32) as u32));
                };
            }
            slot = slot.wrapping_add(1);
        }
    }
}
