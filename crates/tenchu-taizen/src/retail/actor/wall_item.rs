use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initGripTimer(&self, actor: i32) {
        self.put_i16(
            actor + field::Actor_actionTimer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                6
            } else {
                5
            }) as i16,
        );
        self.put_i16(
            actor + field::Actor_wallWarningTimer,
            (((self.i16(actor + field::Actor_wallGripCharge) as i32)
                / (self.i16(actor + field::Actor_actionTimer) as i32))
                - (6 * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    50
                } else {
                    60
                }))) as i16,
        );
        if (self.i16(actor + field::Actor_wallWarningTimer) as i32) < 0 {
            self.put_i16(actor + field::Actor_wallWarningTimer, 0);
        }
    }
    pub(crate) fn updateGripWarning(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_wallWarningStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(actor + field::Actor_wallWarningLevel, 50);
                    self.put_i16(
                        actor + field::Actor_wallWarningStep,
                        self.i16(actor + field::Actor_wallWarningStep)
                            .wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ({
                        let place = actor + field::Actor_wallWarningTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        >= 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_wallWarningStep,
                        self.i16(actor + field::Actor_wallWarningStep)
                            .wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_i16(
                        actor + field::Actor_wallWarningTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        }) as i16,
                    );
                    {
                        let place = actor + field::Actor_wallWarningLevel;
                        self.put_i16(place, ((self.i16(place) as i32) + 15) as i16);
                    };
                    self.put_i16(
                        actor + field::Actor_wallWarningStep,
                        self.i16(actor + field::Actor_wallWarningStep)
                            .wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.requestCameraReset(actor);
                    if ({
                        let place = actor + field::Actor_wallWarningTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        >= 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_wallWarningTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        }) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_wallWarningStep,
                        self.i16(actor + field::Actor_wallWarningStep)
                            .wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.requestCameraReset(actor);
                    if ({
                        let place = actor + field::Actor_wallWarningTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i16(actor + field::Actor_wallWarningStep, 2);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn useWallItem(&self, actor: i32) {
        let locals = self.locals(32);
        let mut target: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let mut movement: i32 = 0;
        let joint = locals.at(0);
        let rotation = locals.at(16);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 1);
                    self.put_u64(actor + field::Actor_actionFlags, 0x4000000004);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!448) as u64));
                    };
                    self.initGripTimer(actor);
                    self.put_i16(actor + field::Actor_wallWarningStep, 0);
                    self.createHeldObject(
                        actor,
                        0x274e,
                        0,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    self.playMotion(actor, 230, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_throwYaw,
                        self.addYaw(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            3.1415927410125732f32,
                        ),
                    );
                    self.setCameraTurnSource(
                        actor,
                        actor + field::Actor_throwYaw,
                        self.i32(actor + field::Actor_action) as i16,
                        2,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_stance, 22);
                        self.playMotion(actor, 231, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    return;
                }
                2 => {
                    {
                        let place = actor + field::Actor_wallGripCharge;
                        self.put_i16(
                            place,
                            ((self.i16(place) as i32)
                                - (self.i16(actor + field::Actor_actionTimer) as i32))
                                as i16,
                        );
                    };
                    if (self.i16(actor + field::Actor_wallGripCharge) as i32) < 0 {
                        self.put_i16(
                            actor + field::Actor_actionTimer,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                6
                            } else {
                                8
                            }) as i16,
                        );
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(
                            actor + field::Actor_actionTimer,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                6
                            } else {
                                8
                            }) as i16,
                        );
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        break 'cases1;
                    }
                    self.updateGripWarning(actor);
                    break 'cases1;
                }
                3 => {
                    if ((self.u32(actor + field::Actor_inputFlags) & 4) != 0)
                        && ((self.i16(actor + field::Actor_wallGripCharge) as i32) > 0)
                    {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.playMotion(actor, 232, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 5);
                    return;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 64);
                        };
                        self.put_i32(actor + field::Actor_motion, 69);
                        self.put_u64(actor + field::Actor_actionFlags, 4);
                        self.setActorAction(actor, 25);
                        self.put_i16(actor + field::Actor_stance, 8);
                    }
                    return;
                }
                10 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 147, 0);
                        self.put_u64(actor + field::Actor_actionFlags, 4);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    return;
                }
                11 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 148, 0);
                        self.put_u64(actor + field::Actor_actionFlags, 20);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 64);
                        };
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_f32(actor + field::Actor_moveSpeed, 8.0f32);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    return;
                }
                12 => {
                    if self.landed(actor) != 0 {
                        self.playMotion(actor, 149, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        speed = self.f32(actor + field::Actor_moveSpeed);
                        movement = actor + field::Actor_displacement;
                        self.scaleXYZ(movement, speed, actor + field::Actor_launchDirection);
                        if self.f32(actor + field::Actor_moveSpeed) > 45.0f32 {
                            self.put_f32(actor + field::Actor_moveSpeed, 45.0f32);
                        } else {
                            {
                                let place = actor + field::Actor_moveSpeed;
                                self.put_f32(place, self.f32(place) + 0.800000011920929f32);
                            };
                        }
                    }
                    return;
                }
                13 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if {
                target = self.findTargetInArc(
                    actor,
                    self.wrapAngle(
                        3.1415927410125732f32
                            + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    ),
                );
                target
            } != 0
            {
                self.defaultVector(joint);
                self.defaultVector(rotation);
                self.zeroVector(actor + field::Actor_launchDirection);
                self.jointPosition(joint, target + field::Actor_model, 1);
                self.subtractVector(
                    actor + field::Actor_launchDirection,
                    joint,
                    actor + field::Actor_position,
                );
                self.put_f32(
                    (actor + field::Actor_launchDirection) + field::Vec4_w,
                    0.0f32,
                );
                self.normalizeInPlace(actor + field::Actor_launchDirection);
                if self.f32((actor + field::Actor_launchDirection) + field::Vec4_y) < 0.5f32 {
                    self.put_f32(
                        (actor + field::Actor_launchDirection) + field::Vec4_y,
                        0.5f32,
                    );
                }
                self.directionRotation(rotation, actor + field::Actor_launchDirection);
                self.setActorYaw(
                    actor,
                    self.wrapAngle(3.1415927410125732f32 + self.f32(rotation + field::Vec4_y)),
                );
            } else {
                self.put_f32(
                    (actor + field::Actor_launchDirection) + field::Vec4_x,
                    self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
                );
                self.put_f32(
                    (actor + field::Actor_launchDirection) + field::Vec4_y,
                    2.0f32,
                );
                self.put_f32(
                    (actor + field::Actor_launchDirection) + field::Vec4_z,
                    self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
                );
                self.put_f32(
                    (actor + field::Actor_launchDirection) + field::Vec4_w,
                    0.0f32,
                );
                self.normalizeInPlace(actor + field::Actor_launchDirection);
            }
            self.playMotion(actor, 146, 0);
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            self.put_i16(actor + field::Actor_actionStep, 10);
        }
    }
    pub(crate) fn hangingAction(&self, actor: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut motion: i32 = 0;
        let mut out: i32 = 0;
        let mut out2: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let mut out3: i32 = 0;
        let mut out4: i32 = 0;
        self.defaultVector(position);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_f32(
                    actor + field::Actor_resumeHeight,
                    self.f32((actor + field::Actor_grappleGoal) + field::Vec4_y),
                );
                if self.isPlayer(actor) != 0 {
                    self.setCameraHeightSource(
                        actor,
                        actor + field::Actor_resumeHeight,
                        self.i32(actor + field::Actor_action) as i16,
                        2,
                    );
                }
                self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 2048);
                };
                self.put_u64(actor + field::Actor_actionFlags, 0x80000000 | 4);
                'cycle2: loop {
                    out = position;
                    self.storeVector(out, (actor + 80) + field::Actor_collisionCenter);
                    self.put_f32(
                        position + field::Vec4_y,
                        self.f32((actor + field::Actor_grappleGoal) + field::Vec4_y),
                    );
                    self.setModelPosition(actor + field::Actor_model, position, actor);
                    if !(0 != 0) {
                        break 'cycle2;
                    }
                }
                self.playMotionDirect(actor, 219, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & ((!448) as u64));
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.initGripTimer(actor);
                self.put_i16(actor + field::Actor_stance, 17);
                self.put_i16(actor + field::Actor_wallWarningStep, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    'cycle3: loop {
                        out2 = position;
                        self.storeVector(out2, (actor + 80) + field::Actor_collisionCenter);
                        self.put_f32(
                            position + field::Vec4_y,
                            self.f32((actor + field::Actor_grappleGoal) + field::Vec4_y),
                        );
                        self.setModelPosition(actor + field::Actor_model, position, actor);
                        if !(0 != 0) {
                            break 'cycle3;
                        }
                    }
                    self.setActorYaw(
                        actor,
                        self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
                    );
                    self.playMotionDirect(actor, 221, 0);
                    self.put_i16(actor + field::Actor_stance, 18);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                motion = 0;
                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                    angle = self
                        .wrapAngle(self.f32(actor + field::Actor_inputYaw) - 3.1415927410125732f32);
                    if (angle >= ((-3.0f32 * 3.1415927410125732f32) / 4.0f32))
                        && (angle <= (-3.1415927410125732f32 / 4.0f32))
                    {
                        motion = 2;
                    } else if (angle >= (3.1415927410125732f32 / 4.0f32))
                        && (angle <= ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
                    {
                        motion = 1;
                    }
                }
                match motion {
                    1 => {
                        self.turnActor(
                            actor,
                            -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                (3.0f32 * 0.01745329238474369f32) * 1.2000000476837158f32
                            } else {
                                3.0f32 * 0.01745329238474369f32
                            }),
                        );
                        motion = 221;
                    }
                    2 => {
                        self.turnActor(
                            actor,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                (3.0f32 * 0.01745329238474369f32) * 1.2000000476837158f32
                            } else {
                                3.0f32 * 0.01745329238474369f32
                            },
                        );
                        motion = 221;
                    }
                    _ => motion = 221,
                }
                if (self.i32(actor + field::Actor_motion) != motion)
                    || (self.motionEnded(actor) != 0)
                {
                    'cycle5: loop {
                        out3 = position;
                        self.storeVector(out3, (actor + 80) + field::Actor_collisionCenter);
                        self.put_f32(
                            position + field::Vec4_y,
                            self.f32((actor + field::Actor_grappleGoal) + field::Vec4_y),
                        );
                        self.setModelPosition(actor + field::Actor_model, position, actor);
                        if !(0 != 0) {
                            break 'cycle5;
                        }
                    }
                    self.playMotionDirect(actor, motion, 8);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                }
            }
            20 => {
                self.put_f32(
                    actor + field::Actor_resumeHeight,
                    50.0f32
                        + self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_y,
                        ),
                );
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 64);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!0x800000) as u64));
                    };
                    self.setActorAction(actor, 25);
                    self.put_i16(actor + field::Actor_stance, 8);
                }
                return;
            }
            _ => {}
        }
        {
            let place = actor + field::Actor_wallGripCharge;
            self.put_i16(
                place,
                ((self.i16(place) as i32) - (self.i16(actor + field::Actor_actionTimer) as i32))
                    as i16,
            );
        };
        if (!((self.u32(actor + field::Actor_inputFlags) & 8192) != 0)
            && ((self.i16(actor + field::Actor_actionStep) as i32) > 1))
            || ((self.i16(actor + field::Actor_wallGripCharge) as i32) < 0)
        {
            'cycle6: loop {
                out4 = position;
                self.storeVector(out4, (actor + 80) + field::Actor_collisionCenter);
                self.put_f32(
                    position + field::Vec4_y,
                    self.f32((actor + field::Actor_grappleGoal) + field::Vec4_y),
                );
                self.setModelPosition(actor + field::Actor_model, position, actor);
                if !(0 != 0) {
                    break 'cycle6;
                }
            }
            self.playMotionDirect(actor, 220, 0);
            self.put_i16(actor + field::Actor_stance, 19);
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 0x800000);
            };
            self.put_i16(actor + field::Actor_actionStep, 20);
            return;
        }
        if (((self.i16(actor + field::Actor_actionStep) as i32) >= 2)
            && ((self.i16(actor + field::Actor_actionStep) as i32) < 100))
            && ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
        {
            self.put_i16(actor + field::Actor_itemJoint, 8);
            self.put_i16(actor + field::Actor_throwMotion, 222);
            self.put_i16(actor + field::Actor_resumeMotion, 221);
            self.put_i16(actor + field::Actor_resumeStep, 2);
            if self.trySelectedItem(actor) != 0 {
                if self.isPlayer(actor) != 0 {
                    self.setCameraHeightSource(
                        actor,
                        actor + field::Actor_resumeHeight,
                        self.i32(actor + field::Actor_action) as i16,
                        2,
                    );
                }
                return;
            }
        }
        self.updateGripWarning(actor);
    }
}
