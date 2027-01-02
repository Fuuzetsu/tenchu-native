use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn aimItem10006(&self, actor: i32) {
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
                        127,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2716,
                            self.i16(actor + field::Actor_itemJoint) as i32,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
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
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 2
                    {
                        self.put_i16(actor + field::Actor_stance, 41);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0)
                        || ((self.i16(actor + field::Actor_stance) as i32) != 41)
                    {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                0x2716 + 1,
                                self.i16(actor + field::Actor_itemJoint) as i32,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.playMotion(actor, 127 + 1, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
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
                            if (self.i16(actor + field::Actor_stance) as i32) == 41 {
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
                        }
                        return;
                    }
                    break 'cases1;
                }
                4 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.playSoundAtActor(50, actor);
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    } else {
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
                    }
                    return;
                }
                6 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 7);
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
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
            self.refundItem(0x2716, actor + field::Actor_inventory);
            self.put_i16(actor + field::Actor_stance, 0);
            if self.i32(actor + field::Actor_heldObject) != 0 {
                self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                self.put_i32(actor + field::Actor_heldObject, 0);
            }
            self.put_i16(actor + field::Actor_actionStep, 7);
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 41 {
            self.drawItemSight(1, 1, actor);
        }
    }
    pub(crate) fn aimItem10010(&self, actor: i32) {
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
                        127,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x271a,
                            self.i16(actor + field::Actor_itemJoint) as i32,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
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
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 2
                    {
                        self.put_i16(actor + field::Actor_stance, 41);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0)
                        || ((self.i16(actor + field::Actor_stance) as i32) != 41)
                    {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                0x271a + 1,
                                self.i16(actor + field::Actor_itemJoint) as i32,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.playMotion(actor, 127 + 1, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        if self.isPlayer(actor) != 0 {
                            if (self.i16(actor + field::Actor_stance) as i32) == 41 {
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
                        }
                        return;
                    }
                    break 'cases1;
                }
                4 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.playSoundAtActor(50, actor);
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    } else {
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
                    }
                    return;
                }
                6 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 7);
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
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
            self.refundItem(0x271a, actor + field::Actor_inventory);
            self.put_i16(actor + field::Actor_stance, 0);
            if self.i32(actor + field::Actor_heldObject) != 0 {
                self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                self.put_i32(actor + field::Actor_heldObject, 0);
            }
            self.put_i16(actor + field::Actor_actionStep, 7);
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 41 {
            self.drawItemSight(1, 1, actor);
        }
    }
    pub(crate) fn aimItem10061(&self, actor: i32) {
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
                        125,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x274d,
                            self.i16(actor + field::Actor_itemJoint) as i32,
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
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 2
                    {
                        self.put_i16(actor + field::Actor_stance, 40);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0)
                        || ((self.i16(actor + field::Actor_stance) as i32) != 40)
                    {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.playMotion(actor, 125 + 1, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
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
                        }
                        return;
                    }
                    break 'cases1;
                }
                4 => {
                    if (((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0)
                        || (self.motionEnded(actor) != 0)
                    {
                        self.playSoundAtActor(53, actor);
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    } else {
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
                    }
                    return;
                }
                6 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 7);
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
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
            self.refundItem(0x274d, actor + field::Actor_inventory);
            self.put_i16(actor + field::Actor_stance, 0);
            if self.i32(actor + field::Actor_heldObject) != 0 {
                self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                self.put_i32(actor + field::Actor_heldObject, 0);
            }
            self.put_i16(actor + field::Actor_actionStep, 7);
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 40 {
            self.drawItemSight(1, 1, actor);
        }
    }
    pub(crate) fn useItem10054(&self, actor: i32) {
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
                        265,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2746,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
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
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 2
                    {
                        self.put_i16(actor + field::Actor_stance, 40);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0)
                        || ((self.i16(actor + field::Actor_stance) as i32) != 40)
                    {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                0x2746 + 1,
                                0,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.playMotion(actor, 265 + 1, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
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
                        }
                        return;
                    }
                    break 'cases1;
                }
                4 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    } else {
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
                    }
                    return;
                }
                6 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 7);
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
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
            self.refundItem(0x2746, actor + field::Actor_inventory);
            self.put_i16(actor + field::Actor_stance, 0);
            if self.i32(actor + field::Actor_heldObject) != 0 {
                self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                self.put_i32(actor + field::Actor_heldObject, 0);
            }
            self.put_i16(actor + field::Actor_actionStep, 7);
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 40 {
            self.drawItemSight(1, 1, actor);
        }
    }
    pub(crate) fn useItem10085(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 9);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x20000);
                    };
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
                    self.equipTemporaryWeapon(actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_parts;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(actor, 241, 0);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2765,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 2
                    {
                        self.put_i16(actor + field::Actor_stance, 40);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0)
                        || ((self.i16(actor + field::Actor_stance) as i32) != 40)
                    {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.playMotion(actor, 241 + 1, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 4);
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
                        }
                        return;
                    }
                    break 'cases1;
                }
                4 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.playSoundAtActor(53, actor);
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    } else {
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
                    }
                    return;
                }
                6 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 7);
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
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
            self.refundItem(0x2765, actor + field::Actor_inventory);
            self.put_i16(actor + field::Actor_stance, 0);
            if self.i32(actor + field::Actor_heldObject) != 0 {
                self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                self.put_i32(actor + field::Actor_heldObject, 0);
            }
            self.put_i16(actor + field::Actor_actionStep, 7);
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 40 {
            self.drawItemSight(1, 1, actor);
        }
    }
}
