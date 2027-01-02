use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor10Attack61(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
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
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 141 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.playMotion(actor, 141 + 2, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor13Special53(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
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
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 141 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.playMotion(actor, 141 + 2, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor106Attack61(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 166, 0);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 166 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.playMotion(actor, 166 + 2, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor109Attack53(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 166, 0);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 166 + 1, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.playMotion(actor, 166 + 2, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor09Special53(&self, actor: i32) {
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
                self.playMotion(actor, 141, 2);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 142, 0);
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
                    self.playMotion(actor, 143, 0);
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
    pub(crate) fn actor13Special52(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleMotion, 85);
                self.put_i16(actor + field::Actor_singleBlend, 0);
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
                self.playMotion(
                    actor,
                    self.i16(actor + field::Actor_singleMotion) as i32,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                self.put_i8(actor + field::Actor_followUpStep, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.put_i16(actor + field::Actor_singleMotion, 86);
                    self.put_i16(actor + field::Actor_singleBlend, 0);
                    self.playMotion(
                        actor,
                        self.i16(actor + field::Actor_singleMotion) as i32,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor04Special53(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x10000);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 145, 6);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.startFall(
                            actor,
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_lift,
                            ),
                            self.f32(
                                (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                    + field::FallPreset_gravity,
                            ),
                        );
                        self.playMotion(actor, 146, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if self.updateFall(actor) == 1 {
                        self.playMotion(actor, 150, 4);
                        self.stopFall(actor);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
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
    pub(crate) fn actor12Special53(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x10000);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 141, 6);
                    self.startFall(
                        actor,
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_lift,
                        ),
                        self.f32(
                            (data::fallPresets + self.i32(data::grabFallIndex) * 16)
                                + field::FallPreset_gravity,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.updateFall(actor) == 1 {
                        self.playMotion(actor, 142, 0);
                        self.stopFall(actor);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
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
    pub(crate) fn actor05Special52(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleMotion, 94);
                self.put_i16(actor + field::Actor_singleBlend, 0);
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
                self.playMotion(
                    actor,
                    self.i16(actor + field::Actor_singleMotion) as i32,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                self.put_i8(actor + field::Actor_followUpStep, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.put_i16(actor + field::Actor_singleMotion, 141);
                    self.put_i16(actor + field::Actor_singleBlend, 0);
                    self.playMotion(
                        actor,
                        self.i16(actor + field::Actor_singleMotion) as i32,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !16);
                    };
                    if ((self.u64(actor + field::Actor_actionFlags) & 2) != 0)
                        && (self.isPlayer(actor) != 0)
                    {
                        self.setActorAction(actor, 8);
                        self.playMotion(actor, 106, 0);
                    } else {
                        self.returnToIdle(actor, 10);
                    }
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor25Special53(&self, actor: i32) {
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
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 8 {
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
