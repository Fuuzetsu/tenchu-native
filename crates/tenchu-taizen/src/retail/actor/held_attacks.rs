use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn releaseWeaponShot(&self, actor: i32) {
        let locals = self.locals(16);
        let mut equipment: i32 = 0;
        let direction = locals.at(0);
        equipment = self.i32(actor + field::Actor_otherEquipment);
        self.subtractVector(
            direction,
            ((equipment + field::ActorEquipment_trail)
                + (((self.i16(equipment + field::ActorEquipment_frame) as i32) - 1) & 7) * 32)
                + field::BladeSegment_end,
            ((equipment + field::ActorEquipment_trail)
                + (((self.i16(equipment + field::ActorEquipment_frame) as i32) - 1) & 7) * 32)
                + field::BladeSegment_start,
        );
        self.normalizeInPlace(direction);
        self.launchHeldObject(self.i32(actor + field::Actor_heldObject), direction);
        self.createEffect(98, 0, 0, actor, 0);
        self.put_i32(
            actor + field::Actor_heldObject,
            self.createHeldObject(
                actor,
                0x2771,
                0,
                7,
                self.i32(actor + field::Actor_action) as i16,
            ),
        );
        {
            let place = actor + field::Actor_motionEvents;
            self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
        };
    }
    pub(crate) fn actor104Attack55(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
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
                    self.drawWeapon(actor);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2771,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.releaseWeaponShot(actor);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor104Attack54(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 9);
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 90, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.drawWeapon(actor);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2771,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.releaseWeaponShot(actor);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor08ReverseAttack(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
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
                    self.drawWeapon(actor);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2771,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.releaseWeaponShot(actor);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor08Attack58(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 9);
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 90, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.drawWeapon(actor);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2771,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.releaseWeaponShot(actor);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn useItem10018(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(
                    actor,
                    123,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x2722,
                        self.i16(actor + field::Actor_itemJoint) as i32,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                {
                    let place = self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x8000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 124, 0);
                    {
                        let place =
                            self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                    };
                    self.playSoundAtActor(65, actor);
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
    pub(crate) fn useItem10015(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(
                    actor,
                    123,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x271f,
                        self.i16(actor + field::Actor_itemJoint) as i32,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                {
                    let place = self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x8000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 124, 0);
                    {
                        let place =
                            self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                    };
                    self.playSoundAtActor(65, actor);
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
    pub(crate) fn useItem10008(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(
                    actor,
                    123,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x2718,
                        self.i16(actor + field::Actor_itemJoint) as i32,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                {
                    let place = self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x8000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 124, 0);
                    {
                        let place =
                            self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                    };
                    self.playSoundAtActor(65, actor);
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
    pub(crate) fn useItem10053(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(
                    actor,
                    123,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x2745,
                        self.i16(actor + field::Actor_itemJoint) as i32,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                {
                    let place = self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x8000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 124, 0);
                    {
                        let place =
                            self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                    };
                    self.playSoundAtActor(65, actor);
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
    pub(crate) fn weaponVolley(&self, actor: i32, motion: i32, effect: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 9);
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.drawWeapon(actor);
                    self.put_i16(actor + field::Actor_killFrame, 0);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.playMotion(actor, motion, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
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
                2 => {
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2771,
                            0,
                            5,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    {
                        let place = actor + field::Actor_motionEvents;
                        self.put_i8(place, ((self.i8(place) as i32) | 1) as i8);
                    };
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        self.i16(actor + field::Actor_actionTimer).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_repeatShot, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if (((self.i16(actor + field::Actor_actionTimer) as i32) <= 5)
                        && (((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0))
                        && ((self.u32(actor + field::Actor_pressed) & 1) != 0)
                    {
                        self.put_i16(actor + field::Actor_repeatShot, 1);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                        };
                    }
                    if self.motionEnded(actor) != 0 {
                        if (self.i16(actor + field::Actor_repeatShot) as i32) == 1 {
                            self.playMotion(actor, motion + 1, 0);
                            self.aimHeldShot(
                                self.i32(actor + field::Actor_heldObject),
                                3.1415927410125732f32 / 4.0f32,
                                3.1415927410125732f32 / 6.0f32,
                            );
                            self.put_i32(actor + field::Actor_heldObject, 0);
                            self.createEffect(effect, 0, 0, actor, 0);
                            self.put_i32(
                                actor + field::Actor_heldObject,
                                self.createHeldObject(
                                    actor,
                                    0x2771,
                                    0,
                                    5,
                                    self.i32(actor + field::Actor_action) as i16,
                                ),
                            );
                            self.put_i16(actor + field::Actor_repeatShot, 0);
                            self.put_i16(
                                actor + field::Actor_actionTimer,
                                self.i16(actor + field::Actor_actionTimer).wrapping_add(1),
                            );
                        } else {
                            self.playMotion(actor, motion + 2, 0);
                            self.aimHeldShot(
                                self.i32(actor + field::Actor_heldObject),
                                3.1415927410125732f32 / 4.0f32,
                                3.1415927410125732f32 / 6.0f32,
                            );
                            self.put_i32(actor + field::Actor_heldObject, 0);
                            self.createEffect(effect, 0, 0, actor, 0);
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        }
                    }
                    break 'cases1;
                }
                4 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor11Special53(&self, actor: i32) {
        self.weaponVolley(actor, 145, 104);
    }
    pub(crate) fn actor31Special(&self, actor: i32) {
        self.weaponVolley(actor, 84, 105);
    }
    pub(crate) fn aimedWeaponShot(&self, actor: i32, first: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 9);
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, first, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.drawWeapon(actor);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2771,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 88, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.aimHeldShot(
                            self.i32(actor + field::Actor_heldObject),
                            3.1415927410125732f32 / 4.0f32,
                            3.1415927410125732f32 / 6.0f32,
                        );
                        self.createEffect(98, 0, 0, actor, 0);
                        self.put_i32(
                            actor + field::Actor_heldObject,
                            self.createHeldObject(
                                actor,
                                0x2771,
                                0,
                                7,
                                self.i32(actor + field::Actor_action) as i16,
                            ),
                        );
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                        };
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 91, 0);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.turnTowardTarget(actor);
    }
    pub(crate) fn actor104Attack53(&self, actor: i32) {
        self.aimedWeaponShot(actor, 93);
    }
    pub(crate) fn actor08Attack61(&self, actor: i32) {
        self.aimedWeaponShot(actor, 87);
    }
    pub(crate) fn volleyAttack(&self, actor: i32, motion: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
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
                    self.drawWeapon(actor);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.startVolley10098(actor, self.i32(actor + field::Actor_action) as i16),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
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
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 0, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor104Attack56(&self, actor: i32) {
        self.volleyAttack(actor, 92);
    }
    pub(crate) fn actor08Attack56(&self, actor: i32) {
        self.volleyAttack(actor, 86);
    }
}
