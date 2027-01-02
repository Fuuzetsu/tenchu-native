use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor102Idle(&self, actor: i32) {
        self.combatIdle(actor);
    }
    pub(crate) fn startSpecialMotion(&self, actor: i32, motion: i32) {
        self.setActorMode(actor, 9);
        self.put_u64(actor + field::Actor_actionFlags, 16);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
        self.playMotion(actor, motion, 0);
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn singleSpecialMotion(&self, actor: i32, motion: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.startSpecialMotion(actor, motion);
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor105Special57(&self, actor: i32) {
        self.singleSpecialMotion(actor, 93);
    }
    pub(crate) fn actor09Special112(&self, actor: i32) {
        self.singleSpecialMotion(actor, 147);
    }
    pub(crate) fn twoSpecialMotions(&self, actor: i32, first: i32, second: i32, lock: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if lock != 0 {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                }
                self.startSpecialMotion(actor, first);
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, second, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor06Special57(&self, actor: i32) {
        self.twoSpecialMotions(actor, 143, 144, 0);
    }
    pub(crate) fn actor30Special112(&self, actor: i32) {
        self.twoSpecialMotions(actor, 93, 86, 1);
    }
    pub(crate) fn startTimedMotion(&self, actor: i32, motion: i32) {
        self.setActorMode(actor, 9);
        self.put_u64(actor + field::Actor_actionFlags, 0x4400000000000);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
        self.playMotion(actor, motion, 0);
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & ((!1) as u32));
        };
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn actor102Special63(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.startTimedMotion(actor, 18);
                self.put_i16(
                    actor + field::Actor_actionTimer,
                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        25
                    } else {
                        30
                    }) as i16,
                );
            }
            1 => {
                if ({
                    let place = actor + field::Actor_actionTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0
                {
                    self.playMotion(actor, 91, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor06Special63(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.startTimedMotion(actor, 147);
                self.put_i16(actor + field::Actor_actionTimer, 15);
            }
            1 => {
                if (({
                    let place = actor + field::Actor_actionTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0)
                    || !((self.u32(actor + field::Actor_inputFlags) & 1024) != 0)
                {
                    self.playMotion(actor, 141, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 8, 8);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor96Special54(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 89, 2);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    if ((self.i32(actor + field::Actor_target) != 0)
                        && (self.i32(self.i32(actor + field::Actor_target) + field::Actor_action)
                            == 40))
                        && (self.randomBelow(100) < 20)
                    {
                        self.setActorAction(actor, 51);
                    } else {
                        self.blendToIdle(actor, 0, 0);
                    }
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor105Special54(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 0x800000000);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 90, 2);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 91, 0);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.playMotion(actor, 92, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn playThreeMotions(&self, actor: i32, skipMiddle: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.playMotion(actor, 86, 2);
                if skipMiddle != 0 {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if (self.nextRandom() & 1) != 0 { 1 } else { 2 }) as i16,
                    );
                } else {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 87, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 88, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor25Special60(&self, actor: i32) {
        self.playThreeMotions(actor, 0);
    }
    pub(crate) fn actor77Special55(&self, actor: i32) {
        self.playThreeMotions(actor, 1);
    }
    pub(crate) fn actor77Rush(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 89, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(
                        actor + field::Actor_slideSpeed,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            14.399999618530273f32
                        } else {
                            12.0f32
                        },
                    );
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 90, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    self.moveActorForward(
                        actor,
                        self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        ),
                        self.f32(actor + field::Actor_slideSpeed),
                    );
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        < (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        })
                    {
                        break 'cases1;
                    }
                    self.playMotion(actor, 91, 5);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 9 {
                        {
                            let place = actor + field::Actor_slideSpeed;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                        0.800000011920929f32 * 1.2000000476837158f32
                                    } else {
                                        0.800000011920929f32
                                    }),
                            );
                        };
                        if self.f32(actor + field::Actor_slideSpeed) <= 0.0f32 {
                            self.put_f32(actor + field::Actor_slideSpeed, 0.0f32);
                        }
                    }
                    self.moveActorForward(
                        actor,
                        self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_rotation)
                                + field::Vec4_y,
                        ),
                        self.f32(actor + field::Actor_slideSpeed),
                    );
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x10000) as u32));
                        };
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
