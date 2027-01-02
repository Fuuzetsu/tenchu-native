use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetEnemyReaction(&self, actor: i32) -> u32 {
        self.put_u16(actor + field::Actor_reaction, 1);
        0
    }
    pub(crate) fn followReaction(&self, actor: i32) -> u32 {
        self.followTarget(actor)
    }
    pub(crate) fn targetOutOfReach(&self, actor: i32) -> i32 {
        let flags: u32 = self.getActorActionFlags(self.i32(actor + field::Actor_target)) as u32;
        if (self.f32(actor + field::Actor_targetDistance) > 500.0f32) || ((flags & 256) != 0) {
            return 1;
        }
        0
    }
    pub(crate) fn targetInAlarm(&self, actor: i32) -> i32 {
        if (((self.u16(self.i32(actor + field::Actor_target) + field::Actor_detectionState)
            as i32)
            & 20)
            != 0)
            || ((self.u16(actor + field::Actor_reaction) as i32) >= 8)
        {
            return 1;
        }
        0
    }
    pub(crate) fn waitReaction(&self, actor: i32) -> u32 {
        0
    }
    pub(crate) fn turnBack(&self, actor: i32) {
        self.chooseTurnDirection(actor, 3.1415927410125732f32);
        self.put_u16(actor + field::Actor_reactionStep, 50);
    }
    pub(crate) fn followTarget(&self, actor: i32) -> u32 {
        let locals = self.locals(112);
        let mut target: i32 = 0;
        let mut input: u32 = 0;
        let right = locals.at(0);
        let left = locals.at(16);
        let offset = locals.at(32);
        let opposite = locals.at(48);
        let mut goal: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut reverse: i32 = 0;
        let along = locals.at(64);
        let start = locals.at(80);
        let delta = locals.at(96);
        let mut origin: i32 = 0;
        input = 0;
        target = self.i32(actor + field::Actor_target);
        if self.targetInAlarm(actor) != 0 {
            return 0x100241;
        }
        if self.targetOutOfReach(actor) != 0 {
            return 0x100221;
        }
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    self.put_i16(actor + field::Actor_blockedFrames, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
                        self.put_i32(actor + field::Actor_reactionTimer, 60);
                        if !(self.facingClearOfWall(actor) != 0)
                            && (({
                                let place = actor + field::Actor_blockedFrames;
                                let prior_value = self.i16(place);
                                let changed = self.put_i16(place, prior_value.wrapping_add(1));
                                changed
                            } as i32)
                                > 20)
                        {
                            if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                                && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                                && (self.canAdvance(
                                    actor,
                                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                ) != 0)
                            {
                                input = input | 18;
                                break 'cases1;
                            }
                            if self.wallTurnAngles(
                                actor,
                                actor + field::Actor_wallYaw,
                                actor + field::Actor_retreatYaw,
                                target + field::Actor_position,
                            ) != 0
                            {
                                self.put_u16(actor + field::Actor_reactionStep, 40);
                                self.put_i16(actor + field::Actor_wallAttempts, 0);
                            } else {
                                self.turnBack(actor);
                            }
                            break 'cases1;
                        }
                    } else {
                        self.put_i16(actor + field::Actor_blockedFrames, 0);
                    }
                    if self.i32(actor + field::Actor_reactionTimer) < 0 {
                        yaw = self.wrapAngle(
                            1.5707963705062866f32
                                + self.f32((target + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_f32(offset + field::Vec4_x, 100.0f32 * self.angleSin(yaw));
                        self.put_f32(offset + field::Vec4_z, 100.0f32 * self.angleCos(yaw));
                        self.put_f32(
                            offset + field::Vec4_y,
                            self.put_f32(offset + field::Vec4_w, 0.0f32),
                        );
                        reverse = opposite;
                        self.scaleXYZ(reverse, -1.0f32, offset);
                        self.addVector(right, target + field::Actor_position, offset);
                        self.addVector(left, target + field::Actor_position, opposite);
                        if self
                            .distanceSquaredXZ((actor + 80) + field::Actor_collisionCenter, right)
                            < self.distanceSquaredXZ(
                                (actor + 80) + field::Actor_collisionCenter,
                                left,
                            )
                        {
                            goal = actor + field::Actor_alertPosition;
                            self.storeVector(goal, right);
                        } else {
                            goal = actor + field::Actor_alertPosition;
                            self.storeVector(goal, left);
                        }
                    } else {
                        goal = actor + field::Actor_alertPosition;
                        self.storeVector(goal, target + field::Actor_position);
                        self.put_i32(
                            actor + field::Actor_reactionTimer,
                            self.i32(actor + field::Actor_reactionTimer).wrapping_sub(1),
                        );
                    }
                    if (self.f32(actor + field::Actor_targetDistance) < 120.0f32)
                        || ((self.u32(actor + field::Actor_flags) & 0x1000000) != 0)
                    {
                        if !((self.u64(target + field::Actor_actionFlags) & 1) != 0) {
                            self.put_u16(actor + field::Actor_reactionStep, 10);
                        } else {
                            input = input | 16
                        }
                        break 'cases1;
                    }
                    self.turnTowardYaw(
                        actor,
                        self.yawBetween(
                            actor + field::Actor_alertPosition,
                            (actor + 80) + field::Actor_collisionCenter,
                        ),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    input = input | 16;
                    if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        60.0f32,
                    ) != 0
                    {
                        input = input & ((!16) as u32);
                        self.turnBack(actor);
                    }
                    break 'cases1;
                }
                5 => {
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || (self.unsafeGround(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            60.0f32,
                        ) != 0)
                    {
                        if {
                            let place = actor + field::Actor_reactionTimer;
                            let prior_value = self.i32(place);
                            let changed = self.put_i32(place, prior_value.wrapping_add(1));
                            changed
                        } > 30
                        {
                            self.put_u16(actor + field::Actor_reactionStep, 0);
                        }
                        break 'cases1;
                    }
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    if self.f32(actor + field::Actor_targetDistance) > 300.0f32 {
                        self.put_u16(actor + field::Actor_reactionStep, 0);
                        break 'cases1;
                    }
                    if (self.f32(actor + field::Actor_targetDistance) < 120.0f32)
                        || ((self.u32(actor + field::Actor_flags) & 0x1000000) != 0)
                    {
                        if !((self.u64(target + field::Actor_actionFlags) & 1) != 0) {
                            self.put_u16(actor + field::Actor_reactionStep, 10);
                        } else {
                            input = input | 0x100010
                        }
                        break 'cases1;
                    }
                    goal = actor + field::Actor_alertPosition;
                    self.storeVector(goal, target + field::Actor_position);
                    self.turnTowardYaw(
                        actor,
                        self.yawBetween(
                            actor + field::Actor_alertPosition,
                            (actor + 80) + field::Actor_collisionCenter,
                        ),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    input = input | 0x100010;
                    break 'cases1;
                }
                10 => {
                    self.put_i32(actor + field::Actor_reactionTimer, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if self.f32(actor + field::Actor_targetDistance) > 200.0f32 {
                        self.put_u16(actor + field::Actor_reactionStep, 5);
                        break 'cases1;
                    }
                    if ((self.u32(actor + field::Actor_flags) & 0x1000000) != 0)
                        || ((self.i16(data::roster + field::ActorRoster_alertLevel) as i32) > 7)
                    {
                        self.put_i32(actor + field::Actor_reactionTimer, 0);
                    }
                    break 'cases1;
                }
                40 => {
                    self.put_i32(
                        actor + field::Actor_obstacleTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            2
                        } else {
                            3
                        },
                    );
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_u16(actor + field::Actor_reactionStep, 41);
                    break 'cases1;
                }
                41 => {
                    if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        60.0f32,
                    ) != 0
                    {
                        self.turnBack(actor);
                        break 'cases1;
                    }
                    if ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0)
                    {
                        if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x) != 0.0f32)
                            || (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z)
                                != 0.0f32)
                        {
                            if ((self.i16(actor + field::Actor_wallAttempts) as i32) >= 2)
                                && ((self.nextRandom() & 1) != 0)
                            {
                                if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x)
                                    == 0.0f32)
                                    && (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z)
                                        == 0.0f32)
                                {
                                    self.chooseTurnDirection(actor, 1.5707963705062866f32);
                                } else {
                                    self.put_f32(
                                        actor + field::Actor_retreatYaw,
                                        self.bearing(
                                            -self.f32(
                                                (actor + field::Actor_wallNormal) + field::Vec4_x,
                                            ),
                                            -self.f32(
                                                (actor + field::Actor_wallNormal) + field::Vec4_z,
                                            ),
                                        ),
                                    );
                                    if self.wrapAngle(
                                        self.f32(actor + field::Actor_retreatYaw)
                                            - self.f32(
                                                (actor + field::Actor_rotation) + field::Vec4_y,
                                            ),
                                    ) < 0.0f32
                                    {
                                        self.put_f32(
                                            actor + field::Actor_retreatYaw,
                                            self.wrapAngle(
                                                self.f32(
                                                    (actor + field::Actor_rotation) + field::Vec4_y,
                                                ) - 1.5707963705062866f32,
                                            ),
                                        );
                                    } else {
                                        self.put_f32(
                                            actor + field::Actor_retreatYaw,
                                            self.wrapAngle(
                                                1.5707963705062866f32
                                                    + self.f32(
                                                        (actor + field::Actor_rotation)
                                                            + field::Vec4_y,
                                                    ),
                                            ),
                                        );
                                    }
                                }
                                self.put_u16(actor + field::Actor_reactionStep, 50);
                                break 'cases1;
                            }
                            self.put_f32(
                                along + field::Vec4_x,
                                -self.angleSin(self.f32(actor + field::Actor_retreatYaw)),
                            );
                            self.put_f32(
                                along + field::Vec4_z,
                                -self.angleCos(self.f32(actor + field::Actor_retreatYaw)),
                            );
                            self.put_f32(
                                along + field::Vec4_y,
                                self.put_f32(along + field::Vec4_w, 0.0f32),
                            );
                            if self.dotXYZ(actor + field::Actor_wallNormal, along) < -0.5f32 {
                                self.put_f32(
                                    actor + field::Actor_retreatYaw,
                                    self.wrapAngle(
                                        3.1415927410125732f32
                                            + self.f32(actor + field::Actor_retreatYaw),
                                    ),
                                );
                                self.put_u16(actor + field::Actor_reactionStep, 42);
                                self.put_i16(actor + field::Actor_retreatTurnTimer, 60);
                                self.put_i16(
                                    actor + field::Actor_wallAttempts,
                                    self.i16(actor + field::Actor_wallAttempts).wrapping_add(1),
                                );
                                break 'cases1;
                            }
                        }
                        if ({
                            let place = actor + field::Actor_retreatTurnTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            > 120
                        {
                            self.turnBack(actor);
                            break 'cases1;
                        }
                    } else {
                        self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    }
                    if {
                        let place = actor + field::Actor_obstacleTimer;
                        let prior_value = self.i32(place);
                        self.put_i32(place, prior_value.wrapping_sub(1));
                        prior_value
                    } > 0
                    {
                        self.turnTowardYaw(
                            actor,
                            self.f32(actor + field::Actor_retreatYaw),
                            self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                        );
                        input = input | 16;
                        break 'cases1;
                    } else {
                        origin = start;
                        self.storeVector(origin, actor + field::Actor_position);
                        {
                            let place = start + field::Vec4_y;
                            self.put_f32(place, self.f32(place) - 80.0f32);
                        };
                        self.put_f32(
                            delta + field::Vec4_x,
                            100.0f32 * self.angleSin(self.f32(actor + field::Actor_wallYaw)),
                        );
                        self.put_f32(
                            delta + field::Vec4_z,
                            100.0f32 * self.angleCos(self.f32(actor + field::Actor_wallYaw)),
                        );
                        self.put_f32(
                            delta + field::Vec4_y,
                            self.put_f32(delta + field::Vec4_w, 0.0f32),
                        );
                        self.subtractVector(
                            offset,
                            target + field::Actor_position,
                            actor + field::Actor_position,
                        );
                        if self.dotXYZ(delta, offset) <= 0.0f32 {
                            self.put_u16(actor + field::Actor_reactionStep, 0);
                            input = input | 16;
                            break 'cases1;
                        }
                        if !(self.clearSight(start, delta, 0x840000, 0) != 0) {
                            self.put_i32(
                                actor + field::Actor_obstacleTimer,
                                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    2
                                } else {
                                    3
                                },
                            );
                            self.put_u16(actor + field::Actor_reactionStep, 41);
                            input = input | 16;
                        } else {
                            self.turnTowardYaw(
                                actor,
                                self.f32(actor + field::Actor_wallYaw),
                                self.f32(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_turnLimit,
                                ),
                            );
                            input = input | 16;
                            self.put_u16(actor + field::Actor_reactionStep, 0);
                        }
                    }
                    break 'cases1;
                }
                42 => {
                    if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_u16(actor + field::Actor_reactionStep, 40);
                    }
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_retreatYaw),
                        0.6600000262260437f32
                            * self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                    );
                    break 'cases1;
                }
                50 => {
                    if ((self.f32(actor + field::Actor_retreatYaw)
                        - self.f32((actor + field::Actor_rotation) + field::Vec4_y))
                        as f32)
                        .abs()
                        <= (2.0f32 * 0.01745329238474369f32)
                    {
                        self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                        self.put_u16(actor + field::Actor_reactionStep, 0);
                    } else {
                        self.turnTowardYaw(
                            actor,
                            self.f32(actor + field::Actor_retreatYaw),
                            self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_turnLimit,
                            ),
                        );
                    }
                    if !(self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        60.0f32,
                    ) != 0)
                    {
                        input = input | 16;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        input
    }
}
