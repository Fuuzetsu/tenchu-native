use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn aimItem10006FromStance(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x20000);
                    };
                    self.put_i16(actor + field::Actor_stance, 37);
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
                        < 5
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    } else if (self.u32(actor + field::Actor_recentPresses) & ((1 | 512) as u32))
                        != 0
                    {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.refundItem(
                            self.i16(actor + field::Actor_throwItem) as i32,
                            actor + field::Actor_inventory,
                        );
                        self.put_i16(actor + field::Actor_actionTimer, 5);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if 0x2717 != 0 { 4 } else { 5 }) as i16,
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 5
                    {
                        self.playSoundAtActor(50, actor);
                        self.put_i16(actor + field::Actor_itemJoint, 3);
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                if 0x2717 != 0 {
                                    0x2717
                                } else {
                                    self.i16(actor + field::Actor_throwItem) as i32
                                },
                                self.i16(actor + field::Actor_itemJoint) as i32,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rotation)
                                    + field::Vec4_y,
                            ),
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
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    return;
                }
                4 => {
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
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 9
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x20000);
                        };
                        self.resumeItemStance(actor);
                        return;
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 37 {
            self.drawItemSight(1, 1, actor);
        }
    }
    pub(crate) fn aimItem10061FromStance(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x20000);
                    };
                    self.put_i16(actor + field::Actor_stance, 37);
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
                        < 5
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    } else if (self.u32(actor + field::Actor_recentPresses) & ((1 | 512) as u32))
                        != 0
                    {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.refundItem(
                            self.i16(actor + field::Actor_throwItem) as i32,
                            actor + field::Actor_inventory,
                        );
                        self.put_i16(actor + field::Actor_actionTimer, 5);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if 0x274d != 0 { 4 } else { 5 }) as i16,
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 5
                    {
                        self.playSoundAtActor(53, actor);
                        self.put_i16(actor + field::Actor_itemJoint, 3);
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                if 0x274d != 0 {
                                    0x274d
                                } else {
                                    self.i16(actor + field::Actor_throwItem) as i32
                                },
                                self.i16(actor + field::Actor_itemJoint) as i32,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rotation)
                                    + field::Vec4_y,
                            ),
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
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    return;
                }
                4 => {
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
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 9
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x20000);
                        };
                        self.resumeItemStance(actor);
                        return;
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 37 {
            self.drawItemSight(1, 1, actor);
        }
    }
    pub(crate) fn aimThrowFromStance(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x20000);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.put_i16(actor + field::Actor_stance, 37);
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
                        < 5
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4) != 0) {
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else if (self.u32(actor + field::Actor_recentPresses) & ((1 | 512) as u32))
                        != 0
                    {
                        self.refundItem(
                            self.i16(actor + field::Actor_throwItem) as i32,
                            actor + field::Actor_inventory,
                        );
                        self.put_i16(actor + field::Actor_actionTimer, 5);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if 0 != 0 { 4 } else { 5 }) as i16,
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 5
                    {
                        self.put_i16(actor + field::Actor_itemJoint, 3);
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                if 0 != 0 {
                                    0
                                } else {
                                    self.i16(actor + field::Actor_throwItem) as i32
                                },
                                self.i16(actor + field::Actor_itemJoint) as i32,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        self.put_f32(
                            actor + field::Actor_throwYaw,
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rotation)
                                    + field::Vec4_y,
                            ),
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
                        self.put_i16(actor + field::Actor_actionTimer, 0);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    return;
                }
                4 => {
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
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 9
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x20000);
                        };
                        self.resumeItemStance(actor);
                        return;
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_stance) as i32) == 37 {
            self.drawItemSight(1, 1, actor);
        }
    }
}
