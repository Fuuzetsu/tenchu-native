use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn nearestPatrolStep(&self, actor: i32) -> i32 {
        let locals = self.locals(16);
        let mut nearest: f32 = 0.0f32;
        let mut step: i32 = 0;
        let mut i: i32 = 0;
        let mut best: i32 = 0;
        let point = locals.at(0);
        let mut distance: f32 = 0.0f32;
        nearest = 3.402820018375656e+38f32;
        best = 0;
        self.defaultVector(point);
        i = 0;
        'cycle1: loop {
            step = self.i32(
                (self.i32(actor + field::Actor_route) + field::PatrolRoute_steps)
                    + (self.u16(actor + field::Actor_routeIndex) as i32) * 4,
            ) + i * 20;
            if (self.u32(step + field::PatrolStep_flags) & 1) != 0 {
                self.put_f32(
                    point + field::Vec4_x,
                    10.0f32 * ((self.i16(step + field::PatrolStep_x) as i32) as f32),
                );
                self.put_f32(
                    point + field::Vec4_z,
                    10.0f32 * ((self.i16(step + field::PatrolStep_z) as i32) as f32),
                );
                self.put_f32(point + field::Vec4_y, 0.0f32);
                self.put_f32(point + field::Vec4_w, 1.0f32);
                distance =
                    self.distanceSquaredXZ(point, (actor + 80) + field::Actor_collisionCenter);
                if nearest > distance {
                    nearest = distance;
                    best = i;
                }
            }
            i = i.wrapping_add(1);
            if !(!((self.u32(step + field::PatrolStep_flags) & 2) != 0)) {
                break 'cycle1;
            }
        }
        best
    }
    pub(crate) fn startPatrolTurn(&self, actor: i32, step: i32, right: i32) {
        if right != 0 {
            self.put_f32(
                actor + field::Actor_routeYaw,
                self.wrapAngle(
                    1.5707963705062866f32
                        + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                ),
            );
            {
                let place = actor + field::Actor_routeFlags;
                self.put_u32(place, self.u32(place) | 1);
            };
        } else {
            self.put_f32(
                actor + field::Actor_routeYaw,
                self.wrapAngle(
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                        - 1.5707963705062866f32,
                ),
            );
            {
                let place = actor + field::Actor_routeFlags;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
        }
        self.put_i16(
            actor + field::Actor_behaviorTimer,
            self.i16(step + field::PatrolStep_duration),
        );
    }
    pub(crate) fn startPatrolStep(&self, actor: i32) {
        let mut step: i32 = 0;
        let mut roll: i32 = 0;
        let mut height: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        if (self.u32(actor + field::Actor_reactionFlags) & 1024) != 0 {
            self.put_u16(
                actor + field::Actor_routeStep,
                self.nearestPatrolStep(actor) as u16,
            );
            {
                let place = actor + field::Actor_reactionFlags;
                self.put_u32(place, self.u32(place) & ((!1024) as u32));
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !0x80000000000);
            };
        }
        step = self.i32(
            (self.i32(actor + field::Actor_route) + field::PatrolRoute_steps)
                + (self.u16(actor + field::Actor_routeIndex) as i32) * 4,
        ) + (self.u16(actor + field::Actor_routeStep) as i32) * 20;
        self.put_u16(
            actor + field::Actor_behavior,
            self.u16(step + field::PatrolStep_command),
        );
        roll = self.randomBelow(100);
        let mut choice1 = self.u16(step + field::PatrolStep_command) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    break 'cases1;
                }
                1 | 2 | 6 | 7 => {
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.i16(step + field::PatrolStep_duration),
                    );
                    break 'cases1;
                }
                14 => {
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.randomBelow(120) as i16,
                    );
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    self.put_i16(actor + field::Actor_actionStep, 0);
                    break 'cases1;
                }
                3 => {
                    self.startPatrolTurn(actor, step, 1);
                    break 'cases1;
                }
                4 => {
                    self.startPatrolTurn(actor, step, 0);
                    break 'cases1;
                }
                5 => {
                    self.put_i32(actor + field::Actor_obstacleTimer, 0);
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    self.put_f32(
                        (actor + field::Actor_alertPosition) + field::Vec4_x,
                        10.0f32 * ((self.i16(step + field::PatrolStep_x) as i32) as f32),
                    );
                    self.put_f32(
                        (actor + field::Actor_alertPosition) + field::Vec4_z,
                        10.0f32 * ((self.i16(step + field::PatrolStep_z) as i32) as f32),
                    );
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.i16(step + field::PatrolStep_duration),
                    );
                    self.put_i16(actor + field::Actor_routeObstacle, 0);
                    break 'cases1;
                }
                8 => {
                    yaw = self.wrapAngle(
                        0.01745329238474369f32
                            * ((self.u16(step + field::PatrolStep_argument) as i32) as f32),
                    );
                    self.put_f32(actor + field::Actor_routeYaw, yaw);
                    if (self.i16(step + field::PatrolStep_option) as i32) == 0 {
                        if (self.turnInputForYaw(actor, yaw) & 32) != 0 {
                            {
                                let place = actor + field::Actor_routeFlags;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                        } else {
                            {
                                let place = actor + field::Actor_routeFlags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                    } else if ((self.i16(step + field::PatrolStep_option) as i32) & 1) != 0 {
                        {
                            let place = actor + field::Actor_routeFlags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                    } else {
                        {
                            let place = actor + field::Actor_routeFlags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                    }
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.i16(step + field::PatrolStep_duration),
                    );
                    break 'cases1;
                }
                9 => {
                    if roll < 40 {
                        self.startPatrolTurn(actor, step, 1);
                        self.put_u16(actor + field::Actor_behavior, 3);
                    } else if roll < 80 {
                        self.startPatrolTurn(actor, step, 0);
                        self.put_u16(actor + field::Actor_behavior, 4);
                    } else if roll < 95 {
                        self.put_i16(
                            actor + field::Actor_behaviorTimer,
                            self.i16(step + field::PatrolStep_duration),
                        );
                        self.put_u16(actor + field::Actor_behavior, 6);
                    } else {
                        self.put_i16(
                            actor + field::Actor_behaviorTimer,
                            self.i16(step + field::PatrolStep_duration),
                        );
                        self.put_u16(actor + field::Actor_behavior, 7);
                    }
                    break 'cases1;
                }
                10 => {
                    if roll < 50 {
                        self.startPatrolTurn(actor, step, 1);
                        self.put_u16(actor + field::Actor_behavior, 3);
                    } else {
                        self.startPatrolTurn(actor, step, 0);
                        self.put_u16(actor + field::Actor_behavior, 4);
                    }
                    break 'cases1;
                }
                12 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                13 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                15 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                16 => {
                    self.put_u32(
                        data::roster + field::ActorRoster_patrolSignals,
                        (1 as i32).wrapping_shl(
                            (self.u16(step + field::PatrolStep_argument) as i32) as u32,
                        ) as u32,
                    );
                    self.put_u16(
                        actor + field::Actor_routeStep,
                        self.u16(actor + field::Actor_routeStep).wrapping_add(1),
                    );
                    self.startPatrolStep(actor);
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                17 => {
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.i16(step + field::PatrolStep_duration),
                    );
                    break 'cases1;
                }
                18 => {
                    self.put_u16(
                        actor + field::Actor_routeIndex,
                        self.u16(step + field::PatrolStep_argument),
                    );
                    self.put_u16(
                        actor + field::Actor_routeStep,
                        self.i16(step + field::PatrolStep_option) as u16,
                    );
                    {
                        let place = actor + field::Actor_reactionFlags;
                        self.put_u32(place, self.u32(place) & ((!512) as u32));
                    };
                    self.startPatrolStep(actor);
                    break 'cases1;
                }
                19 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                20 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                21 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                22 => {
                    self.put_i16(actor + field::Actor_behaviorTimer, 0);
                    break 'cases1;
                }
                23 => {
                    self.put_i16(
                        actor + field::Actor_behaviorTimer,
                        self.i16(step + field::PatrolStep_duration),
                    );
                    self.put_i16(actor + field::Actor_chargeStep, 0);
                    break 'cases1;
                }
                24 => {
                    break 'cases1;
                }
                38 => {
                    self.put_u16(
                        actor + field::Actor_routeStep,
                        self.u16(step + field::PatrolStep_argument),
                    );
                    self.startPatrolStep(actor);
                    break 'cases1;
                }
                39 => {
                    if !(self.u16(step + field::PatrolStep_argument) != 0) {
                        height =
                            10.0f32 * ((self.i16(step + field::PatrolStep_duration) as i32) as f32);
                        if self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                            > height
                        {
                            self.put_u16(
                                actor + field::Actor_routeStep,
                                self.i16(step + field::PatrolStep_option) as u16,
                            );
                        } else {
                            self.put_u16(
                                actor + field::Actor_routeStep,
                                self.u16(actor + field::Actor_routeStep).wrapping_add(1),
                            );
                        }
                    } else {
                        height =
                            10.0f32 * ((self.i16(step + field::PatrolStep_duration) as i32) as f32);
                        if self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                            < height
                        {
                            self.put_u16(
                                actor + field::Actor_routeStep,
                                self.i16(step + field::PatrolStep_option) as u16,
                            );
                        } else {
                            self.put_u16(
                                actor + field::Actor_routeStep,
                                self.u16(actor + field::Actor_routeStep).wrapping_add(1),
                            );
                        }
                    }
                    self.startPatrolStep(actor);
                    break 'cases1;
                }
                _ => {
                    return;
                }
            }
            break;
        }
        {
            let place = actor + field::Actor_routeFlags;
            self.put_u32(place, self.u32(place) | 0x80000000);
        };
    }
}
