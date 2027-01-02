use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor01StrikeTarget(&self, actor: i32) -> i32 {
        let mut other: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut fallback: i32 = 0;
        let count: i32 = self.i16(data::hitboxCount) as i32;
        let list: i32 = self.i32(data::hitboxes);
        let radius: f32 = 500.0f32 + self.f32((actor + 80) + field::Actor_radius);
        let mut i: i32 = 0;
        'cycle1: while i < count {
            other = self.i32(list + i * 4);
            if (!(other != 0) || ((self.i16(other + field::Actor_id) as i32) < 1000))
                || ((self.i16(other + field::Actor_id) as i32) > 9999)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.u64(other + field::Actor_actionFlags) & 0x1c020) != 0)
                || ((self.u64(other + field::Actor_statusFlags) & 0x800000) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                as f32)
                .abs()
                > 200.0f32
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dx = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
            dz = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
            distance = (dx * dx) + (dz * dz);
            limit = radius + self.f32((other + 80) + field::Actor_radius);
            if distance > (limit * limit) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u64(other + field::Actor_actionFlags) & 0x20000000400) != 0) {
                return other;
            }
            fallback = other;
            i = i.wrapping_add(1);
        }
        fallback
    }
    pub(crate) fn actor05StrikeTarget(&self, actor: i32) -> i32 {
        let mut other: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut fallback: i32 = 0;
        let count: i32 = self.i16(data::hitboxCount) as i32;
        let list: i32 = self.i32(data::hitboxes);
        let radius: f32 = 500.0f32 + self.f32((actor + 80) + field::Actor_radius);
        let mut i: i32 = 0;
        'cycle1: while i < count {
            other = self.i32(list + i * 4);
            if (!(other != 0) || ((self.i16(other + field::Actor_id) as i32) < 1000))
                || ((self.i16(other + field::Actor_id) as i32) > 9999)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.u64(other + field::Actor_actionFlags) & 0x1c020) != 0)
                || ((self.u64(other + field::Actor_statusFlags) & 0x800000) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                as f32)
                .abs()
                > 200.0f32
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dx = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
            dz = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
            distance = (dx * dx) + (dz * dz);
            limit = radius + self.f32((other + 80) + field::Actor_radius);
            if distance > (limit * limit) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u64(other + field::Actor_actionFlags) & 0x20000000400) != 0) {
                return other;
            }
            fallback = other;
            i = i.wrapping_add(1);
        }
        fallback
    }
    pub(crate) fn actor101StrikeTarget(&self, actor: i32) -> i32 {
        let mut other: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut fallback: i32 = 0;
        let count: i32 = self.i16(data::hitboxCount) as i32;
        let list: i32 = self.i32(data::hitboxes);
        let radius: f32 = 500.0f32 + self.f32((actor + 80) + field::Actor_radius);
        let mut i: i32 = 0;
        'cycle1: while i < count {
            other = self.i32(list + i * 4);
            if (!(other != 0) || ((self.i16(other + field::Actor_id) as i32) < 1000))
                || ((self.i16(other + field::Actor_id) as i32) > 9999)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.u64(other + field::Actor_actionFlags) & 0x1c020) != 0)
                || ((self.u64(other + field::Actor_statusFlags) & 0x800000) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                as f32)
                .abs()
                > 200.0f32
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dx = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
            dz = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
            distance = (dx * dx) + (dz * dz);
            limit = radius + self.f32((other + 80) + field::Actor_radius);
            if distance > (limit * limit) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u64(other + field::Actor_actionFlags) & 0x20000000400) != 0) {
                return other;
            }
            fallback = other;
            i = i.wrapping_add(1);
        }
        fallback
    }
    pub(crate) fn actor01ChainStrike(&self, actor: i32) {
        let locals = self.locals(16);
        let windows = locals.at(0);
        let mut target: i32 = 0;
        self.memset(windows, 0, 12);
        self.put_i16(windows + 0, 30);
        self.put_i16(windows + 2, 28);
        self.put_i16(windows + 4, 26);
        self.put_i16(windows + 6, 26);
        self.put_i16(windows + 8, 24);
        self.put_i16(windows + 10, 0);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_i16(actor + field::Actor_stance, 0);
                self.playMotion(actor, 141, 2);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i32(actor + field::Actor_victim, 0);
                self.put_i16(actor + field::Actor_strikeIndex, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x200000000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 141 + 1, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 80.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.8199999928474426f32);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(actor + field::Actor_actionStep, 3);
                    self.setupWeaponHit(
                        actor, 0, 5, 15, 19, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 641, 10.0f32,
                        10,
                    );
                }
            }
            2 => {
                self.put_i16(actor + field::Actor_attackTimer, 2);
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 141 + 1, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x200000000);
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 80.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.8199999928474426f32);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.setupWeaponHit(
                        actor, 0, 5, 15, 19, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0x20281,
                        10.0f32, 10,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 512);
                    };
                }
            }
            3 => {
                if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5)
                    && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 11)
                {
                    self.moveActorForward(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        if self.f32(actor + field::Actor_slideSpeed) > 45.0f32 {
                            45.0f32
                        } else {
                            self.f32(actor + field::Actor_slideSpeed)
                        },
                    );
                    {
                        let place = actor + field::Actor_slideSpeed;
                        self.put_f32(
                            place,
                            self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                        );
                    };
                }
                if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 7)
                    && (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        <= ((self
                            .i16(windows + (self.i16(actor + field::Actor_strikeIndex) as i32) * 2)
                            as i32)
                            / 2))
                {
                    if ((self.u16(data::jumpRules) as i32) & 512) != 0 {
                        self.put_i16(actor + field::Actor_actionSubstep, 1);
                    } else if ((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                        && !(self.i16(actor + field::Actor_actionSubstep) != 0)
                    {
                        self.put_i16(actor + field::Actor_actionSubstep, 1);
                    }
                } else if !(self.i16(actor + field::Actor_actionSubstep) != 0)
                    && ((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                {
                    self.put_i16(actor + field::Actor_actionSubstep, 2);
                }
                self.put_i16(actor + field::Actor_attackTimer, 2);
                if self.motionEnded(actor) != 0 {
                    self.put_i32(actor + field::Actor_target, 0);
                    if ((({
                        let place = actor + field::Actor_strikeIndex;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        < 5)
                        && ((self.i16(actor + field::Actor_actionSubstep) as i32) == 1))
                        && ((self.u64(actor + field::Actor_statusFlags) & 0x200000000) != 0)
                    {
                        if {
                            target = self.actor01StrikeTarget(actor);
                            target
                        } != 0
                        {
                            self.put_i32(actor + field::Actor_target, target);
                            self.setActorYaw(
                                actor,
                                self.bearing(
                                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                                        - self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_x,
                                        ),
                                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                                        - self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_z,
                                        ),
                                ),
                            );
                        }
                    }
                    if self.i32(actor + field::Actor_target) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    } else {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if self.i32(actor + field::Actor_victim) != 0 {
                                5
                            } else {
                                4
                            }) as i16,
                        );
                    }
                }
            }
            4 => {
                if self.motionEnded(actor) != 0 {
                    self.clearWeaponHit(actor, 0);
                    self.playMotion(actor, 141 + 2, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!512) as u64));
                    };
                    self.put_i16(actor + field::Actor_actionStep, 7);
                }
            }
            5 => {
                if self.motionEnded(actor) != 0 {
                    self.clearWeaponHit(actor, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(actor + field::Actor_strikeDelay, 60.0f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            6 => {
                if {
                    let place = actor + field::Actor_strikeDelay;
                    let prior_value = self.f32(place);
                    let changed = self.put_f32(place, prior_value - 1.0f32);
                    changed
                } < 0.0f32
                {
                    self.playMotion(actor, 141 + 2, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            7 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor05ChainStrike(&self, actor: i32) {
        let locals = self.locals(16);
        let windows = locals.at(0);
        let mut target: i32 = 0;
        self.memset(windows, 0, 12);
        self.put_i16(windows + 0, 25);
        self.put_i16(windows + 2, 24);
        self.put_i16(windows + 4, 23);
        self.put_i16(windows + 6, 22);
        self.put_i16(windows + 8, 21);
        self.put_i16(windows + 10, 0);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_i16(actor + field::Actor_stance, 0);
                self.playMotion(actor, 166, 2);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i32(actor + field::Actor_victim, 0);
                self.put_i16(actor + field::Actor_strikeIndex, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x200000000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 166 + 1, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 80.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.8199999928474426f32);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(actor + field::Actor_actionStep, 3);
                    self.setupWeaponHit(
                        actor, 0, 5, 15, 19, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 641, 10.0f32,
                        10,
                    );
                }
            }
            2 => {
                self.put_i16(actor + field::Actor_attackTimer, 2);
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 166 + 1, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x200000000);
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 80.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.8199999928474426f32);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.setupWeaponHit(
                        actor, 0, 5, 15, 19, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0x20281,
                        10.0f32, 10,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 512);
                    };
                }
            }
            3 => {
                if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5)
                    && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 11)
                {
                    self.moveActorForward(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        if self.f32(actor + field::Actor_slideSpeed) > 45.0f32 {
                            45.0f32
                        } else {
                            self.f32(actor + field::Actor_slideSpeed)
                        },
                    );
                    {
                        let place = actor + field::Actor_slideSpeed;
                        self.put_f32(
                            place,
                            self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                        );
                    };
                }
                if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 7)
                    && (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        <= ((self
                            .i16(windows + (self.i16(actor + field::Actor_strikeIndex) as i32) * 2)
                            as i32)
                            / 2))
                {
                    if ((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                        && !(self.i16(actor + field::Actor_actionSubstep) != 0)
                    {
                        self.put_i16(actor + field::Actor_actionSubstep, 1);
                    }
                } else if !(self.i16(actor + field::Actor_actionSubstep) != 0)
                    && ((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                {
                    self.put_i16(actor + field::Actor_actionSubstep, 2);
                }
                self.put_i16(actor + field::Actor_attackTimer, 2);
                if self.motionEnded(actor) != 0 {
                    self.put_i32(actor + field::Actor_target, 0);
                    if ((({
                        let place = actor + field::Actor_strikeIndex;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        < 5)
                        && ((self.i16(actor + field::Actor_actionSubstep) as i32) == 1))
                        && ((self.u64(actor + field::Actor_statusFlags) & 0x200000000) != 0)
                    {
                        if {
                            target = self.actor05StrikeTarget(actor);
                            target
                        } != 0
                        {
                            self.put_i32(actor + field::Actor_target, target);
                            self.setActorYaw(
                                actor,
                                self.bearing(
                                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                                        - self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_x,
                                        ),
                                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                                        - self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_z,
                                        ),
                                ),
                            );
                        }
                    }
                    if self.i32(actor + field::Actor_target) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    } else {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if self.i32(actor + field::Actor_victim) != 0 {
                                5
                            } else {
                                4
                            }) as i16,
                        );
                    }
                }
            }
            4 => {
                if self.motionEnded(actor) != 0 {
                    self.clearWeaponHit(actor, 0);
                    self.playMotion(actor, 166 + 2, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!512) as u64));
                    };
                    self.put_i16(actor + field::Actor_actionStep, 7);
                }
            }
            5 => {
                if self.motionEnded(actor) != 0 {
                    self.clearWeaponHit(actor, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(actor + field::Actor_strikeDelay, 60.0f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            6 => {
                if {
                    let place = actor + field::Actor_strikeDelay;
                    let prior_value = self.f32(place);
                    let changed = self.put_f32(place, prior_value - 1.0f32);
                    changed
                } < 0.0f32
                {
                    self.playMotion(actor, 166 + 2, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            7 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor101ChainStrike(&self, actor: i32) {
        let locals = self.locals(16);
        let windows = locals.at(0);
        let mut target: i32 = 0;
        self.memset(windows, 0, 12);
        self.put_i16(windows + 0, 25);
        self.put_i16(windows + 2, 24);
        self.put_i16(windows + 4, 23);
        self.put_i16(windows + 6, 22);
        self.put_i16(windows + 8, 21);
        self.put_i16(windows + 10, 0);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                self.put_u64(actor + field::Actor_actionFlags, 16);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_i16(actor + field::Actor_stance, 0);
                self.playMotion(actor, 166, 2);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i32(actor + field::Actor_victim, 0);
                self.put_i16(actor + field::Actor_strikeIndex, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x200000000);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 166 + 1, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 80.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.8199999928474426f32);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(actor + field::Actor_actionStep, 3);
                    self.setupWeaponHit(
                        actor, 0, 5, 15, 19, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 641, 10.0f32,
                        10,
                    );
                }
            }
            2 => {
                self.put_i16(actor + field::Actor_attackTimer, 2);
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 166 + 1, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x200000000);
                    };
                    self.put_f32(actor + field::Actor_slideSpeed, 80.0f32);
                    self.put_f32(actor + field::Actor_slideDecay, 0.8199999928474426f32);
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.setupWeaponHit(
                        actor, 0, 5, 15, 19, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0x20281,
                        10.0f32, 10,
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 512);
                    };
                }
            }
            3 => {
                if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5)
                    && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 11)
                {
                    self.moveActorForward(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        if self.f32(actor + field::Actor_slideSpeed) > 45.0f32 {
                            45.0f32
                        } else {
                            self.f32(actor + field::Actor_slideSpeed)
                        },
                    );
                    {
                        let place = actor + field::Actor_slideSpeed;
                        self.put_f32(
                            place,
                            self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                        );
                    };
                }
                if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 7)
                    && (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        <= ((self
                            .i16(windows + (self.i16(actor + field::Actor_strikeIndex) as i32) * 2)
                            as i32)
                            / 2))
                {
                    if ((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                        && !(self.i16(actor + field::Actor_actionSubstep) != 0)
                    {
                        self.put_i16(actor + field::Actor_actionSubstep, 1);
                    }
                } else if !(self.i16(actor + field::Actor_actionSubstep) != 0)
                    && ((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                {
                    self.put_i16(actor + field::Actor_actionSubstep, 2);
                }
                self.put_i16(actor + field::Actor_attackTimer, 2);
                if self.motionEnded(actor) != 0 {
                    self.put_i32(actor + field::Actor_target, 0);
                    if ((({
                        let place = actor + field::Actor_strikeIndex;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        < 5)
                        && ((self.i16(actor + field::Actor_actionSubstep) as i32) == 1))
                        && ((self.u64(actor + field::Actor_statusFlags) & 0x200000000) != 0)
                    {
                        if {
                            target = self.actor101StrikeTarget(actor);
                            target
                        } != 0
                        {
                            self.put_i32(actor + field::Actor_target, target);
                            self.setActorYaw(
                                actor,
                                self.bearing(
                                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                                        - self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_x,
                                        ),
                                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                                        - self.f32(
                                            ((self.i32(actor + field::Actor_target) + 80)
                                                + field::Actor_collisionCenter)
                                                + field::Vec4_z,
                                        ),
                                ),
                            );
                        }
                    }
                    if self.i32(actor + field::Actor_target) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    } else {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            (if self.i32(actor + field::Actor_victim) != 0 {
                                5
                            } else {
                                4
                            }) as i16,
                        );
                    }
                }
            }
            4 => {
                if self.motionEnded(actor) != 0 {
                    self.clearWeaponHit(actor, 0);
                    self.playMotion(actor, 166 + 2, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!512) as u64));
                    };
                    self.put_i16(actor + field::Actor_actionStep, 7);
                }
            }
            5 => {
                if self.motionEnded(actor) != 0 {
                    self.clearWeaponHit(actor, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_f32(actor + field::Actor_strikeDelay, 60.0f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            6 => {
                if {
                    let place = actor + field::Actor_strikeDelay;
                    let prior_value = self.f32(place);
                    let changed = self.put_f32(place, prior_value - 1.0f32);
                    changed
                } < 0.0f32
                {
                    self.playMotion(actor, 166 + 2, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            7 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor01Struck(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut attacker: i32 = 0;
        let mut released: i32 = 0;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000000400);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    match self.i32(actor + field::Actor_motion) {
                        145 => motion = 141 + 3,
                        144 => motion = 141 + 4,
                        _ => {
                            motion = if (self.nextRandom() & 1) != 0 {
                                141 + 4
                            } else {
                                141 + 3
                            };
                        }
                    }
                    self.playPartnerMotion(actor, motion, 4);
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
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.playProfileSound(actor, 21);
                    self.playSoundAtActor(
                        (self.i16(self.i32(data::actorSounds) + (self.nextRandom() & 3) * 2) as u16)
                            as u32,
                        actor,
                    );
                }
                1 => {
                    attacker = self.i32(actor + field::Actor_attacker);
                    if (self.i32(attacker + field::Actor_action) != 109)
                        || ((self.i16(attacker + field::Actor_actionStep) as i32) >= 6)
                    {
                        released = 1;
                    } else {
                        released = 0
                    }
                    if !(released != 0) {
                        break 'cases1;
                    }
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        match self.randomBelow(2) {
                            1 => motion = 20,
                            2 => motion = 21,
                            _ => motion = 19,
                        }
                        self.playMotion(actor, motion, 4);
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0) {
                            self.playProfileSound(actor, 20);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x400000);
                            };
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        match self.randomBelow(2) {
                            1 => motion = 34,
                            2 => motion = 36,
                            _ => motion = 35,
                        }
                        self.playMotion(actor, motion, 4);
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    self.showActorDamage(actor);
                    self.playProfileSound(actor, 22);
                    if 0 != 0 {
                        self.stopFall(actor);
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
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                }
                2 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        if self.f32(actor + field::Actor_health) < 1.0f32 {
                            self.setActorAction(actor, 33);
                            self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                        } else {
                            self.put_u64(actor + field::Actor_actionFlags, 0x800400);
                            self.put_i16(actor + field::Actor_downMotion, 61);
                            self.put_i16(actor + field::Actor_riseMotion, 62);
                            self.put_i8(actor + field::Actor_knockdownPhase, 0);
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_downMotion) as i32,
                                0,
                            );
                            self.setKnockdownTimer(actor, 30);
                            self.put_i16(actor + field::Actor_actionSubstep, 0);
                            self.put_i16(actor + field::Actor_actionStep, 3);
                        }
                    }
                }
                3 => {
                    self.updateKnockdown(actor);
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 5, 5);
                    }
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor05Struck(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut attacker: i32 = 0;
        let mut released: i32 = 0;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000000400);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    match self.i32(actor + field::Actor_motion) {
                        170 => motion = 166 + 3,
                        169 => motion = 166 + 4,
                        _ => {
                            motion = if (self.nextRandom() & 1) != 0 {
                                166 + 4
                            } else {
                                166 + 3
                            };
                        }
                    }
                    self.playPartnerMotion(actor, motion, 4);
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
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.playProfileSound(actor, 21);
                    self.playSoundAtActor(
                        (self.i16(self.i32(data::actorSounds) + (self.nextRandom() & 3) * 2) as u16)
                            as u32,
                        actor,
                    );
                }
                1 => {
                    attacker = self.i32(actor + field::Actor_attacker);
                    if (self.i32(attacker + field::Actor_action) != 109)
                        || ((self.i16(attacker + field::Actor_actionStep) as i32) >= 6)
                    {
                        released = 1;
                    } else {
                        released = 0
                    }
                    if !(released != 0) {
                        break 'cases1;
                    }
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        match self.randomBelow(2) {
                            1 => motion = 20,
                            2 => motion = 21,
                            _ => motion = 19,
                        }
                        self.playMotion(actor, motion, 4);
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0) {
                            self.playProfileSound(actor, 20);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x400000);
                            };
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        match self.randomBelow(2) {
                            1 => motion = 34,
                            2 => motion = 36,
                            _ => motion = 35,
                        }
                        self.playMotion(actor, motion, 4);
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    self.showActorDamage(actor);
                    self.playProfileSound(actor, 22);
                    if 1 != 0 {
                        self.stopFall(actor);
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
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                }
                2 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        if self.f32(actor + field::Actor_health) < 1.0f32 {
                            self.setActorAction(actor, 33);
                            self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                        } else {
                            self.put_u64(actor + field::Actor_actionFlags, 0x800400);
                            self.put_i16(actor + field::Actor_downMotion, 61);
                            self.put_i16(actor + field::Actor_riseMotion, 62);
                            self.put_i8(actor + field::Actor_knockdownPhase, 0);
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_downMotion) as i32,
                                0,
                            );
                            self.setKnockdownTimer(actor, 60);
                            self.put_i16(actor + field::Actor_actionSubstep, 0);
                            self.put_i16(actor + field::Actor_actionStep, 3);
                        }
                    }
                }
                3 => {
                    self.updateKnockdown(actor);
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 5, 5);
                    }
                }
                _ => {}
            }
        }
    }
    pub(crate) fn actor101Struck(&self, actor: i32) {
        let mut motion: i32 = 0;
        let mut attacker: i32 = 0;
        let mut released: i32 = 0;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000000400);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    match self.i32(actor + field::Actor_motion) {
                        170 => motion = 166 + 3,
                        169 => motion = 166 + 4,
                        _ => {
                            motion = if (self.nextRandom() & 1) != 0 {
                                166 + 4
                            } else {
                                166 + 3
                            };
                        }
                    }
                    self.playPartnerMotion(actor, motion, 4);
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
                    self.put_i16(actor + field::Actor_fallStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.playProfileSound(actor, 21);
                    self.playSoundAtActor(
                        (self.i16(self.i32(data::actorSounds) + (self.nextRandom() & 3) * 2) as u16)
                            as u32,
                        actor,
                    );
                }
                1 => {
                    attacker = self.i32(actor + field::Actor_attacker);
                    if (self.i32(attacker + field::Actor_action) != 109)
                        || ((self.i16(attacker + field::Actor_actionStep) as i32) >= 6)
                    {
                        released = 1;
                    } else {
                        released = 0
                    }
                    if !(released != 0) {
                        break 'cases1;
                    }
                    if self.f32(actor + field::Actor_health) < 1.0f32 {
                        match self.randomBelow(2) {
                            1 => motion = 20,
                            2 => motion = 21,
                            _ => motion = 19,
                        }
                        self.playMotion(actor, motion, 4);
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0) {
                            self.playProfileSound(actor, 20);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x400000);
                            };
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else {
                        match self.randomBelow(2) {
                            1 => motion = 34,
                            2 => motion = 36,
                            _ => motion = 35,
                        }
                        self.playMotion(actor, motion, 4);
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    self.showActorDamage(actor);
                    self.playProfileSound(actor, 22);
                    if 0 != 0 {
                        self.stopFall(actor);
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
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                }
                2 => {
                    if self.updateFall(actor) == 1 {
                        self.stopFall(actor);
                        if self.f32(actor + field::Actor_health) < 1.0f32 {
                            self.setActorAction(actor, 33);
                            self.put_u64(actor + field::Actor_actionFlags, 0x8000);
                        } else {
                            self.put_u64(actor + field::Actor_actionFlags, 0x800400);
                            self.put_i16(actor + field::Actor_downMotion, 61);
                            self.put_i16(actor + field::Actor_riseMotion, 62);
                            self.put_i8(actor + field::Actor_knockdownPhase, 0);
                            self.playMotion(
                                actor,
                                self.i16(actor + field::Actor_downMotion) as i32,
                                0,
                            );
                            self.setKnockdownTimer(actor, 60);
                            self.put_i16(actor + field::Actor_actionSubstep, 0);
                            self.put_i16(actor + field::Actor_actionStep, 3);
                        }
                    }
                }
                3 => {
                    self.updateKnockdown(actor);
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 5, 5);
                    }
                }
                _ => {}
            }
        }
    }
}
