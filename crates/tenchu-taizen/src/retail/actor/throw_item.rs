use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn useItem10005(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x2715);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 118);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn useItem10009(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x2719);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 118);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn useItem10012(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x271c);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 118);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn useItem10019(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x2723);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 118);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn useItem10059(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x274b);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 118);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn useItem10039(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x2737);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 236);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn useItem10017(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x2721);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 236);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn useItem10016(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x2720);
                if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                    self.put_i16(actor + field::Actor_throwMotion, 235);
                    self.put_i16(actor + field::Actor_itemJoint, 0);
                }
            }
            _ => {}
        }
        self.updateItemThrow(actor);
    }
    pub(crate) fn updateItemThrow(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(
                        actor,
                        self.i16(actor + field::Actor_throwMotion) as i32,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i16(actor + field::Actor_throwTurn, -1);
                    if ((self.u32(actor + field::Actor_inputFlags) & 256) != 0)
                        && !(self.i16(actor + field::Actor_itemJoint) != 0)
                    {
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
                    }
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            self.i16(actor + field::Actor_throwItem) as i32,
                            self.i16(actor + field::Actor_itemJoint) as i32,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    {
                        let place =
                            self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    if self.isPlayer(actor) != 0 {
                        self.itemUseCue(
                            actor,
                            11,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                12
                            } else {
                                15
                            }) as i16,
                        );
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.playSoundAtActor(49, actor);
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        self.put_i32(actor + field::Actor_heldObject, 0);
                        match self.i16(actor + field::Actor_throwItem) as i32 {
                            0x2715 | 0x2723 => {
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
                            }
                            _ => {}
                        }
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
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    match self.i16(actor + field::Actor_itemJoint) as i32 {
                        1 | 2 => {
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) & ((!8) as u64));
                            };
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_resumeMotion) as i32,
                                16,
                            );
                            self.setActorAction(
                                actor,
                                self.i16(actor + field::Actor_resumeAction) as i32,
                            );
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_resumeStep),
                            );
                            self.setCameraTurnSource(
                                actor,
                                actor + field::Actor_throwYaw,
                                self.i32(actor + field::Actor_action) as i16,
                                2,
                            );
                        }
                        8 => {
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_resumeMotion) as i32,
                                0,
                            );
                            self.setActorAction(actor, 102);
                            if self.isPlayer(actor) != 0 {
                                self.setCameraHeightSource(
                                    actor,
                                    actor + field::Actor_resumeHeight,
                                    self.i32(actor + field::Actor_action) as i16,
                                    2,
                                );
                            }
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_resumeStep),
                            );
                        }
                        _ => {
                            self.blendToIdle(actor, 4, 4);
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn useItem10050(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_stance, 0);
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
                    self.startVolley10050(actor, self.i32(actor + field::Actor_action) as i16),
                );
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 121, 0);
                    self.put_f32(
                        actor + field::Actor_throwYaw,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_throwTurn, -1);
                    if !(self.isPlayer(actor) != 0) {
                        if self.i32(actor + field::Actor_target) != 0 {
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
                    } else {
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
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                    {
                        let place =
                            self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x4000);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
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
            }
            _ => {}
        }
    }
    pub(crate) fn itemUseCue(&self, actor: i32, cue: i32, duration: i16) {}
    pub(crate) fn useItem10004(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    if !((self.u64(actor + field::Actor_actionFlags) & 0x80000008) != 0) {
                        self.put_i16(actor + field::Actor_throwMotion, 119);
                        self.put_i16(actor + field::Actor_itemJoint, 0);
                    }
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createCluster(
                            actor,
                            self.i16(actor + field::Actor_itemJoint) as i32,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.playMotion(
                        actor,
                        self.i16(actor + field::Actor_throwMotion) as i32,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.playSoundAtActor(54, actor);
                        if self.i32(actor + field::Actor_heldObject) != 0 {
                            self.put_i32(
                                (self.i32(actor + field::Actor_heldObject)
                                    + field::HeldObject_cluster)
                                    + field::HeldObject_released,
                                1,
                            );
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        }
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    match self.i16(actor + field::Actor_itemJoint) as i32 {
                        0 => {
                            self.blendToIdle(actor, 4, 4);
                        }
                        1 | 2 => {
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) & ((!8) as u64));
                            };
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_resumeMotion) as i32,
                                16,
                            );
                            self.setActorAction(
                                actor,
                                self.i16(actor + field::Actor_resumeAction) as i32,
                            );
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_resumeStep),
                            );
                            self.setCameraTurnSource(
                                actor,
                                actor + field::Actor_throwYaw,
                                self.i32(actor + field::Actor_action) as i16,
                                2,
                            );
                        }
                        8 => {
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_resumeMotion) as i32,
                                0,
                            );
                            self.setActorAction(actor, 102);
                            if self.isPlayer(actor) != 0 {
                                self.setCameraHeightSource(
                                    actor,
                                    actor + field::Actor_resumeHeight,
                                    self.i32(actor + field::Actor_action) as i16,
                                    2,
                                );
                            }
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_resumeStep),
                            );
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
