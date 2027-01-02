use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn lineShotInRange(
        &self,
        owner: i32,
        origin: i32,
        view: i32,
        mut range: f32,
        radius: f32,
    ) -> i32 {
        let locals = self.locals(64);
        let wall = locals.at(0);
        let point = locals.at(16);
        let test = locals.at(32);
        let direction = locals.at(48);
        let mut p: i32 = 0;
        let mut reach: f32 = 0.0f32;
        let mut target: i32 = 0;
        let mut i: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        self.defaultVector(point);
        self.defaultVector(test);
        self.defaultVector(direction);
        self.put_f32(wall, 2000.0f32);
        if (self.traceViewAim(view, point, wall) != 0) && (self.f32(wall) < range) {
            range = self.f32(wall);
        }
        p = direction;
        self.subtractVector(p, point, origin);
        self.put_f32(direction + field::Vec4_w, 0.0f32);
        self.normalizeInPlace(direction);
        reach = (range + radius) - 5.0f32;
        i = 0;
        'cycle1: while i < (self.i16(data::actorCount) as i32) {
            target = self.i32(self.i32(data::actorList) + i * 4);
            if ((target != 0)
                && ((((self.i16(target + field::Actor_id) as i32) > 0)
                    && ((self.i16(target + field::Actor_id) as i32) < 6))
                    || (((self.i16(target + field::Actor_id) as i32) >= 1000)
                        && ((self.i16(target + field::Actor_id) as i32) <= 9600))))
                && (owner != target)
            {
                self.jointPosition(point, target + field::Actor_model, 1);
                distance = self.squareRoot(self.distanceSquaredXYZ(point, origin));
                if (reach + self.f32((target + 80) + field::Actor_radius)) > distance {
                    distance = distance + 10.0f32;
                    if distance > range {
                        distance = range;
                    }
                    p = test;
                    self.scaleXYZ(p, distance, direction);
                    self.accumulateVector(test, origin);
                    height = ((self.f32(point + field::Vec4_y) - self.f32(test + field::Vec4_y))
                        as f32)
                        .abs();
                    if (height
                        < (radius
                            + ((self.f32((target + 80) + field::Actor_collisionOffset) / 2.0f32)
                                as f32)
                                .abs()))
                        && (self.squareRoot(self.distanceSquaredXZ(test, point))
                            < (self.f32((target + 80) + field::Actor_radius) + radius))
                    {
                        return 1;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn useItem10056(&self, actor: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut state: i32 = 0;
        self.defaultVector(position);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000);
                    if ((self.i16(actor + field::Actor_stance) as i32) != 40)
                        && ((self.i16(actor + field::Actor_stance) as i32) != 41)
                    {
                        self.put_i16(actor + field::Actor_stance, 0);
                    }
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(
                        actor,
                        120,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2748,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.playSoundAtActor(10, actor);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(actor + field::Actor_throwTurn, -1);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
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
                        >= 3
                    {
                        self.put_i16(actor + field::Actor_stance, 40);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0)
                        || ((self.i16(actor + field::Actor_stance) as i32) != 40)
                    {
                        self.playMotion(actor, 121, 0);
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rotation)
                                    + field::Vec4_y,
                            ),
                        );
                        if self.isPlayer(actor) != 0 {
                            if self.isPlayer(actor) != 0 {
                                self.itemUseCue(
                                    actor,
                                    15,
                                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                        8
                                    } else {
                                        10
                                    }) as i16,
                                );
                            }
                            self.put_f32(
                                actor + field::Actor_throwYaw,
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            );
                            if self.isPlayer(actor) != 0 {
                                if (self.i16(actor + field::Actor_stance) as i32) == 40 {
                                    self.put_f32(
                                        actor + field::Actor_followUpYaw,
                                        self.yawToPoint(
                                            self.f32(
                                                (self.i32(actor + field::Actor_view)
                                                    + field::ActorView_lookAt)
                                                    + field::Vec4_x,
                                            ),
                                            self.f32(
                                                (self.i32(actor + field::Actor_view)
                                                    + field::ActorView_lookAt)
                                                    + field::Vec4_z,
                                            ),
                                            self.f32(
                                                (self.i32(actor + field::Actor_view)
                                                    + field::ActorView_eye)
                                                    + field::Vec4_x,
                                            ),
                                            self.f32(
                                                (self.i32(actor + field::Actor_view)
                                                    + field::ActorView_eye)
                                                    + field::Vec4_z,
                                            ),
                                        ),
                                    );
                                    self.prepareThrowTurn(actor);
                                }
                            } else if self.i32(actor + field::Actor_target) != 0 {
                                self.put_f32(
                                    actor + field::Actor_followUpYaw,
                                    self.yawToPoint(
                                        self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_x,
                                        ),
                                        self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_z,
                                        ),
                                        self.f32((actor + field::Actor_position) + field::Vec4_x),
                                        self.f32((actor + field::Actor_position) + field::Vec4_z),
                                    ),
                                );
                                self.prepareThrowTurn(actor);
                            }
                        }
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        return;
                    }
                    break 'cases1;
                }
                4 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 7 {
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        self.playSoundAtActor(84, actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    match self.i16(actor + field::Actor_throwTurn) as i32 {
                        -1 => {}
                        0 => {
                            self.turnForThrow(actor, 0);
                        }
                        1 => {
                            self.turnForThrow(actor, 1);
                        }
                        _ => {}
                    }
                    return;
                }
                5 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 11 {
                        self.playMotion(actor, 133, 6);
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    if {
                        state = self.itemLaunchState(self.i32(actor + field::Actor_heldObject));
                        state
                    } != 0
                    {
                        if !((self.u32(actor + field::Actor_inputFlags) & 256) != 0) {
                            self.put_i16(actor + field::Actor_stance, 0);
                        }
                        self.playMotion(actor, 132, 2);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if state == 2 { 7 } else { 8 }) as i16,
                        );
                    }
                    return;
                }
                7 | 8 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.blendToIdle(actor, 4, 4);
                    }
                    return;
                }
                9 => {
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.blendToIdle(actor, 4, 4);
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(actor + field::Actor_recentPresses) & ((1 | 512) as u32)) != 0 {
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
            self.refundItem(0x2748, actor + field::Actor_inventory);
            self.put_i16(actor + field::Actor_stance, 0);
            if self.i32(actor + field::Actor_heldObject) != 0 {
                self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                self.put_i32(actor + field::Actor_heldObject, 0);
            }
            self.put_i16(actor + field::Actor_actionStep, 9);
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 40 {
            self.jointPosition(position, actor + field::Actor_model, 9);
            self.drawItemSight(
                1,
                self.lineShotInRange(
                    actor,
                    position,
                    self.i32(actor + field::Actor_view),
                    800.0f32,
                    20.0f32,
                ),
                actor,
            );
        }
    }
    pub(crate) fn useItem10042(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 120, 6);
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x273a,
                        6,
                        1,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                self.prepareThrowTurn(actor);
                self.playSoundAtActor(10, actor);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 121, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 7 {
                    self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                    self.playSoundAtActor(84, actor);
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            100
                        } else {
                            120
                        }) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 11 {
                    self.playMotion(actor, 133, 4);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            4 => {
                if (self.itemLaunchState(self.i32(actor + field::Actor_heldObject)) != 0)
                    || (({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0)
                {
                    self.playMotion(actor, 132, 2);
                    self.put_i16(actor + field::Actor_actionStep, 5);
                }
                return;
            }
            5 => {
                if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5 {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!8) as u64));
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & ((!2) as u64));
                    };
                    if ((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                        || ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
                    {
                        if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                            if self.hasActorAction(actor, 54) != 0 {
                                self.setActorAction(actor, 54);
                            }
                            return;
                        }
                        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 10 {
                            self.setActorAction(actor, 51);
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & ((!2) as u64));
                            };
                            return;
                        }
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 2) != 0 {
                        self.setActorAction(actor, 11);
                        return;
                    }
                }
                if self.motionEnded(actor) != 0 {
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.blendToIdle(actor, 4, 4);
                }
                return;
            }
            _ => {}
        }
        if !(self.i16(actor + field::Actor_throwTurn) != 0) {
            self.turnForThrow(actor, 0);
        } else {
            self.turnForThrow(actor, 1);
        }
    }
}
