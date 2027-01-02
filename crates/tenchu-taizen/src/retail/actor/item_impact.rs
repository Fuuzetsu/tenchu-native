use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn finishShot10042(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 1024);
                };
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.clearHitVolume(item + field::HeldObject_hit, 0);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.markItemForRemoval(item);
    }
    pub(crate) fn finishShot10095(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.createEffect(
                    69,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    (item + 592) + field::HeldObject_direction,
                    0,
                    0,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
                self.markItemForRemoval(item);
            }
            _ => {}
        }
    }
    pub(crate) fn finishShot10092(&self, item: i32) {
        self.playImpactOnce(item, 49);
        self.markItemForRemoval(item);
    }
    pub(crate) fn endWeaponShot(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.markItemForRemoval(item);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
    }
    pub(crate) fn endChildShot(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.markItemForRemoval(item);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
    }
    pub(crate) fn finishShot10006(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.playImpact(
                    item,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    50,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
                self.markItemForRemoval(item);
            }
            _ => {}
        }
    }
    pub(crate) fn finishShot10088(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.playImpact(
                    item,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    50,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
                self.markItemForRemoval(item);
            }
            _ => {}
        }
    }
    pub(crate) fn playImpactOnce(&self, item: i32, effect: i32) {
        if !((self.u32(item + field::HeldObject_flags) & 0x80000) != 0) {
            self.playImpact(
                item,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                effect,
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 0x80000);
            };
            self.emitNoise(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                (1000 * 1000) as f32,
                2,
                7,
            );
        }
    }
    pub(crate) fn ricochetItem10050(&self, item: i32) {
        let mut phase: i32 = 0;
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.disableItemHit(item);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 | 2 | 3 => {
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    phase = (self.i16(item + field::HeldObject_shotIndex) as i32) % 4;
                    if (self.u32(data::gameFrame) & (((phase != 3) as i32) as u32)) != 0 {
                        break 'cases1;
                    }
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.playImpactOnce(item, 51);
                    self.markItemForRemoval(item);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn playImpact(&self, item: i32, position: i32, effect: i32) {
        self.playItemSound(item, 44, 3, 10);
        self.createEffect(effect, position, 0, 0, 0);
    }
    pub(crate) fn finishShot10089(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.setItemAction(item, data::blast10089);
            }
            _ => {}
        }
    }
    pub(crate) fn finishShot10090(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.setItemAction(item, data::blast10090);
            }
            _ => {}
        }
    }
    pub(crate) fn blast10090(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            9
                        } else {
                            11
                        }) as i16,
                    );
                    self.enableItemHit(item);
                    self.playBlast(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        65,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.markItemForRemoval(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        if !(self.nextItemHitPhase(item) != 0) {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                60.0f32,
                0,
            );
        }
    }
    pub(crate) fn blast10089(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x10026051,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        40.0f32,
                    );
                    self.advanceHitSerial(item);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            9
                        } else {
                            11
                        }) as i16,
                    );
                    self.enableItemHit(item);
                    self.playBlast(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        65,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.markItemForRemoval(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        if !(self.nextItemHitPhase(item) != 0) {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                120.0f32,
                0,
            );
        }
    }
    pub(crate) fn playBlast(&self, item: i32, position: i32, effect: i32) {
        self.addBlastSource(position, 15.0f32, 100.0f32, 13.0f32);
        self.shakeCameraAt(
            6.0f32,
            0.3499999940395355f32,
            1.0f32,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            50,
        );
        self.playItemSound(item, 61, 0, 10);
        self.createEffect(effect, position, 0, 0, 0);
        self.emitNoise(position, (2500 * 2500) as f32, 2, 7);
        {
            let place = (item + field::HeldObject_hit) + field::Hitbox_type;
            self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
        };
    }
    pub(crate) fn updateItem10019(&self, item: i32) {
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            self.put_i16(place, prior_value.wrapping_add(1));
            prior_value
        } as i32)
            == (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                6
            } else {
                8
            })
        {
            self.put_i32(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                0,
            );
            self.put_u32(
                (item + field::HeldObject_hit) + field::Hitbox_flags,
                0x22140,
            );
            {
                let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
            };
            self.put_f32(
                (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                0.0f32,
            );
            self.enableItemHit(item);
            self.playSoundAtActor(62, item);
            self.createEffect(59, 0, 0, item, 0);
        } else if (self.i16(item + field::HeldObject_timer) as i32)
            == ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                6
            } else {
                8
            }) + 150)
        {
            self.put_i16(item + field::HeldObject_step, 3);
            return;
        }
        if ((self.i16(item + field::HeldObject_timer) as i32)
            > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                6
            } else {
                8
            }))
            && ((self.i16(item + field::HeldObject_timer) as i32)
                < ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    6
                } else {
                    8
                }) + 150))
        {
            self.requestItemLoop(self.i32(data::itemLoops + 8), item);
            if !(self.nextItemHitPhase(item) != 0) {
                self.setHitVolume(
                    item + field::HeldObject_hit,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    100.0f32,
                    -200.0f32,
                    0,
                );
            }
        }
    }
    pub(crate) fn detonateItem10005(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x200000);
                    };
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x80000) as u32));
                    };
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x10027051,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        50.0f32,
                    );
                    self.playBlast(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        63,
                    );
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            8
                        } else {
                            10
                        }) as i16,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.setHitSphere(
                            item + field::HeldObject_hit,
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            150.0f32,
                            0,
                        );
                    }
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        < 0
                    {
                        self.markItemForRemoval(item);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn updateItem10005(&self, item: i32) {
        let locals = self.locals(16);
        let center = locals.at(0);
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            self.put_i16(place, prior_value.wrapping_sub(1));
            prior_value
        } as i32)
            < 0
        {
            if (!(self.randomBelow(10) != 0)
                && ((self.i8(item + field::HeldObject_mode) as i32) != 11))
                && ((self.i8(item + field::HeldObject_mode) as i32) != 12)
            {
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!0x80000) as u32));
                };
                self.preparePickup(item);
                self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
            } else {
                self.setItemAction(item, data::detonateItem10005);
                self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                return;
            }
        } else {
            if !(self.nextItemHitPhase(item) != 0) {
                self.zeroVector(center);
                self.setBodySphere(item + field::HeldObject_hit, 20.0f32, center);
            }
            if self.itemContactTarget(item) != 0 {
                self.setItemAction(item, data::detonateItem10005);
                self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                return;
            }
            self.requestItemLoop(self.i32(data::itemLoops + 4), item);
        }
    }
    pub(crate) fn updateItem10037(&self, item: i32) {
        if (self.u32(item + field::HeldObject_flags) & 0x4000) != 0 {
            self.disableItemHit(item);
            self.markItemForRemoval(item);
            self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
            return;
        }
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            self.put_i16(place, prior_value.wrapping_sub(1));
            prior_value
        } as i32)
            <= 0
        {
            self.disableItemHit(item);
        } else if !(self.nextItemHitPhase(item) != 0) {
            self.setHitVolume(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                200.0f32,
                -200.0f32,
                0,
            );
        }
    }
    pub(crate) fn holdItem10037(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let mut position: i32 = 0;
        let down = locals.at(0);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_f32(item + field::HeldObject_speed, 0.0f32);
                    self.put_i16(item + field::HeldObject_bounces, 0);
                    self.put_i16(item + field::HeldObject_timer, 90);
                    position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                    self.storeVector(position, (owner + 80) + field::Actor_collisionCenter);
                    self.zeroVector((item + 592) + field::HeldObject_direction);
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_f32(item + field::HeldObject_bounceSpeed, -4.0f32);
                    self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                    self.put_i8(item + field::HeldObject_mode, 0);
                    self.put_i16(item + field::HeldObject_timer, 30);
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!512) as u32));
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x22140,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        0.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        45.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        -200.0f32,
                    );
                    self.enableItemHit(item);
                    self.memset(down, 0, 16);
                    self.put_f32(down + 0, 0.0f32);
                    self.put_f32(down + 4, -1.0f32);
                    self.put_f32(down + 8, 0.0f32);
                    self.put_f32(down + 12, 0.0f32);
                    self.createEffect(
                        60,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        0,
                        0,
                        0,
                    );
                    self.playSoundAtActor(62, item);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            37
                        } else {
                            45
                        }) as i16,
                    );
                    self.put_i32(item + field::HeldObject_afterUpdate, data::updateItem10037);
                    self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                    self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if (self.i16(item + field::HeldObject_timer) as i32)
                        > ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            37
                        } else {
                            45
                        }) - 7)
                    {
                        break 'cases1;
                    }
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x10000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.horizontalVelocity(item);
                    self.updateThrownItem(item);
                    self.drawItem(item);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn ricochetItem10061(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.createEffect(
                    66,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    0,
                    0,
                    0,
                );
                self.shakeCameraAt(
                    6.0f32,
                    0.3499999940395355f32,
                    1.0f32,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    50,
                );
                self.playItemSound(item, 61, 0, 10);
                self.addBlastSource(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    15.0f32,
                    100.0f32,
                    13.0f32,
                );
                self.emitNoise(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    (2500 * 2500) as f32,
                    2,
                    7,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
                };
                self.put_i16(item + field::HeldObject_timer, 5);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            <= 0
        {
            self.markItemForRemoval(item);
            return;
        }
        if !(self.nextItemHitPhase(item) != 0) {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                150.0f32,
                0,
            );
        }
    }
}
