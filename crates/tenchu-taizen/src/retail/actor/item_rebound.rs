use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resumeFlight(&self, item: i32) {
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
    }
    pub(crate) fn deflectItem10005(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = ((item + 592) + field::HeldObject_direction) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                {
                    let place = ((item + 592) + field::HeldObject_direction) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                {
                    let place = item + field::HeldObject_speed;
                    self.put_f32(place, self.f32(place) * 0.6000000238418579f32);
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.resumeFlight(item);
        self.itemReady(item);
    }
    pub(crate) fn ricochetItem10019(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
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
        self.resumeFlight(item);
        self.itemReady(item);
    }
    pub(crate) fn ricochetItem10004(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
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
        self.resumeFlight(item);
    }
    pub(crate) fn ricochetItem10037(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    self.reflectItem(
                        item,
                        (item + 592) + field::HeldObject_direction,
                        item + field::HeldObject_contactNormal,
                    ),
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.resumeFlight(item);
    }
    pub(crate) fn turnOnImpact(&self, item: i32) {
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
            self.reflectItem(
                item,
                (item + 592) + field::HeldObject_direction,
                item + field::HeldObject_contactNormal,
            ),
        );
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        {
            let place = item + field::HeldObject_speed;
            self.put_f32(place, self.f32(place) * 0.699999988079071f32);
        };
    }
    pub(crate) fn ricochetItem10039(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.turnOnImpact(item);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.resumeFlight(item);
        self.itemReady(item);
    }
    pub(crate) fn ricochetItem10012(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.turnOnImpact(item);
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!512) as u32));
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.resumeFlight(item);
        self.itemReady(item);
    }
    pub(crate) fn landItem10037(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i16(item + field::HeldObject_step, 3);
                self.drawItem(item);
                return;
            }
            1 => {}
            2 | 3 => {
                self.drawItem(item);
                return;
            }
            _ => {}
        }
        self.resumeFlight(item);
    }
    pub(crate) fn landItem10008(&self, item: i32) {
        let locals = self.locals(16);
        let center = locals.at(0);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.clearHitVolume(item + field::HeldObject_hit, 0);
                self.enableItemHit(item);
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 4);
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {}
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
        if !(self.nextItemHitPhase(item) != 0) {
            self.zeroVector(center);
            self.setBodyCylinder(
                item + field::HeldObject_hit,
                self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
                self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_offset),
                center,
            );
        }
    }
    pub(crate) fn startVerticalFall(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_x, 0.0f32);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_z, 0.0f32);
                if self.f32((item + field::HeldObject_velocity) + field::Vec4_y) < 0.0f32 {
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                }
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                {
                    let place = item + field::HeldObject_turnPerFrame;
                    self.put_f32(place, self.f32(place) + 0.00800000037997961f32);
                };
            }
            _ => {}
        }
    }
    pub(crate) fn ricochetItem10010(&self, item: i32) {
        self.startVerticalFall(item);
        self.moveItem10010(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn ricochetItem10031(&self, item: i32) {
        self.startVerticalFall(item);
        self.moveItem10031(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn reverseShot(&self, item: i32) {
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
        self.normalizeInPlace(item + field::HeldObject_velocity);
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_x;
            self.put_f32(place, self.f32(place) * 2.0f32);
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_z;
            self.put_f32(place, self.f32(place) * 2.0f32);
        };
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 12.0f32);
        self.directionRotation(
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item + field::HeldObject_velocity,
        );
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) & ((!512) as u32));
        };
        self.put_i16(
            item + field::HeldObject_step,
            self.i16(item + field::HeldObject_step).wrapping_add(1),
        );
    }
    pub(crate) fn deflectItem10003(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                self.reverseShot(item);
            }
            _ => {}
        }
        self.moveItem10003(item, item + field::HeldObject_velocity);
        self.drawItem10003(item);
        self.setHitSphere(
            item + field::HeldObject_hit,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            20.0f32,
            0,
        );
        self.itemReady(item);
    }
    pub(crate) fn deflectItem10031(&self, item: i32) {
        let locals = self.locals(16);
        let center = locals.at(0);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_x,
                    -1.0f32
                        * self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_x),
                );
                self.put_f32(
                    (item + field::HeldObject_velocity) + field::Vec4_z,
                    -1.0f32
                        * self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_z),
                );
                self.reverseShot(item);
            }
            _ => {}
        }
        self.moveItem10031(item);
        self.directionRotation(
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item + field::HeldObject_velocity,
        );
        self.drawItem(item);
        self.zeroVector(center);
        self.setBodySphere(item + field::HeldObject_hit, 20.0f32, center);
        self.itemReady(item);
    }
    pub(crate) fn throwItem10030(&self, item: i32) {
        let mut position: i32 = 0;
        let parent: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if self.itemRemovalPending(parent) != 0 {
            self.markItemForRemoval(item);
            return;
        }
        if (self.u32(parent + field::HeldObject_flags) & 0x8000) != 0 {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 0x8000);
            };
        } else {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
            };
        }
        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.storeVector(
            position,
            ((parent + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
            self.f32(((parent + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x),
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_z,
            self.f32(((parent + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_z),
        );
        self.positionItem10030(item);
        if !((self.u32(parent + field::HeldObject_flags) & 0x8000) != 0) {
            self.updateItemModel(item + field::HeldObject_model, 4098);
        }
    }
    pub(crate) fn ricochetItem10055(&self, item: i32) {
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
                        100.0f32,
                    );
                    self.playBlast(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        71,
                    );
                    self.playSoundAtActor(61, item);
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
    pub(crate) fn ricochetItem10003(&self, item: i32) {
        let mut speed: f32 = 0.0f32;
        let mut velocity: i32 = 0;
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                if !((self.u32(item + field::HeldObject_flags) & 0x80000) != 0) {
                    self.playImpact(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        49,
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
                speed = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    4.800000190734863f32
                } else {
                    4.0f32
                };
                velocity = item + field::HeldObject_velocity;
                self.scaleXYZ(velocity, speed, item + field::HeldObject_contactNormal);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 12.0f32);
                self.directionRotation(
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item + field::HeldObject_velocity,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!512) as u32));
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.moveItem10003(item, item + field::HeldObject_velocity);
        self.drawItem10003(item);
        self.setHitSphere(
            item + field::HeldObject_hit,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            20.0f32,
            0,
        );
        self.itemReady(item);
    }
}
