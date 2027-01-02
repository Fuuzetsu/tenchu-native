use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn canPullUp(&self, actor: i32) -> i32 {
        let locals = self.locals(288);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let start = locals.at(256);
        let mut clear: i32 = 0;
        let mut out: i32 = 0;
        let mut reach: f32 = 0.0f32;
        let next = locals.at(272);
        clear = 0;
        self.defaultVector(delta);
        self.defaultVector(start);
        if !(self.isPlayer(actor) != 0) {
            return 1;
        }
        out = start;
        self.storeVector(out, actor + field::Actor_position);
        self.jointPosition(delta, actor + field::Actor_model, 11);
        self.put_f32(start + field::Vec4_y, self.f32(delta + field::Vec4_y));
        self.zeroVector(delta);
        self.put_f32(
            delta + field::Vec4_y,
            self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0)
                    + field::Vec4_y,
            ) - self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                    + field::Vec4_y,
            ),
        );
        if !(self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0) {
            reach = 40.0f32 + self.f32((actor + 80) + field::Actor_radius);
            self.put_f32(
                delta + field::Vec4_x,
                reach * -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            self.put_f32(
                delta + field::Vec4_z,
                reach * -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            self.put_f32(delta + field::Vec4_y, 0.0f32);
            self.put_f32(
                start + field::Vec4_y,
                self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                ) - 60.0f32,
            );
            if !(self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0) {
                self.defaultVector(next);
                out = next;
                self.storeVector(out, start);
                self.normalizeInPlace(delta);
                self.scaleVectorXYZ(delta, self.f32(data::terrainCellSize));
                clear = 1;
            }
        }
        clear
    }
    pub(crate) fn alignWithLedge(&self, actor: i32) {
        let mut out: i32 = 0;
        let mut goal: i32 = 0;
        if !(((self.u16(actor + field::Actor_ledgeFlags) as i32) & 2) != 0) {
            out = actor + field::Actor_displacement;
            goal = actor + field::Actor_grappleGoal;
            self.subtractVector(out, goal, (actor + 80) + field::Actor_collisionCenter);
            if self.f32(actor + field::Actor_followUpYaw) < 0.0f32 {
                if self.f32(actor + field::Actor_turned)
                    <= self.f32(actor + field::Actor_followUpYaw)
                {
                    self.setActorYaw(actor, self.f32(actor + field::Actor_bodyYaw));
                    {
                        let place = actor + field::Actor_ledgeFlags;
                        self.put_u16(place, ((self.u16(place) as i32) | 2) as u16);
                    };
                    return;
                }
            } else if self.f32(actor + field::Actor_turned)
                >= self.f32(actor + field::Actor_followUpYaw)
            {
                self.setActorYaw(actor, self.f32(actor + field::Actor_bodyYaw));
                {
                    let place = actor + field::Actor_ledgeFlags;
                    self.put_u16(place, ((self.u16(place) as i32) | 2) as u16);
                };
                return;
            }
            self.turnActor(actor, self.f32(actor + field::Actor_turnSpeed));
            {
                let place = actor + field::Actor_turned;
                self.put_f32(
                    place,
                    self.f32(place) + self.f32(actor + field::Actor_turnSpeed),
                );
            };
        }
    }
    pub(crate) fn ledgeClimb(&self, actor: i32) {
        let locals = self.locals(48);
        let sideMotions = locals.at(0);
        let sideButtons = locals.at(16);
        let sideAngles = locals.at(32);
        let mut angle: f32 = 0.0f32;
        self.memset(sideMotions, 0, 8);
        self.put_i32(sideMotions + 0, 96);
        self.put_i32(sideMotions + 4, 97);
        self.memset(sideButtons, 0, 8);
        self.put_u32(sideButtons + 0, 128);
        self.put_u32(sideButtons + 4, 32);
        self.memset(sideAngles, 0, 8);
        self.put_f32(sideAngles + 0, -1.5707963705062866f32);
        self.put_f32(sideAngles + 4, 1.5707963705062866f32);
        if ((self.i16(actor + field::Actor_actionStep) as i32) > 0)
            && (self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                != self.f32(actor + field::Actor_ledgeYaw))
        {
            angle = self.wrapAngle(
                self.f32(actor + field::Actor_ledgeYaw)
                    - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            );
            if angle < 0.0f32 {
                angle = if angle > (-3.0f32 * 0.01745329238474369f32) {
                    angle
                } else {
                    -3.0f32 * 0.01745329238474369f32
                };
            } else {
                angle = if angle < (3.0f32 * 0.01745329238474369f32) {
                    angle
                } else {
                    3.0f32 * 0.01745329238474369f32
                }
            }
            self.turnActor(actor, angle);
            self.put_f32(
                actor + field::Actor_bodyYaw,
                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            );
        }
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 3);
                    self.put_i16(actor + field::Actor_stance, 5);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 8);
                    };
                    if ((self.u64(actor + field::Actor_actionFlags) & 128) != 0)
                        || (self.f32((actor + field::Actor_rotation) + field::Vec4_x) != 0.0f32)
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !128);
                        };
                        self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 2048);
                        };
                        self.put_u64(actor + field::Actor_actionFlags, 0x10000000000040);
                    } else {
                        self.put_u64(actor + field::Actor_actionFlags, 64);
                    }
                    self.put_f32((actor + field::Actor_grappleGoal) + field::Vec4_w, 1.0f32);
                    self.setModelPosition(
                        actor + field::Actor_model,
                        actor + field::Actor_grappleGoal,
                        actor,
                    );
                    self.put_f32(
                        actor + field::Actor_followUpYaw,
                        self.addYaw(
                            self.f32(actor + field::Actor_bodyYaw),
                            -self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    self.put_f32(
                        actor + field::Actor_turnSpeed,
                        self.f32(actor + field::Actor_followUpYaw) / 6.0f32,
                    );
                    self.put_f32(actor + field::Actor_turned, 0.0f32);
                    if (self.u64(actor + field::Actor_statusFlags) & 0x2000000) != 0 {
                        self.playMotion(actor, 99, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !128);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x2000000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    } else {
                        self.playMotion(actor, 100, 0);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x8001c0);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if self.isPlayer(actor) != 0 {
                        self.setCameraHeightSource(
                            actor,
                            actor + field::Actor_resumeHeight,
                            self.i32(actor + field::Actor_action) as i16,
                            2,
                        );
                    }
                    self.put_i16(actor + field::Actor_actionTimer, 22);
                    if !(self.isPlayer(actor) != 0) {
                        {
                            let place = actor + field::Actor_ledgeFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                        };
                    }
                    break 'cases1;
                }
                1 => {
                    self.alignWithLedge(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 100, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x10000000000000);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    {
                        let place = actor + field::Actor_ledgeFlags;
                        self.put_u16(place, ((self.u16(place) as i32) & !4) as u16);
                    };
                    self.put_i16(actor + field::Actor_moveTimer, 8);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.alignWithLedge(actor);
                    if ({
                        let place = actor + field::Actor_moveTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.setActorYaw(actor, self.f32(actor + field::Actor_bodyYaw));
                        {
                            let place = actor + field::Actor_ledgeFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 2) as u16);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.playMotion(actor, 95, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 | 6 => {
                    if (((self.u16(actor + field::Actor_ledgeFlags) as i32) & 1) != 0)
                        && ((self.u32(actor + field::Actor_inputFlags) & 16) != 0)
                    {
                        if self.canPullUp(actor) != 0 {
                            self.put_i16(actor + field::Actor_actionStep, 10);
                        }
                    } else if (((self.u16(actor + field::Actor_ledgeFlags) as i32) & 1) != 0)
                        && ((self.u32(actor + field::Actor_inputFlags) & 64) != 0)
                    {
                        self.setActorAction(actor, 27);
                    } else if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
                        self.put_i16(actor + field::Actor_stance, 6);
                        self.put_i16(actor + field::Actor_actionStep, 7);
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                        {
                            let place = actor + field::Actor_ledgeFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                        };
                        {
                            let place = actor + field::Actor_ledgeFlags;
                            self.put_u16(place, ((self.u16(place) as i32) & !8) as u16);
                        };
                    } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
                        self.put_i16(actor + field::Actor_stance, 7);
                        self.put_i16(actor + field::Actor_actionStep, 7);
                        self.put_i16(actor + field::Actor_actionSubstep, 1);
                        {
                            let place = actor + field::Actor_ledgeFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                        };
                        {
                            let place = actor + field::Actor_ledgeFlags;
                            self.put_u16(place, ((self.u16(place) as i32) & !16) as u16);
                        };
                    }
                    break 'cases1;
                }
                7 => {
                    self.playMotion(
                        actor,
                        self.i32(
                            sideMotions + (self.i16(actor + field::Actor_actionSubstep) as i32) * 4,
                        ),
                        8,
                    );
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                8 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 11 {
                        self.put_i16(actor + field::Actor_actionStep, 9);
                    }
                    choice1 = 9;
                    continue 'cases1;
                }
                9 => {
                    if !((self.u32(actor + field::Actor_inputFlags)
                        & self.u32(
                            sideButtons + (self.i16(actor + field::Actor_actionSubstep) as i32) * 4,
                        ))
                        != 0)
                    {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.playMotion(actor, 100, 8);
                        self.put_i16(actor + field::Actor_stance, 5);
                        {
                            let place = actor + field::Actor_ledgeFlags;
                            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        return;
                    }
                    if (((self.i16(actor + field::Actor_actionSubstep) as i32) == 1)
                        && !(((self.u16(actor + field::Actor_ledgeFlags) as i32) & 8) != 0))
                        || (((self.i16(actor + field::Actor_actionSubstep) as i32) == 0)
                            && !(((self.u16(actor + field::Actor_ledgeFlags) as i32) & 16) != 0))
                    {
                        angle = self.addYaw(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            self.f32(
                                sideAngles
                                    + (self.i16(actor + field::Actor_actionSubstep) as i32) * 4,
                            ),
                        );
                        self.moveActorForward(actor, angle, 0.8500000238418579f32);
                    }
                    break 'cases1;
                }
                10 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    if self.isPlayer(actor) != 0 {
                        self.clearCameraHeightSource(actor);
                    }
                    self.playMotion(actor, 98, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                11 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 12;
                    continue 'cases1;
                }
                12 => {
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (self.climbHeightAdjustment(actor)
                                    / self.f32(
                                        (actor + field::Actor_model)
                                            + field::ActorModel_motionLength,
                                    )),
                        );
                    };
                    if (self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.9100000262260437f32
                            * self.f32(
                                (actor + field::Actor_model) + field::ActorModel_motionLength,
                            )))
                        && ((self.u32(actor + field::Actor_inputFlags) & 512) != 0)
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !68);
                        };
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            5.0f32,
                        );
                        self.playMotion(actor, 106, 10);
                        self.setActorAction(actor, 8);
                    } else if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !68);
                        };
                        self.returnToIdle(actor, 12);
                    }
                    break 'cases1;
                }
                13 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 95, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 14;
                    continue 'cases1;
                }
                14 => {
                    if !((self.u32(actor + field::Actor_inputFlags)
                        & self.u32(
                            sideButtons + (self.i16(actor + field::Actor_actionSubstep) as i32) * 4,
                        ))
                        != 0)
                    {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        return;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.put_f32(
            actor + field::Actor_resumeHeight,
            200.0f32
                + self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                ),
        );
        if !(((self.u16(actor + field::Actor_ledgeFlags) as i32) & 1) != 0)
            && (({
                let place = actor + field::Actor_actionTimer;
                let prior_value = self.i16(place);
                let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                changed
            } as i32)
                < 0)
        {
            {
                let place = actor + field::Actor_ledgeFlags;
                self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
            };
        }
    }
}
