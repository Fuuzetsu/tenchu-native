use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn beginFinish(&self, actor: i32, motion: i32, direct: i32, airborne: i32) {
        self.put_u64(
            actor + field::Actor_actionFlags,
            16 | (if airborne != 0 { 4 } else { 0 }),
        );
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x10000);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(
                place,
                self.u64(place)
                    | ((if (airborne != 0) && !(direct != 0) {
                        24
                    } else {
                        8
                    }) as u64),
            );
        };
        if direct != 0 {
            self.playMotionDirect(actor, motion, 6);
        } else {
            self.playMotion(actor, motion, 6);
        }
        self.put_i16(
            actor + field::Actor_actionStep,
            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
        );
    }
    pub(crate) fn endFinish(&self, actor: i32) {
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
    pub(crate) fn directFinish(&self, actor: i32, motion: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginFinish(actor, motion, 1, 1);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.endFinish(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor11Attack61(&self, actor: i32) {
        self.directFinish(actor, 141);
    }
    pub(crate) fn actor107Attack61(&self, actor: i32) {
        self.directFinish(actor, 85);
    }
    pub(crate) fn twoMotionFinish(&self, actor: i32, first: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginFinish(actor, first, 0, 0);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, first + 1, 0);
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
                        self.endFinish(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor14Attack61(&self, actor: i32) {
        self.twoMotionFinish(actor, 141);
    }
    pub(crate) fn actor54Attack61(&self, actor: i32) {
        self.twoMotionFinish(actor, 87);
    }
    pub(crate) fn fallingFinish(&self, actor: i32, first: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginFinish(actor, first, 0, 0);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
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
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.updateFall(actor) == 1 {
                        self.playMotion(actor, first + 3, 0);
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
                        self.endFinish(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor04Attack61(&self, actor: i32) {
        self.fallingFinish(actor, 141);
    }
    pub(crate) fn actor50Attack61(&self, actor: i32) {
        self.fallingFinish(actor, 166);
    }
    pub(crate) fn airborneFinish(&self, actor: i32, first: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginFinish(actor, first, 0, 1);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.playMotion(actor, first + 1, 8);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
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
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.updateFall(actor) == 1 {
                        self.playMotion(actor, first + 4, 0);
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
                4 => {
                    if !(self.motionEnded(actor) != 0) {
                        self.endFinish(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor05Attack61(&self, actor: i32) {
        self.airborneFinish(actor, 142);
    }
    pub(crate) fn actor101Attack61(&self, actor: i32) {
        self.airborneFinish(actor, 167);
    }
    pub(crate) fn timedFinish(
        &self,
        actor: i32,
        first: i32,
        hold: i32,
        last: i32,
        blend: i32,
        release: i32,
    ) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 0x400000000000);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, first, 0);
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
                    self.playMotion(actor, hold, 0);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x4000000000000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        }) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if (({
                    let place = actor + field::Actor_actionTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0)
                    || ((release != 0)
                        && !((self.u32(actor + field::Actor_inputFlags) & 1024) != 0))
                {
                    self.playMotion(actor, last, 0);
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
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, blend, blend);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor06Attack61(&self, actor: i32) {
        self.timedFinish(actor, 142, 147, 141, 8, 1);
    }
    pub(crate) fn actor102Attack61(&self, actor: i32) {
        self.timedFinish(actor, 92, 18, 91, 4, 0);
    }
    pub(crate) fn actor30Attack61(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 9);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 16 | 4);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 88, 2);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 35 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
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
                    if self.motionEnded(actor) != 0 {
                        self.returnToIdle(actor, 9);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor30Attack53(&self, actor: i32) {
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
                self.playMotion(actor, 87, 0);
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
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor102Attack56(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 93, 0);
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
                    self.playMotion(actor, 87, 0);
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
    pub(crate) fn actor19Attack61(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if (self.f32(actor + field::Actor_health) as i32)
                    > ((self.f32(actor + field::Actor_maxHealth) * 0.30000001192092896f32) as i32)
                {
                    self.blendToIdle(actor, 0, 0);
                    return;
                }
                self.setActorMode(actor, 9);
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
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x2769,
                        6,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 90, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 91, 0);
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
    pub(crate) fn actor50Attack53(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginFinish(actor, 170, 0, 0);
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
                        self.playMotion(actor, 171, 0);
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
                        self.playMotion(actor, 175, 4);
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
                        self.endFinish(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor51Attack53(&self, actor: i32) {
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
                    self.playMotion(actor, 89, 6);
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
                        self.playMotion(actor, 90, 0);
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
                        self.endFinish(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor104Attack65(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 84, 0);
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
                self.put_i8(actor + field::Actor_followUpStep, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 85, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => match self.updateFall(actor) {
                1 => {
                    self.stopFall(actor);
                    self.blendToIdle(actor, 0, 0);
                }
                2 => {
                    self.setActorAction(actor, 25);
                }
                _ => {}
            },
            _ => {}
        }
    }
    pub(crate) fn pairedSingleAttack(&self, actor: i32, first: i32, second: i32, crouch: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_singleMotion, first as i16);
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
                    self.put_i16(actor + field::Actor_singleMotion, second as i16);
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
                    if crouch != 0 {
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
                    } else {
                        self.blendToIdle(actor, 0, 0);
                    }
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor109Attack52(&self, actor: i32) {
        self.pairedSingleAttack(actor, 85, 86, 0);
    }
    pub(crate) fn actor101Attack52(&self, actor: i32) {
        self.pairedSingleAttack(actor, 94, 166, 1);
    }
}
