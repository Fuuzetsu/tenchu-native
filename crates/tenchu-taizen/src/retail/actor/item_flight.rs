use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn ricochetThrownItem(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!512) as u32));
                };
                self.reflectItem(
                    item,
                    (item + 592) + field::HeldObject_direction,
                    item + field::HeldObject_contactNormal,
                );
                {
                    let place = item + field::HeldObject_speed;
                    self.put_f32(place, self.f32(place) * 0.4000000059604645f32);
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn ricochetDroppedItem(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!512) as u32));
                };
                self.reflectItem(
                    item,
                    (item + 592) + field::HeldObject_direction,
                    item + field::HeldObject_contactNormal,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.horizontalVelocity(item);
        self.updateDroppedItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn fallStageItem(&self, item: i32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                match self.i8(item + field::HeldObject_mode) as i32 {
                    10 => {
                        self.put_f32(item + field::HeldObject_speed, 0.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    }
                    _ => {
                        self.itemDirection(
                            item,
                            (item + 592) + field::HeldObject_direction,
                            self.addYaw(
                                self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                                5.0f32 * 0.01745329238474369f32,
                            ),
                        );
                        self.put_f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_y,
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        self.put_f32(
                            item + field::HeldObject_speed,
                            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                28.799999237060547f32
                            } else {
                                24.0f32
                            },
                        );
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                    }
                }
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.put_f32(item + field::HeldObject_bounceSpeed, -4.0f32);
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                self.put_f32(item + field::HeldObject_drag, 0.0f32);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.launchVelocity(item, owner + field::Actor_position, 1);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn settleItem(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if ({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        <= 0
                    {
                        self.preparePickup(item);
                        self.enableItemHit(item);
                        self.put_i16(item + field::HeldObject_step, 2);
                        self.drawItem(item);
                        return;
                    }
                    self.put_f32(
                        item + field::HeldObject_speed,
                        (self.randomFraction() * 1.5f32) + 4.0f32,
                    );
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        self.f32(item + field::HeldObject_bounceSpeed),
                    );
                    {
                        let place = item + field::HeldObject_bounceSpeed;
                        self.put_f32(
                            place,
                            self.f32(place)
                                * ((self.randomFraction() * 0.20000000298023224f32) + 0.5f32),
                        );
                    };
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        {
                            let place = item + field::HeldObject_speed;
                            self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                        };
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    break 'cases1;
                }
                2 | 3 => {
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
        self.horizontalVelocity(item);
        self.updateDroppedItem(item);
        self.drawItem(item);
    }
    pub(crate) fn launchDroppedItem(&self, item: i32) {
        let locals = self.locals(32);
        let center = locals.at(0);
        let mut yaw: f32 = 0.0f32;
        let mut owner: i32 = 0;
        let target = locals.at(16);
        self.defaultVector(center);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
                self.put_f32(item + field::HeldObject_bounceSpeed, -2.0f32);
                self.put_i16(item + field::HeldObject_bounces, 0);
                yaw = self.f32(item + field::HeldObject_dropYaw);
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
                match self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32 {
                    0x2714 => {
                        self.put_i16(item + field::HeldObject_bounces, 3);
                        return;
                    }
                    0x272f => {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 512);
                        };
                        self.put_f32(
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                            10.0f32,
                        );
                        self.put_f32(
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                            20.0f32,
                        );
                        self.clearHitVolume(item + field::HeldObject_hit, 0);
                        self.put_i32(item + field::HeldObject_attachedTo, 0);
                        self.put_i32(item + field::HeldObject_afterUpdate, data::monitorItem10031);
                        self.enableItemHit(item);
                    }
                    0x2715 => {
                        if (self.randomBelow(10) < 3)
                            || (((self.i8(item + field::HeldObject_mode) as i32) != 5)
                                && ((self.i8(item + field::HeldObject_mode) as i32) != 7))
                        {
                            self.armItem10005(item);
                            if !((self.u32(item + field::HeldObject_flags) & 0x80000) != 0) {
                                self.createEffect(62, 0, 0, item, 0);
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x80000);
                                };
                            }
                        } else {
                            {
                                let place = item + field::HeldObject_flags;
                                self.put_u32(place, self.u32(place) | 1024);
                            };
                            self.put_i16(item + field::HeldObject_bounces, 3);
                        }
                    }
                    0x2723 => {
                        if self.randomBelow(10) <= 2 {
                            self.put_i32(
                                item + field::HeldObject_afterUpdate,
                                data::updateItem10019,
                            );
                            self.put_i16(item + field::HeldObject_timer, 0);
                        } else {
                            {
                                let place = item + field::HeldObject_flags;
                                self.put_u32(place, self.u32(place) | 1024);
                            };
                            self.put_f32(
                                item + field::HeldObject_bounceSpeed,
                                -2.0f32 - self.randomFraction(),
                            );
                            self.put_i16(
                                item + field::HeldObject_bounces,
                                (1 + self.randomBelow(2)) as i16,
                            );
                        }
                    }
                    0x2719 => {
                        self.put_i32(item + field::HeldObject_attachedTo, 0);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!32) as u32));
                        };
                        self.enableNearbyItem(item);
                        self.put_i32(item + field::HeldObject_afterUpdate, data::spinItem);
                        self.put_f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_y,
                            self.f32(item + field::HeldObject_dropYaw),
                        );
                        self.setItemRotation(
                            item + field::HeldObject_model,
                            (item + field::HeldObject_hit) + field::Hitbox_rotation,
                            item,
                        );
                        self.put_f32(
                            item + field::HeldObject_bounceSpeed,
                            -2.0f32 - self.randomFraction(),
                        );
                    }
                    _ => {}
                }
                match self.i8(item + field::HeldObject_mode) as i32 {
                    5 => {
                        self.put_f32(item + field::HeldObject_speed, 3.0f32);
                        self.put_f32(
                            (item + field::HeldObject_velocity) + field::Vec4_y,
                            -8.0f32 - self.randomFraction(),
                        );
                    }
                    7 => {
                        self.put_f32(item + field::HeldObject_speed, 6.0f32);
                        self.put_f32(
                            (item + field::HeldObject_velocity) + field::Vec4_y,
                            -10.0f32 - self.randomFraction(),
                        );
                    }
                    _ => {
                        self.put_f32(item + field::HeldObject_speed, 4.0f32);
                        self.put_f32(
                            (item + field::HeldObject_velocity) + field::Vec4_y,
                            -9.0f32 - self.randomFraction(),
                        );
                    }
                }
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                    };
                    {
                        let place = (item + field::HeldObject_velocity) + field::Vec4_y;
                        self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                    };
                }
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => match self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32 {
                0x272f => {
                    if self.checkItem10031(item) != 0 {
                        return;
                    }
                }
                _ => {}
            },
            _ => {}
        }
        if (self.u32(item + field::HeldObject_flags) & 256) != 0 {
            self.horizontalVelocity(item);
        } else {
            owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
            self.defaultVector(target);
            self.put_f32(
                target + field::Vec4_x,
                self.f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x,
                ) + (self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_x)
                    * self.f32(item + field::HeldObject_speed)),
            );
            self.put_f32(
                target + field::Vec4_z,
                self.f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z,
                ) + (self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_z)
                    * self.f32(item + field::HeldObject_speed)),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_x,
                self.f32(target + field::Vec4_x)
                    - self.f32((owner + field::Actor_position) + field::Vec4_x),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_z,
                self.f32(target + field::Vec4_z)
                    - self.f32((owner + field::Actor_position) + field::Vec4_z),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_x,
                self.f32((owner + field::Actor_position) + field::Vec4_x),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_z,
                self.f32((owner + field::Actor_position) + field::Vec4_z),
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
        match self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32 {
            0x272f => {
                self.moveItem10031(item);
                self.put_f32(
                    item + field::HeldObject_turnPerFrame,
                    self.f32(item + field::HeldObject_gravity),
                );
                self.directionRotation(
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item + field::HeldObject_velocity,
                );
                self.zeroVector(center);
                self.setBodySphere(item + field::HeldObject_hit, 20.0f32, center);
            }
            _ => {
                self.updateDroppedItem(item);
            }
        }
        self.drawItem(item);
    }
    pub(crate) fn armItem10005(&self, item: i32) {
        let locals = self.locals(16);
        let center = locals.at(0);
        self.zeroVector(center);
        self.put_i32(item + field::HeldObject_afterUpdate, data::updateItem10005);
        self.put_i16(
            item + field::HeldObject_timer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                720.0f32
            } else {
                600.0f32
            }) as i16,
        );
        {
            let place = (item + field::HeldObject_hit) + field::Hitbox_type;
            self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
        };
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 512);
        };
        self.clearHitVolume(item + field::HeldObject_hit, 0);
        self.clearHitVolume(item + field::HeldObject_hit, 1);
        self.setBodySphere(item + field::HeldObject_hit, 20.0f32, center);
        self.put_f32(
            (item + field::HeldObject_hit) + field::Hitbox_attackPower,
            0.0f32,
        );
        self.enableItemHit(item);
    }
    pub(crate) fn accelerateItem(&self, item: i32) {
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) + self.f32(item + field::HeldObject_gravity),
            );
        };
        if {
            let place = item + field::HeldObject_speed;
            let changed = self.put_f32(
                place,
                self.f32(place)
                    - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        ((2.0f32 * self.f32(item + field::HeldObject_drag)) * 6.0f32) / 5.0f32
                    } else {
                        2.0f32 * self.f32(item + field::HeldObject_drag)
                    }),
            );
            changed
        } <= 0.0f32
        {
            self.put_f32(item + field::HeldObject_speed, 0.0f32);
        }
    }
    pub(crate) fn advanceItemPosition(&self, item: i32) -> i32 {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut contact: i32 = 0;
        self.defaultVector(position);
        contact = self.moveItem(
            item,
            item + field::HeldObject_velocity,
            position,
            item + field::HeldObject_contactNormal,
            item + field::HeldObject_flags,
        );
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        contact
    }
    pub(crate) fn updateThrownItem(&self, item: i32) {
        let contact: i32 = self.advanceItemPosition(item);
        if (contact & 2) != 0 {
            if (contact & 8) != 0 {
                self.setItemAction(
                    item,
                    self.i32(
                        self.i32(
                            (data::itemTypes
                                + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                    as i32)
                                    - 10000)
                                    * 12)
                                + field::ItemType_actions,
                        ) + 36,
                    ),
                );
            } else {
                self.setItemAction(
                    item,
                    self.i32(
                        self.i32(
                            (data::itemTypes
                                + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                    as i32)
                                    - 10000)
                                    * 12)
                                + field::ItemType_actions,
                        ) + 12,
                    ),
                );
            }
        } else if contact != 0 {
            if (contact & 4) != 0 {
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
            }
            self.setItemAction(
                item,
                self.i32(
                    self.i32(
                        (data::itemTypes
                            + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                as i32)
                                - 10000)
                                * 12)
                            + field::ItemType_actions,
                    ) + 8,
                ),
            );
        } else {
            self.accelerateItem(item);
        }
    }
    pub(crate) fn updateDroppedItem(&self, item: i32) {
        let contact: i32 = self.advanceItemPosition(item);
        if (contact & 16) != 0 {
            self.setItemAction(
                item,
                self.i32(
                    self.i32(
                        (data::itemTypes
                            + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                as i32)
                                - 10000)
                                * 12)
                            + field::ItemType_actions,
                    ) + 36,
                ),
            );
        } else if (contact & 8) != 0 {
            self.setItemAction(
                item,
                self.i32(
                    self.i32(
                        (data::itemTypes
                            + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                as i32)
                                - 10000)
                                * 12)
                            + field::ItemType_actions,
                    ) + 36,
                ),
            );
        } else if (contact & 2) != 0 {
            match self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32 {
                0x2715 | 0x2723 => {
                    if (self.u32(item + field::HeldObject_flags) & 1024) != 0 {
                        self.setItemAction(item, data::settleItem);
                    } else {
                        self.setItemAction(
                            item,
                            self.i32(
                                self.i32(
                                    (data::itemTypes
                                        + ((self
                                            .i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                            as i32)
                                            - 10000)
                                            * 12)
                                        + field::ItemType_actions,
                                ) + 24,
                            ),
                        );
                    }
                }
                _ => {
                    self.setItemAction(
                        item,
                        self.i32(
                            self.i32(
                                (data::itemTypes
                                    + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                        as i32)
                                        - 10000)
                                        * 12)
                                    + field::ItemType_actions,
                            ) + 24,
                        ),
                    );
                }
            }
        } else if contact != 0 {
            if (contact & 4) != 0 {
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
            }
            self.setItemAction(
                item,
                self.i32(
                    self.i32(
                        (data::itemTypes
                            + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                as i32)
                                - 10000)
                                * 12)
                            + field::ItemType_actions,
                    ) + 20,
                ),
            );
        } else {
            self.accelerateItem(item);
        }
    }
    pub(crate) fn reflectItem(&self, item: i32, direction: i32, normal: i32) -> f32 {
        let mut wall: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        if (self.f32(direction + field::Vec4_x) == 0.0f32)
            && (self.f32(direction + field::Vec4_z) == 0.0f32)
        {
            return 0.0f32;
        }
        if (self.f32(normal + field::Vec4_x) == 0.0f32)
            && (self.f32(normal + field::Vec4_z) == 0.0f32)
        {
            {
                let place = direction + field::Vec4_x;
                self.put_f32(place, self.f32(place) * -1.0f32);
            };
            {
                let place = direction + field::Vec4_z;
                self.put_f32(place, self.f32(place) * -1.0f32);
            };
            self.normalizeInPlace(direction);
            return self.bearing(
                self.f32(direction + field::Vec4_x),
                self.f32(direction + field::Vec4_z),
            );
        }
        yaw = self.bearing(
            self.f32(direction + field::Vec4_x),
            self.f32(direction + field::Vec4_z),
        );
        wall = self.bearing(
            self.f32(normal + field::Vec4_x),
            self.f32(normal + field::Vec4_z),
        );
        yaw = self.wrapAngle(wall - yaw);
        yaw = self.wrapAngle(yaw + wall);
        self.put_f32(direction + field::Vec4_x, -self.angleSin(yaw));
        self.put_f32(direction + field::Vec4_z, -self.angleCos(yaw));
        self.put_f32(
            direction + field::Vec4_y,
            self.put_f32(direction + field::Vec4_w, 0.0f32),
        );
        yaw
    }
    pub(crate) fn itemDirection(&self, item: i32, direction: i32, yaw: f32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if (((owner != 0) && (self.isPlayer(owner) != 0))
            && ((self.u32(owner + field::Actor_inputFlags) & 256) != 0))
            && !(self.i8(item + field::HeldObject_mode) != 0)
        {
            self.subtractXYZ(
                direction,
                self.i32(owner + field::Actor_view) + field::ActorView_lookAt,
                self.i32(owner + field::Actor_view) + field::ActorView_eye,
            );
            self.put_f32(direction + field::Vec4_w, 0.0f32);
            self.normalizeInPlace(direction);
            self.scaleVectorXYZ(direction, 2000.0f32);
            self.addXYZ(
                direction,
                direction,
                self.i32(owner + field::Actor_view) + field::ActorView_eye,
            );
            self.subtractPosition(
                direction,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            self.put_f32(direction + field::Vec4_w, 0.0f32);
            self.normalizeInPlace(direction);
        } else {
            self.put_f32(direction + field::Vec4_x, -self.angleSin(yaw) * 2.0f32);
            self.put_f32(direction + field::Vec4_z, -self.angleCos(yaw) * 2.0f32);
            self.put_f32(
                direction + field::Vec4_y,
                self.put_f32(direction + field::Vec4_w, 0.0f32),
            );
            self.normalizeInPlace(direction);
        }
    }
}
