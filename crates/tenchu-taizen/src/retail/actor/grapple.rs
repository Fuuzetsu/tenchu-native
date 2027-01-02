use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn discardHook(&self, actor: i32) {
        if self.i32(actor + field::Actor_heldObject) != 0 {
            self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
            self.put_i32(actor + field::Actor_heldObject, 0);
        }
    }
    pub(crate) fn useGrapplingHook(&self, actor: i32) {
        let locals = self.locals(64);
        let joint = locals.at(0);
        let direction = locals.at(16);
        let rotation = locals.at(32);
        let mut visible: i32 = 0;
        let mut inRange: i32 = 0;
        let mut look: i32 = 0;
        let mut eye: i32 = 0;
        let origin = locals.at(48);
        let mut item: i32 = 0;
        let mut target: i32 = 0;
        inRange = 0;
        self.defaultVector(joint);
        self.defaultVector(direction);
        self.defaultVector(rotation);
        eye = self.i32(actor + field::Actor_view) + field::ActorView_eye;
        look = self.i32(actor + field::Actor_view) + field::ActorView_lookAt;
        self.subtractXYZ(direction, look, eye);
        self.normalizeInPlace(direction);
        visible = (self.bearing(self.f32(direction + field::Vec4_y), 1.0f32)
            < (-6.0f32 * 0.01745329238474369f32)) as i32;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
                        self.put_i16(actor + field::Actor_stance, 39);
                        self.put_u64(actor + field::Actor_actionFlags, 0x200020000000);
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                10000,
                                9,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.put_i16(actor + field::Actor_throwMotion, 209);
                        self.put_i16(actor + field::Actor_resumeMotion, 210);
                    } else {
                        self.put_i16(actor + field::Actor_stance, 39);
                        self.put_u64(actor + field::Actor_actionFlags, 0x200000000000);
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                10000,
                                0,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.put_i16(actor + field::Actor_throwMotion, 129);
                        self.put_i16(actor + field::Actor_resumeMotion, 130);
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(
                        actor,
                        self.i16(actor + field::Actor_throwMotion) as i32,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.playSoundAtActor(10, actor);
                    self.put_i8(actor + field::Actor_closeHook, 0);
                    self.put_f32(actor + field::Actor_dropYaw, 0.0f32);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        >= 8
                    {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if visible != 0 {
                        inRange = self.aimHook(
                            self.i32(actor + field::Actor_heldObject),
                            actor + field::Actor_hookTarget,
                            actor + field::Actor_hookSurface,
                        );
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 4) != 0 {
                        break 'cases1;
                    }
                    self.put_f32(
                        actor + field::Actor_aimYaw,
                        self.f32((self.i32(actor + field::Actor_view) + 16) + field::ActorView_yaw),
                    );
                    if inRange != 0 {
                        self.playMotion(
                            actor,
                            self.i16(actor + field::Actor_resumeMotion) as i32,
                            0,
                        );
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_f32(
                            actor + field::Actor_followUpYaw,
                            self.yawToPoint(
                                self.f32(
                                    (self.i32(actor + field::Actor_view) + field::ActorView_lookAt)
                                        + field::Vec4_x,
                                ),
                                self.f32(
                                    (self.i32(actor + field::Actor_view) + field::ActorView_lookAt)
                                        + field::Vec4_z,
                                ),
                                self.f32(
                                    (self.i32(actor + field::Actor_view) + field::ActorView_eye)
                                        + field::Vec4_x,
                                ),
                                self.f32(
                                    (self.i32(actor + field::Actor_view) + field::ActorView_eye)
                                        + field::Vec4_z,
                                ),
                            ),
                        );
                        self.prepareThrowTurn(actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                    return;
                }
                4 => {
                    if (((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0)
                        || (self.motionEnded(actor) != 0)
                    {
                        self.defaultVector(origin);
                        self.jointPosition(joint, actor + field::Actor_model, 9);
                        self.put_f32(
                            origin + field::Vec4_x,
                            self.f32((actor + field::Actor_position) + field::Vec4_x),
                        );
                        self.put_f32(origin + field::Vec4_y, self.f32(joint + field::Vec4_y));
                        self.put_f32(
                            origin + field::Vec4_z,
                            self.f32((actor + field::Actor_position) + field::Vec4_z),
                        );
                        target = actor + field::Actor_hookTarget;
                        if self.distanceSquaredXZ(actor + field::Actor_position, target)
                            > ((150 * 150) as f32)
                        {
                            self.checkHookPath(
                                self.i32(actor + field::Actor_heldObject),
                                actor + field::Actor_hookTarget,
                                actor + field::Actor_hookSurface,
                                origin,
                            );
                        } else {
                            self.put_i8(actor + field::Actor_closeHook, 1);
                        }
                        self.launchHook(
                            self.i32(actor + field::Actor_heldObject),
                            origin,
                            actor + field::Actor_hookTarget,
                            30.0f32,
                            self.i16(actor + field::Actor_hookSurface) as i32,
                            0,
                        );
                        self.playSoundAtActor(84, actor);
                        self.put_f32(
                            actor + field::Actor_resumeHeight,
                            self.f32((actor + field::Actor_position) + field::Vec4_y),
                        );
                        item = self.i32(actor + field::Actor_heldObject);
                        self.zeroVector(rotation);
                        self.put_f32(
                            rotation + field::Vec4_y,
                            self.f32(actor + field::Actor_aimYaw),
                        );
                        self.setItemRotation(item + field::HeldObject_model, rotation, item);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    if !(self.i16(actor + field::Actor_throwTurn) != 0) {
                        self.turnForThrow(actor, 0);
                    } else {
                        self.turnForThrow(actor, 1);
                    }
                    return;
                }
                5 => {
                    if (self.itemAttached(self.i32(actor + field::Actor_heldObject)) != 0)
                        && (self.motionEnded(actor) != 0)
                    {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x200000000000);
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 128);
                        };
                        self.setActorAction(actor, 100);
                        self.setItemParameter(self.i32(actor + field::Actor_heldObject), 100);
                        if ((self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0)
                            && (self.f32((actor + field::Actor_hookTarget) + field::Vec4_y)
                                > (self.f32((actor + field::Actor_position) + field::Vec4_y)
                                    - 100.0f32))
                        {
                            self.put_i16(actor + field::Actor_stance, 0);
                            self.put_i16(actor + field::Actor_actionStep, 6);
                            break 'cases1;
                        }
                    } else if (self.itemSpent(self.i32(actor + field::Actor_heldObject)) != 0)
                        || (self.itemCleaningUp(self.i32(actor + field::Actor_heldObject)) != 0)
                    {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.discardHook(actor);
                        self.put_i16(actor + field::Actor_stance, 0);
                        self.put_i16(actor + field::Actor_actionStep, 6);
                        break 'cases1;
                    }
                    if !(self.i16(actor + field::Actor_throwTurn) != 0) {
                        self.turnForThrow(actor, 0);
                    } else {
                        self.turnForThrow(actor, 1);
                    }
                    return;
                }
                7 => {
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(actor + field::Actor_stance, 0);
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.discardHook(actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
                        self.setActorAction(actor, 91);
                    } else {
                        self.blendToIdle(actor, 4, 4);
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_actionStep) as i32) <= 3 {
            if (self.u32(actor + field::Actor_recentPresses) & ((1 | 512) as u32)) != 0 {
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
                self.discardHook(actor);
                self.put_i16(actor + field::Actor_actionStep, 6);
            }
            if (self.i16(actor + field::Actor_actionStep) as i32) == 3 {
                self.drawItemSight(visible, inRange, actor);
            }
        }
    }
    pub(crate) fn pullToHook(&self, actor: i32) {
        let locals = self.locals(80);
        let floor = locals.at(0);
        let direction = locals.at(16);
        let down = locals.at(32);
        let joint = locals.at(48);
        let movement = locals.at(64);
        let mut out: i32 = 0;
        let mut normal: i32 = 0;
        let mut p: i32 = 0;
        let mut ready: i32 = 0;
        self.memset(down, 0, 16);
        self.put_f32(down + 0, 0.0f32);
        self.put_f32(down + 4, 1.0f32);
        self.put_f32(down + 8, 0.0f32);
        self.put_f32(down + 12, 0.0f32);
        self.defaultVector(direction);
        self.defaultVector(joint);
        self.defaultVector(movement);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(actor + field::Actor_stance, 21);
                    self.setActorYaw(
                        actor,
                        self.yawToPoint(
                            self.f32((actor + field::Actor_hookTarget) + field::Vec4_x),
                            self.f32((actor + field::Actor_hookTarget) + field::Vec4_z),
                            self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                            self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                        ),
                    );
                    self.playSoundAtActor(86, actor);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x2000040);
                    };
                    self.playMotion(actor, 131, 12);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    p = actor + field::Actor_grappleGoal;
                    self.storeVector(p, actor + field::Actor_hookTarget);
                    {
                        let place = (actor + field::Actor_grappleGoal) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (50.0f32
                                    * self.angleSin(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                    )),
                        );
                    };
                    {
                        let place = (actor + field::Actor_grappleGoal) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (50.0f32
                                    * self.angleCos(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                    )),
                        );
                    };
                    self.subtractVector(
                        joint,
                        actor + field::Actor_hookTarget,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    p = direction;
                    self.normalizeXYZ(p, joint);
                    self.put_f32(
                        actor + field::Actor_followUpYaw,
                        ((-self.dotXYZ(direction, down)) as f32).acos(),
                    );
                    self.put_f32(
                        actor + field::Actor_turnSpeed,
                        20.0f32 * 0.01745329238474369f32,
                    );
                    self.jointPosition(joint, actor + field::Actor_model, 1);
                    self.put_f32(
                        actor + field::Actor_grappleJointHeight,
                        self.f32(joint + field::Vec4_y)
                            - self.f32((actor + field::Actor_position) + field::Vec4_y),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    {
                        let place = (actor + field::Actor_rotation) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place) + self.f32(actor + field::Actor_turnSpeed),
                        );
                    };
                    {
                        let place = actor + field::Actor_turnSpeed;
                        self.put_f32(place, self.f32(place) * 0.8999999761581421f32);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 2048);
                    };
                    if self.f32((actor + field::Actor_rotation) + field::Vec4_x)
                        >= self.f32(actor + field::Actor_followUpYaw)
                    {
                        self.put_f32(
                            (actor + field::Actor_rotation) + field::Vec4_x,
                            self.wrapAngle(self.f32(actor + field::Actor_followUpYaw)),
                        );
                        self.put_f32(
                            actor + field::Actor_followUpYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    ready = !((self.u32((actor + field::Actor_model) + field::ActorModel_flags)
                        & 64)
                        != 0) as i32;
                    if ready != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 256);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !192);
                        };
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x20000000);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.f32(
                        (self.i32(actor + field::Actor_view) + field::ActorView_lookAt)
                            + field::Vec4_y,
                    ) < self.f32(actor + field::Actor_resumeHeight)
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !16);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        >= 10
                    {
                        self.put_f32(floor, 70.0f32);
                        if ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
                            && !(self.traceGrappleHeight(actor, floor) != 0)
                        {
                            self.subtractVector(
                                joint,
                                actor + field::Actor_position,
                                (actor + 80) + field::Actor_collisionCenter,
                            );
                            {
                                let place = (actor + field::Actor_displacement) + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place) + self.f32(joint + field::Vec4_x),
                                );
                            };
                            {
                                let place = (actor + field::Actor_displacement) + field::Vec4_z;
                                self.put_f32(
                                    place,
                                    self.f32(place) + self.f32(joint + field::Vec4_z),
                                );
                            };
                            self.jointPosition(joint, actor + field::Actor_model, 1);
                            {
                                let place = (actor + field::Actor_displacement) + field::Vec4_y;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        + (self.f32(actor + field::Actor_grappleJointHeight)
                                            - (self.f32(joint + field::Vec4_y)
                                                - self.f32(
                                                    (actor + field::Actor_position) + field::Vec4_y,
                                                ))),
                                );
                            };
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) | 8);
                            };
                            self.playMotion(actor, 74, 0);
                            self.setActorAction(actor, 23);
                            self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 2048);
                            };
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) & !0x2000000);
                            };
                            self.playSoundAtActor(85, actor);
                            return;
                        }
                    }
                    self.jointPosition(joint, actor + field::Actor_model, 11);
                    self.subtractVector(movement, actor + field::Actor_grappleGoal, joint);
                    normal = direction;
                    self.normalizeXYZ(normal, movement);
                    out = movement;
                    normal = direction;
                    self.scaleXYZ(out, 24.0f32, normal);
                    normal = (self.i32(actor + field::Actor_heldObject) + 592)
                        + field::HeldObject_hookStep;
                    self.storeVector(normal, movement);
                    if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
                        self.setActorYaw(
                            actor,
                            self.yawToPoint(
                                self.f32((actor + field::Actor_hookTarget) + field::Vec4_x),
                                self.f32((actor + field::Actor_hookTarget) + field::Vec4_z),
                                self.f32((actor + field::Actor_position) + field::Vec4_x),
                                self.f32((actor + field::Actor_position) + field::Vec4_z),
                            ),
                        );
                        self.put_f32(
                            (actor + field::Actor_rotation) + field::Vec4_x,
                            self.wrapAngle(((-self.dotXYZ(direction, down)) as f32).acos()),
                        );
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 2048);
                        };
                        if (self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                - self.f32(actor + field::Actor_followUpYaw),
                        ) as f32)
                            .abs()
                            > (3.1415927410125732f32 / 6.0f32)
                        {
                            self.put_i16(actor + field::Actor_actionTimer, 5000);
                        }
                        if self.distanceSquaredXZ(
                            actor + field::Actor_position,
                            actor + field::Actor_grappleGoal,
                        ) < (self.f32((actor + 80) + field::Actor_radius)
                            * self.f32((actor + 80) + field::Actor_radius))
                        {
                            self.put_i16(
                                actor + field::Actor_actionTimer,
                                self.i16(actor + field::Actor_actionTimer).wrapping_add(1),
                            );
                        } else {
                            {
                                let place = actor + field::Actor_actionTimer;
                                self.put_i16(place, ((self.i16(place) as i32) + 4) as i16);
                            };
                        }
                    }
                    if (self.u32(actor + field::Actor_flags) & 0x2000000) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 6);
                        break 'cases1;
                    }
                    if (self.f32(movement + field::Vec4_y) >= -0.05000000074505806f32)
                        || ((self.i16(actor + field::Actor_actionTimer) as i32)
                            > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                200
                            } else {
                                240
                            }))
                    {
                        if !(self.checkHookLedge(
                            actor,
                            actor + field::Actor_hookTarget,
                            self.i8(actor + field::Actor_closeHook) as i32,
                        ) != 0)
                        {
                            self.put_i16(actor + field::Actor_actionStep, 5);
                        }
                        return;
                    }
                    p = actor + field::Actor_displacement;
                    self.addXYZ(p, p, movement);
                    self.jointPosition(joint, actor + field::Actor_model, 4);
                    if self.f32(joint + field::Vec4_y)
                        <= self.f32((actor + field::Actor_hookTarget) + field::Vec4_y)
                    {
                        if !(self.checkHookLedge(
                            actor,
                            actor + field::Actor_hookTarget,
                            self.i8(actor + field::Actor_closeHook) as i32,
                        ) != 0)
                        {
                            self.put_i16(actor + field::Actor_actionStep, 5);
                        }
                        return;
                    }
                    break 'cases1;
                }
                5 => {
                    self.put_f32(floor, 90.0f32);
                    if self.traceGrappleHeight(actor, floor) != 0 {
                        self.put_i16(actor + field::Actor_stance, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x20000004);
                        };
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.playMotion(actor, 73, 0);
                        self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                        self.setModelRotation(
                            actor + field::Actor_model,
                            actor + field::Actor_rotation,
                            actor,
                        );
                        {
                            let place = (actor + field::Actor_position) + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + self.f32(floor));
                        };
                        self.setModelPosition(
                            actor + field::Actor_model,
                            actor + field::Actor_position,
                            actor,
                        );
                        self.put_i16(actor + field::Actor_actionStep, 10);
                        break 'cases1;
                    }
                    if self.checkGrappleLedge(actor) != 0 {
                        return;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 6);
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !16);
                    };
                    self.subtractVector(
                        joint,
                        actor + field::Actor_position,
                        (actor + 80) + field::Actor_collisionCenter,
                    );
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_x;
                        self.put_f32(place, self.f32(place) + self.f32(joint + field::Vec4_x));
                    };
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_z;
                        self.put_f32(place, self.f32(place) + self.f32(joint + field::Vec4_z));
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !128);
                    };
                    self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                    self.setModelRotation(
                        actor + field::Actor_model,
                        actor + field::Actor_rotation,
                        actor,
                    );
                    self.jointPosition(joint, actor + field::Actor_model, 1);
                    {
                        let place = (actor + field::Actor_displacement) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(actor + field::Actor_grappleJointHeight)
                                    - (self.f32(joint + field::Vec4_y)
                                        - self
                                            .f32((actor + field::Actor_position) + field::Vec4_y))),
                        );
                    };
                    self.playMotion(actor, 69, 2);
                    self.setActorAction(actor, 25);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 64);
                    };
                    break 'cases1;
                }
                10 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !128);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x2000000);
                        };
                        self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 2048);
                        };
                        self.blendToIdle(actor, 6, 6);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
