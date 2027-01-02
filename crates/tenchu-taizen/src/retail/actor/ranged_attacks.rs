use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor79Throw(&self, actor: i32, repeat: i16) {
        let locals = self.locals(16);
        let chance = locals.at(0);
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
                    self.playMotion(actor, 85, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2770,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(actor + field::Actor_shotCount, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_shotTimer,
                        self.attackerDelay(actor) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnTowardTarget(actor);
                    if ({
                        let place = actor + field::Actor_shotTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.playMotion(actor, 86, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    self.turnTowardTarget(actor);
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.6000000238418579f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        self.put_i32(actor + field::Actor_heldObject, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        if (repeat as i32) == 1 {
                            self.memset(chance, 0, 8);
                            self.put_i16(chance + 0, 50);
                            self.put_i16(chance + 2, -1);
                            self.put_i16(chance + 4, -1);
                            self.put_i16(chance + 6, -1);
                            if self.randomBelow(100)
                                < (self.i16(
                                    chance + (self.i16(actor + field::Actor_shotCount) as i32) * 2,
                                ) as i32)
                            {
                                self.put_i32(
                                    actor + field::Actor_heldObject,
                                    self.createHeldObject(
                                        actor,
                                        0x2770,
                                        0,
                                        7,
                                        self.i32(actor + field::Actor_action) as i16,
                                    ),
                                );
                                self.put_i16(
                                    actor + field::Actor_shotCount,
                                    self.i16(actor + field::Actor_shotCount).wrapping_add(1),
                                );
                                self.put_i16(actor + field::Actor_actionStep, 3);
                                break 'cases1;
                            }
                        }
                        self.playMotion(actor, 87, 0);
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                    break 'cases1;
                }
                6 => {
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
    pub(crate) fn actor79Attack52(&self, actor: i32) {
        self.actor79Throw(actor, 0);
    }
    pub(crate) fn actor79Attack51(&self, actor: i32) {
        self.actor79Throw(actor, 1);
    }
    pub(crate) fn fireAimedShot(&self, actor: i32, motion: i32, effect: i32) {
        self.playMotion(actor, motion, 0);
        self.aimHeldShot(
            self.i32(actor + field::Actor_heldObject),
            45.0f32 * 0.01745329238474369f32,
            30.0f32 * 0.01745329238474369f32,
        );
        self.put_i32(actor + field::Actor_heldObject, 0);
        self.createEffect(effect, 0, 0, actor, 0);
    }
    pub(crate) fn actor81Shoot(&self, actor: i32, repeat: i16) {
        let locals = self.locals(16);
        let chance = locals.at(0);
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
                    self.put_i16(actor + field::Actor_shotCount, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(
                        actor + field::Actor_shotTimer,
                        self.attackerDelay(actor) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnTowardTarget(actor);
                    if ({
                        let place = actor + field::Actor_shotTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.playMotion(actor, 85, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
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
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        if (repeat as i32) == 1 {
                            self.memset(chance, 0, 8);
                            self.put_i16(chance + 0, 50);
                            self.put_i16(chance + 2, -1);
                            self.put_i16(chance + 4, -1);
                            self.put_i16(chance + 6, -1);
                            if self.randomBelow(100)
                                < (self.i16(
                                    chance + (self.i16(actor + field::Actor_shotCount) as i32) * 2,
                                ) as i32)
                            {
                                self.fireAimedShot(actor, 86, 106);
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
                                    actor + field::Actor_shotCount,
                                    self.i16(actor + field::Actor_shotCount).wrapping_add(1),
                                );
                            } else {
                                self.fireAimedShot(actor, 87, 106);
                                self.put_i16(actor + field::Actor_actionStep, 4);
                            }
                        } else {
                            self.fireAimedShot(actor, 87, 106);
                            self.put_i16(actor + field::Actor_actionStep, 4);
                        }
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
    }
    pub(crate) fn actor81Attack52(&self, actor: i32) {
        self.actor81Shoot(actor, 0);
    }
    pub(crate) fn actor81Attack51(&self, actor: i32) {
        self.actor81Shoot(actor, 1);
    }
    pub(crate) fn actor49SelectItem(&self, actor: i32) {
        let locals = self.locals(48);
        let items = locals.at(0);
        let mut count: i32 = 0;
        self.memset(items, 0, 36);
        self.put_i32(items + 0, 0x2711);
        self.put_i32(items + 4, 0x2714);
        self.put_i32(items + 8, 0x274f);
        self.put_i32(items + 12, 0x2715);
        self.put_i32(items + 16, 0x2723);
        self.put_i32(items + 20, 0x2716);
        self.put_i32(items + 24, 0x2713);
        self.put_i32(items + 28, 0x272f);
        self.put_i32(items + 32, 0x2742);
        count = (36 / 4) as i32;
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            self.turnTowardTarget(actor);
        }
        if !(self.tryActorCommand(actor, self.i32(items + (self.nextRandom() % count) * 4)) != 0) {
            self.returnToIdle(actor, 5);
        }
    }
    pub(crate) fn actor99SelectItem(&self, actor: i32) {
        let locals = self.locals(16);
        let items = locals.at(0);
        let mut count: i32 = 0;
        self.memset(items, 0, 4);
        self.put_i32(items + 0, 0x2749);
        count = (4 / 4) as i32;
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            if !(self.facePosition(
                actor,
                (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    0.20000000298023224f32 * 1.2000000476837158f32
                } else {
                    0.20000000298023224f32
                },
            ) != 0)
            {
                return;
            }
        }
        if !(self.tryActorCommand(actor, self.i32(items + (self.nextRandom() % count) * 4)) != 0) {
            self.returnToIdle(actor, 5);
        }
    }
    pub(crate) fn actor45SingleShot(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 84, 0);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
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
            }
            1 => {
                self.turnTowardTarget(actor);
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 86, 0);
                    self.aimHeldShot(
                        self.i32(actor + field::Actor_heldObject),
                        45.0f32 * 0.01745329238474369f32,
                        30.0f32 * 0.01745329238474369f32,
                    );
                    self.createEffect(105, 0, 0, actor, 0);
                    self.put_i32(actor + field::Actor_heldObject, 0);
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
    pub(crate) fn actor45Burst(&self, actor: i32) {
        let locals = self.locals(16);
        let chance = locals.at(0);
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
                    self.put_i16(actor + field::Actor_shotCount, 0);
                    self.put_i16(actor + field::Actor_shotTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(
                        actor + field::Actor_shotTimer,
                        self.attackerDelay(actor) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnTowardTarget(actor);
                    if ({
                        let place = actor + field::Actor_shotTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(actor, 84, 0);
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
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.memset(chance, 0, 14);
                        self.put_i16(chance + 0, 90);
                        self.put_i16(chance + 2, 80);
                        self.put_i16(chance + 4, 70);
                        self.put_i16(chance + 6, 50);
                        self.put_i16(chance + 8, 33);
                        self.put_i16(chance + 10, -1);
                        self.put_i16(chance + 12, -1);
                        if self.randomBelow(100)
                            < (self
                                .i16(chance + (self.i16(actor + field::Actor_shotCount) as i32) * 2)
                                as i32)
                        {
                            self.fireAimedShot(actor, 85, 105);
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
                                actor + field::Actor_shotCount,
                                self.i16(actor + field::Actor_shotCount).wrapping_add(1),
                            );
                        } else {
                            self.fireAimedShot(actor, 86, 105);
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
                        self.blendToIdle(actor, 8, 8);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor107Burst(&self, actor: i32) {
        let locals = self.locals(16);
        let chance = locals.at(0);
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
                    self.put_i16(actor + field::Actor_disguiseTimer, 0);
                    self.put_i16(actor + field::Actor_shotCount, 0);
                    self.put_i16(actor + field::Actor_shotTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(
                        actor + field::Actor_shotTimer,
                        self.attackerDelay(actor) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    self.turnTowardTarget(actor);
                    if ({
                        let place = actor + field::Actor_shotTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(actor, 89, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!0x800000) as u64));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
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
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.memset(chance, 0, 14);
                        self.put_i16(chance + 0, 90);
                        self.put_i16(chance + 2, 90);
                        self.put_i16(chance + 4, 80);
                        self.put_i16(chance + 6, 60);
                        self.put_i16(chance + 8, 50);
                        self.put_i16(chance + 10, -1);
                        self.put_i16(chance + 12, -1);
                        if self.randomBelow(100)
                            < (self
                                .i16(chance + (self.i16(actor + field::Actor_shotCount) as i32) * 2)
                                as i32)
                        {
                            self.fireAimedShot(actor, 90, 104);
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
                            self.put_i16(
                                actor + field::Actor_shotCount,
                                self.i16(actor + field::Actor_shotCount).wrapping_add(1),
                            );
                        } else {
                            self.fireAimedShot(actor, 91, 104);
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        }
                    }
                    break 'cases1;
                }
                5 => {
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
    pub(crate) fn releaseShot85(&self, actor: i32) {
        self.turnTowardTarget(actor);
        if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
            self.playSoundAtActor(53, actor);
            self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
            self.put_i32(actor + field::Actor_heldObject, 0);
            {
                let place = actor + field::Actor_motionEvents;
                self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
            };
            self.put_i16(
                actor + field::Actor_actionStep,
                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
            );
        }
    }
    pub(crate) fn actor63SingleShot(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut height: f32 = 0.0f32;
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
                    motion = 85;
                    if self.i32(actor + field::Actor_target) != 0 {
                        height = self.f32(
                            ((self.i32(actor + field::Actor_target) + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_y,
                        ) - self
                            .f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y);
                        if height < -150.0f32 {
                            motion = 86;
                        } else if height > 200.0f32 {
                            motion = 87;
                        }
                    }
                    self.playMotion(actor, motion, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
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
                    break 'cases1;
                }
                1 => {
                    self.releaseShot85(actor);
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
    pub(crate) fn actor63Burst(&self, actor: i32) {
        let locals = self.locals(16);
        let chance = locals.at(0);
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
                    self.playMotion(actor, 88, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_shotCount, 0);
                    self.put_i16(actor + field::Actor_shotTimer, 0);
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
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_shotTimer,
                        self.attackerDelay(actor) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnTowardTarget(actor);
                    if ({
                        let place = actor + field::Actor_shotTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.playMotion(actor, 89, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                4 => {
                    self.releaseShot85(actor);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.memset(chance, 0, 8);
                        self.put_i16(chance + 0, 50);
                        self.put_i16(chance + 2, 33);
                        self.put_i16(chance + 4, -1);
                        self.put_i16(chance + 6, -1);
                        if ({
                            let place = actor + field::Actor_shotTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                            changed
                        } as i32)
                            <= 0
                        {
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        }
                        if self.randomBelow(100)
                            < (self
                                .i16(chance + (self.i16(actor + field::Actor_shotCount) as i32) * 2)
                                as i32)
                        {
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
                            self.put_i16(
                                actor + field::Actor_shotCount,
                                self.i16(actor + field::Actor_shotCount).wrapping_add(1),
                            );
                            self.put_i16(actor + field::Actor_actionStep, 3);
                        } else {
                            self.blendToIdle(actor, 8, 8);
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor71Throw(&self, actor: i32) {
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
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(actor, 91, 0);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2769,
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
                    self.turnTowardTarget(actor);
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        self.playSoundAtActor(51, actor);
                        self.put_i8(
                            actor + field::Actor_objectCount,
                            self.i8(actor + field::Actor_objectCount).wrapping_sub(1),
                        );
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
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor70Special65(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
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
}
