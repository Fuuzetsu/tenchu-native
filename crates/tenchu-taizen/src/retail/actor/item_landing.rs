use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setTossDirection(&self, item: i32, yaw: f32) {
        self.put_f32(
            ((item + 592) + field::HeldObject_direction) + field::Vec4_x,
            -self.angleSin(yaw) * 2.0f32,
        );
        self.put_f32(
            ((item + 592) + field::HeldObject_direction) + field::Vec4_z,
            -self.angleCos(yaw) * 2.0f32,
        );
        self.put_f32(
            ((item + 592) + field::HeldObject_direction) + field::Vec4_y,
            self.put_f32(
                ((item + 592) + field::HeldObject_direction) + field::Vec4_w,
                0.0f32,
            ),
        );
        self.normalizeInPlace((item + 592) + field::HeldObject_direction);
    }
    pub(crate) fn throwStandardItem(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                yaw = self.addYaw(
                    self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                    -160.0f32 * 0.01745329238474369f32,
                );
                self.setTossDirection(item, yaw);
                self.put_f32(
                    item + field::HeldObject_speed,
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        16.799999237060547f32
                    } else {
                        14.0f32
                    },
                );
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 8.0f32);
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                self.put_f32(item + field::HeldObject_drag, 0.0f32);
                self.put_i16(item + field::HeldObject_bounces, 0);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.launchVelocity(item, owner + field::Actor_position, 0);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn landItem10005(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
                    };
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!512) as u32));
                    };
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        5.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        -10.0f32,
                    );
                    if !({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } != 0)
                    {
                        self.put_f32(
                            item + field::HeldObject_bounceSpeed,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                -9.600000381469727f32
                            } else {
                                -8.0f32
                            },
                        );
                    }
                    if (self.i16(item + field::HeldObject_bounces) as i32) > 4 {
                        self.put_i16(item + field::HeldObject_step, 2);
                        self.drawItem(item);
                        self.itemPending(item);
                        return;
                    }
                    self.put_f32(item + field::HeldObject_speed, 4.0f32);
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        self.f32(item + field::HeldObject_bounceSpeed),
                    );
                    {
                        let place = item + field::HeldObject_bounceSpeed;
                        self.put_f32(place, self.f32(place) * 0.6000000238418579f32);
                    };
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                2 | 3 => {
                    if self.checkItemGround(item) == 2 {
                        self.setItemAction(item, data::throwItem10005);
                        self.put_i8(item + field::HeldObject_mode, 10);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!4) as u32));
                        };
                    }
                    self.drawItem(item);
                    self.itemPending(item);
                    return;
                }
                _ => {
                    self.horizontalVelocity(item);
                    self.updateThrownItem(item);
                    self.drawItem(item);
                    self.itemReady(item);
                    break 'cases1;
                }
            }
            break;
        }
    }
    pub(crate) fn monitorItem10059(&self, item: i32) {
        if (self.i16(item + field::HeldObject_timer) as i32) > 0 {
            self.put_i16(
                item + field::HeldObject_timer,
                self.i16(item + field::HeldObject_timer).wrapping_sub(1),
            );
        } else if self.tryItem10059Effect(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
        ) != 0
        {
            self.markItemForRemoval(item);
        }
    }
    pub(crate) fn throwItem10059(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(
                    item + field::HeldObject_speed,
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        14.399999618530273f32
                    } else {
                        12.0f32
                    },
                );
                yaw = self.addYaw(
                    self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                    3.0f32 * 0.01745329238474369f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    self.addYaw(yaw, 1.5707963705062866f32),
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
                    0.0f32,
                );
                self.setTossDirection(item, yaw);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -9.0f32);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.put_i32(item + field::HeldObject_afterUpdate, data::monitorItem10059);
                self.put_i16(
                    item + field::HeldObject_timer,
                    ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        16
                    } else {
                        20
                    }) / 2) as i16,
                );
                self.put_i16(item + field::HeldObject_bounces, 0);
                self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                self.put_f32(item + field::HeldObject_bounceSpeed, -4.0f32);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.launchVelocity(item, (owner + 80) + field::Actor_collisionCenter, 1);
        self.updateThrownItem(item);
        self.drawItem(item);
    }
    pub(crate) fn landItem10059(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if !({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } != 0)
                    {
                        self.put_f32(item + field::HeldObject_bounceSpeed, -2.0f32);
                    }
                    if (self.i16(item + field::HeldObject_bounces) as i32) > 1 {
                        self.put_i16(item + field::HeldObject_step, 2);
                        self.drawItem(item);
                        return;
                    }
                    self.put_f32(
                        item + field::HeldObject_speed,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            4.800000190734863f32
                        } else {
                            4.0f32
                        },
                    );
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        self.f32(item + field::HeldObject_bounceSpeed),
                    );
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    {
                        let place = item + field::HeldObject_bounceSpeed;
                        self.put_f32(place, self.f32(place) * 0.6000000238418579f32);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                2 => {
                    self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                    self.put_i16(item + field::HeldObject_timer, 0);
                    self.preparePickup(item);
                    self.enableItemHit(item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.zeroVector(direction);
                        self.setPickupCylinder(item, direction);
                    }
                    self.drawItem(item);
                    return;
                }
                _ => {
                    self.horizontalVelocity(item);
                    self.updateThrownItem(item);
                    self.drawItem(item);
                    break 'cases1;
                }
            }
            break;
        }
    }
    pub(crate) fn tryItem10059Effect(&self, position: i32, rotation: i32) -> i32 {
        0
    }
    pub(crate) fn countTossBounces(&self, item: i32) {
        if !({
            let place = item + field::HeldObject_bounces;
            let prior_value = self.i16(place);
            self.put_i16(place, prior_value.wrapping_add(1));
            prior_value
        } != 0)
        {
            self.put_f32(
                item + field::HeldObject_bounceSpeed,
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    -4.800000190734863f32
                } else {
                    -4.0f32
                },
            );
        }
    }
    pub(crate) fn beginTossBounce(&self, item: i32) {
        self.put_f32(item + field::HeldObject_speed, 2.0f32);
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_y,
            self.f32(item + field::HeldObject_bounceSpeed),
        );
        {
            let place = item + field::HeldObject_bounceSpeed;
            self.put_f32(place, self.f32(place) * 0.6000000238418579f32);
        };
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
        self.put_i16(item + field::HeldObject_step, 1);
    }
    pub(crate) fn resumeToss(&self, item: i32, action: i32) {
        if self.checkItemGround(item) == 2 {
            self.setItemAction(item, action);
            self.put_i8(item + field::HeldObject_mode, 10);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!4) as u32));
            };
        }
        self.drawItem(item);
    }
    pub(crate) fn landItem10019(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.countTossBounces(item);
                    if (self.i16(item + field::HeldObject_bounces) as i32) < 4 {
                        self.beginTossBounce(item);
                    } else {
                        if (self.u32(item + field::HeldObject_flags) & 1024) != 0 {
                            self.enableItemHit(item);
                            self.preparePickup(item);
                            self.put_i16(item + field::HeldObject_step, 5);
                        } else {
                            self.put_i16(item + field::HeldObject_step, 2);
                        }
                        self.put_f32(item + field::HeldObject_speed, 0.0f32);
                        self.drawItem(item);
                        return;
                    }
                    break 'cases1;
                }
                1 => {
                    break 'cases1;
                }
                2 => {
                    self.resumeToss(item, data::throwItem10019);
                    return;
                }
                3 => {
                    self.disableItemHit(item);
                    self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                    self.put_i16(item + field::HeldObject_timer, 0);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            33
                        } else {
                            40
                        })
                    {
                        self.markItemForRemoval(item);
                    } else if ((self.i16(item + field::HeldObject_timer) as i32)
                        % (((self.i16(item + field::HeldObject_timer) as i32) / 10) + 1))
                        == 0
                    {
                        self.drawItem(item);
                    }
                    return;
                }
                5 => {
                    self.resumeToss(item, data::throwItem10019);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn landItem10016(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        let mut position: i32 = 0;
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.countTossBounces(item);
                if (self.i16(item + field::HeldObject_bounces) as i32) <= 1 {
                    self.beginTossBounce(item);
                } else {
                    self.put_i16(item + field::HeldObject_step, 2);
                    self.put_f32(item + field::HeldObject_speed, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            10
                        } else {
                            12
                        }) as i16,
                    );
                    self.drawItem(item);
                    return;
                }
            }
            1 => {}
            2 => {
                if ({
                    let place = item + field::HeldObject_timer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    <= 0
                {
                    self.memset(direction, 0, 16);
                    self.put_f32(direction + 0, 0.0f32);
                    self.put_f32(direction + 4, -1.0f32);
                    self.put_f32(direction + 8, 1.0f32);
                    self.put_f32(direction + 12, 0.0f32);
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x22440,
                    );
                    self.put_u16((item + field::HeldObject_hit) + field::Hitbox_group, 5);
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        0.0f32,
                    );
                    self.put_i16(item + field::HeldObject_timer, 8);
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.enableItemHit(item);
                    self.playSoundAtActor(67, item);
                    self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                }
                self.drawItem(item);
                return;
            }
            3 => {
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
                self.put_f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x,
                    -self.angleSin(self.f32(item + field::HeldObject_turnPerFrame)) * 210.0f32,
                );
                self.put_f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z,
                    -self.angleCos(self.f32(item + field::HeldObject_turnPerFrame)) * 210.0f32,
                );
                self.put_f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_y,
                    200.0f32,
                );
                position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                self.accumulateVector(
                    position,
                    (item + field::HeldObject_model) + field::ItemModel_position,
                );
                self.setHitVolume(
                    item + field::HeldObject_hit,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    200.0f32,
                    -400.0f32,
                    0,
                );
                self.put_f32(
                    item + field::HeldObject_turnPerFrame,
                    self.wrapAngle(
                        (3.1415927410125732f32 / 4.0f32)
                            + self.f32(item + field::HeldObject_turnPerFrame),
                    ),
                );
                return;
            }
            _ => {}
        }
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn landItem10017(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.countTossBounces(item);
                    if (self.i16(item + field::HeldObject_bounces) as i32) <= 1 {
                        self.beginTossBounce(item);
                    } else {
                        self.put_i16(item + field::HeldObject_step, 2);
                        self.put_f32(item + field::HeldObject_speed, 0.0f32);
                        self.put_i16(
                            item + field::HeldObject_timer,
                            ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                10
                            } else {
                                12
                            }) / 2) as i16,
                        );
                        self.drawItem(item);
                        return;
                    }
                    choice1 = 1;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        self.drawItem(item);
                        return;
                    } else {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x200000);
                        };
                        self.put_u32(
                            (item + field::HeldObject_hit) + field::Hitbox_flags,
                            0x22400,
                        );
                        self.put_f32(
                            (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                            7.0f32,
                        );
                        self.put_i16(
                            item + field::HeldObject_timer,
                            (((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                50
                            } else {
                                60
                            }) * 3)
                                / 2) as i16,
                        );
                        self.enableItemHit(item);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x8000);
                        };
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    return;
                }
                3 => {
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
                        self.advanceHitSerial(item);
                        self.setHitVolume(
                            item + field::HeldObject_hit,
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            60.0f32,
                            -80.0f32,
                            0,
                        );
                    }
                    return;
                }
                _ => {
                    self.horizontalVelocity(item);
                    self.updateThrownItem(item);
                    self.drawItem(item);
                    self.itemReady(item);
                    return;
                }
            }
            break;
        }
    }
    pub(crate) fn landItem10003(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                    5.0f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                    -10.0f32,
                );
                self.initPickupVolume(item);
                self.enableItemHit(item);
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
                self.put_i32(
                    ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_alternate,
                    data::drawItemAlternate,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
                    self.put_f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_z,
                        0.0f32,
                    ),
                );
                self.zeroVector((item + field::HeldObject_hit) + field::Hitbox_rotation);
                self.setItemRotation(
                    item + field::HeldObject_model,
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item,
                );
                {
                    let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                    self.put_u32(place, self.u32(place) & ((!0x100000) as u32));
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        if self.checkItemGround(item) == 2 {
            self.setItemAction(item, data::fallStageItem);
            self.put_i8(item + field::HeldObject_mode, 10);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!4) as u32));
            };
        }
        self.drawItem(item);
        self.itemPending(item);
        if !(self.nextItemHitPhase(item) != 0) {
            self.zeroVector(direction);
            self.setBodyCylinder(item + field::HeldObject_hit, 20.0f32, -10.0f32, direction);
        }
    }
    pub(crate) fn landStandardItem(&self, item: i32) {
        let locals = self.locals(16);
        let mut interval: i32 = 0;
        let direction = locals.at(0);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if !(self.i16(item + field::HeldObject_bounces) != 0) {
                        self.put_f32(item + field::HeldObject_bounceSpeed, -4.0f32);
                        self.put_i16(item + field::HeldObject_timer, 0);
                    }
                    if ({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        >= 3
                    {
                        self.put_f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_x,
                            0.0f32,
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_y;
                            self.put_f32(place, self.f32(place) - 2.0f32);
                        };
                        self.put_i16(item + field::HeldObject_step, 2);
                        break 'cases1;
                    }
                    self.put_f32(
                        item + field::HeldObject_bounceVelocity,
                        self.f32(item + field::HeldObject_bounceSpeed)
                            + (-2.0f32 * self.randomFraction()),
                    );
                    {
                        let place = item + field::HeldObject_bounceSpeed;
                        self.put_f32(place, self.f32(place) * 0.800000011920929f32);
                    };
                    self.put_f32(
                        item + field::HeldObject_speed,
                        0.800000011920929f32 + self.randomFraction(),
                    );
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        {
                            let place = item + field::HeldObject_speed;
                            self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                        };
                        {
                            let place = item + field::HeldObject_bounceVelocity;
                            self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                        };
                    }
                    self.put_f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        self.addYaw(
                            self.f32(
                                ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                    + field::Vec4_y,
                            ),
                            -3.1415927410125732f32 * self.randomFraction(),
                        ),
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_x,
                        self.f32(item + field::HeldObject_speed)
                            * -self.angleSin(self.f32(
                                ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                    + field::Vec4_y,
                            )),
                    );
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        self.f32(item + field::HeldObject_bounceVelocity),
                    );
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_z,
                        self.f32(item + field::HeldObject_speed)
                            * -self.angleSin(self.f32(
                                ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                    + field::Vec4_y,
                            )),
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
                        self.addYaw(
                            self.f32(
                                ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                    + field::Vec4_x,
                            ),
                            30.0f32 * 0.01745329238474369f32,
                        ),
                    );
                    {
                        let place = item + field::HeldObject_bounceVelocity;
                        self.put_f32(place, self.f32(place) + 0.5f32);
                    };
                    self.updateThrownItem(item);
                    break 'cases1;
                }
                2 => {
                    if !((self.u32(item + field::HeldObject_flags) & 0x10000) != 0) {
                        self.preparePickup(item);
                        self.enableItemHit(item);
                        self.put_f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_z,
                            0.0f32,
                        );
                        self.put_f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_x,
                            0.0f32,
                        );
                        self.setItemRotation(
                            item + field::HeldObject_model,
                            (item + field::HeldObject_hit) + field::Hitbox_rotation,
                            item,
                        );
                        self.put_i16(item + field::HeldObject_step, 4);
                    } else {
                        self.put_i16(item + field::HeldObject_step, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    break 'cases1;
                }
                4 => {
                    if self.checkItemGround(item) == 2 {
                        self.setItemAction(item, data::fallStageItem);
                        self.put_i8(item + field::HeldObject_mode, 10);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!4) as u32));
                        };
                    }
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.zeroVector(direction);
                        self.setPickupCylinder(item, direction);
                    }
                    self.drawItem(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(item + field::HeldObject_flags) & 0x10000) != 0 {
            if (self.i16(item + field::HeldObject_timer) as i32) >= 20 {
                self.markItemForRemoval(item);
                return;
            }
            interval = ((self.i16(item + field::HeldObject_timer) as i32) / 10) + 1;
        } else {
            interval = 1
        }
        self.rotateMatrixX(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            data::identityMatrix,
            self.f32(
                ((item + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_x,
            ),
        );
        self.rotateMatrixY(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            (item + field::HeldObject_model) + field::ItemModel_transform,
            self.f32(
                ((item + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_y,
            ),
        );
        self.translateMatrix(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            (item + field::HeldObject_model) + field::ItemModel_position,
        );
        self.transformItemModel(item + field::HeldObject_model);
        if (({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            self.put_i16(place, prior_value.wrapping_add(1));
            prior_value
        } as i32)
            % interval)
            == 0
        {
            self.drawItem(item);
        }
        self.itemReady(item);
    }
}
