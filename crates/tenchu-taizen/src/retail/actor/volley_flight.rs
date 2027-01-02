use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn steerShot(&self, item: i32, yaw: i32, gravity: f32) {
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_x,
            self.f32(item + field::HeldObject_speed)
                * -self.angleSin(self.wrapAngle(self.f32(yaw))),
        );
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_z,
            self.f32(item + field::HeldObject_speed)
                * -self.angleCos(self.wrapAngle(self.f32(yaw))),
        );
        self.put_f32(
            yaw,
            self.wrapAngle(self.f32(yaw) + self.f32(item + field::HeldObject_turnPerFrame)),
        );
        {
            let place = item + field::HeldObject_shotVerticalSpeed;
            self.put_f32(
                place,
                self.f32(place) + self.f32(item + field::HeldObject_shotAcceleration),
            );
        };
        {
            let place = item + field::HeldObject_shotAcceleration;
            self.put_f32(place, self.f32(place) + gravity);
        };
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_y,
            self.f32(item + field::HeldObject_shotVerticalSpeed),
        );
    }
    pub(crate) fn traceVolleyShot(&self, item: i32, radius: f32, checkSecondContact: i32) {
        let locals = self.locals(32);
        let mut dst: i32 = 0;
        let target = locals.at(0);
        let position = locals.at(16);
        let mut end: i32 = 0;
        let mut contact: i32 = 0;
        if self.i16(item + field::HeldObject_evenShot) != 0 {
            self.defaultVector(target);
            end = target;
            self.addVector(
                end,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                item + field::HeldObject_velocity,
            );
            self.subtractVector(
                item + field::HeldObject_velocity,
                target,
                item + field::HeldObject_previousShot,
            );
            dst = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
            self.storeVector(dst, item + field::HeldObject_previousShot);
            self.defaultVector(position);
            contact = self.traceItemPath(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
                item + field::HeldObject_velocity,
                position,
            );
            self.put_f32(position + field::Vec4_w, 1.0f32);
            self.setItemRotation(
                item + field::HeldObject_model,
                (item + field::HeldObject_hit) + field::Hitbox_rotation,
                item,
            );
            self.setItemPosition(item + field::HeldObject_model, position, item);
            if contact != 0 {
                if (checkSecondContact != 0) && (contact == 2) {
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
            }
            self.put_i16(item + field::HeldObject_evenShot, 0);
        } else {
            dst = item + field::HeldObject_previousShot;
            self.storeVector(
                dst,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            dst = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
            self.addXYZ(dst, dst, item + field::HeldObject_velocity);
            self.setItemRotation(
                item + field::HeldObject_model,
                (item + field::HeldObject_hit) + field::Hitbox_rotation,
                item,
            );
            self.setItemPosition(
                item + field::HeldObject_model,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                item,
            );
            self.put_i16(item + field::HeldObject_evenShot, 1);
        }
        self.setHitSphere(
            item + field::HeldObject_hit,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            radius,
            0,
        );
    }
    pub(crate) fn redirectItem10050(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self.f32(
                                    ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                        + field::Vec4_y,
                                ),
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
                    self.steerShot(
                        item,
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        0.00800000037997961f32,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.traceVolleyShot(item, 5.0f32, 1);
        self.drawItem(item);
    }
    pub(crate) fn redirectItem10098(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_f32(
                        item + field::HeldObject_shotYaw,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(item + field::HeldObject_shotYaw),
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
                    self.steerShot(
                        item,
                        item + field::HeldObject_shotYaw,
                        0.00800000037997961f32,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
            self.wrapAngle(
                (3.1415927410125732f32 / 3.0f32)
                    + self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ),
            ),
        );
        self.traceVolleyShot(item, 5.0f32, 1);
        self.drawItem(item);
    }
    pub(crate) fn throwItem10098(&self, item: i32) {
        let mut previous: i32 = 0;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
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
                        0x402000c,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        30.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        20.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_i8(item + field::HeldObject_mode, 0);
                    self.put_f32(
                        item + field::HeldObject_speed,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            48.0f32
                        } else {
                            40.0f32
                        },
                    );
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) - (2.0f32 * self.randomFraction()));
                    };
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) * self.itemSpeedMultiplier(owner));
                    };
                    self.put_f32(item + field::HeldObject_shotYaw, {
                        let place = ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                            + field::Vec4_y;
                        let changed = self.put_f32(
                            place,
                            self.f32(place)
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        changed
                    });
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.enableItemHit(item);
                    self.put_u16(
                        (item + field::HeldObject_hit) + field::Hitbox_serial,
                        self.i16(item + field::HeldObject_volleySerial) as u16,
                    );
                    self.createEffect(53, 0, 0, item, 0);
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        data::drawShotAlternate,
                    );
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                    self.put_f32(
                        item + field::HeldObject_shotVerticalSpeed,
                        -((4.0f32 * self.randomFraction()) - 2.0f32),
                    );
                    self.put_f32(item + field::HeldObject_shotAcceleration, 0.0f32);
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_f32(item + field::HeldObject_spinSpeed, 0.0f32);
                    previous = item + field::HeldObject_previousShot;
                    self.storeVector(
                        previous,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    if !(self.i16(item + field::HeldObject_shotIndex) != 0) {
                        self.playSoundAtActor(51, item);
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_spinSpeed;
                        let changed = self.put_f32(
                            place,
                            self.f32(place) + self.f32(item + field::HeldObject_turnPerFrame),
                        );
                        changed
                    } as f32)
                        .abs()
                        >= (3.1415927410125732f32 / 6.0f32)
                    {
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.steerShot(
                        item,
                        item + field::HeldObject_shotYaw,
                        0.0010000000474974513f32,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
            self.wrapAngle(
                (3.1415927410125732f32 / 3.0f32)
                    + self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ),
            ),
        );
        self.traceVolleyShot(item, 30.0f32, 1);
        self.drawShotModel(item);
    }
    pub(crate) fn throwItem10050(&self, item: i32) {
        let locals = self.locals(80);
        let mut owner: i32 = 0;
        let target = locals.at(0);
        let start = locals.at(16);
        let velocity = locals.at(32);
        let mut p: i32 = 0;
        let mut end: i32 = 0;
        let look = locals.at(48);
        let position = locals.at(64);
        let mut contact: i32 = 0;
        let mut multiplier: f32 = 0.0f32;
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(target);
        self.defaultVector(start);
        self.defaultVector(velocity);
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
                        0x2000c,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        30.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        20.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_i8(item + field::HeldObject_mode, 0);
                    self.put_f32(
                        item + field::HeldObject_speed,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            76.80000305175781f32
                        } else {
                            64.0f32
                        },
                    );
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) - (2.0f32 * self.randomFraction()));
                    };
                    multiplier = 1.0f32;
                    if (owner != 0)
                        && (((self.u16(owner + field::Actor_modifiers) as i32) & 64) != 0)
                    {
                        multiplier = multiplier * 1.5f32;
                    }
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) * multiplier);
                    };
                    {
                        let place = ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                            + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                    };
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.enableItemHit(item);
                    self.put_u16(
                        (item + field::HeldObject_hit) + field::Hitbox_serial,
                        self.i16(item + field::HeldObject_volleySerial) as u16,
                    );
                    self.createEffect(53, 0, 0, item, 0);
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        data::drawShotAlternate,
                    );
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                    self.put_f32(
                        item + field::HeldObject_shotVerticalSpeed,
                        -((4.0f32 * self.randomFraction()) - 2.0f32),
                    );
                    self.put_f32(item + field::HeldObject_shotAcceleration, 0.0f32);
                    if (self.isPlayer(owner) != 0)
                        && ((self.u32(owner + field::Actor_inputFlags) & 256) != 0)
                    {
                        self.defaultVector(look);
                        p = self.i32(owner + field::Actor_view) + field::ActorView_eye;
                        end = self.i32(owner + field::Actor_view) + field::ActorView_lookAt;
                        self.subtractXYZ(look, end, p);
                        self.put_f32(look + field::Vec4_w, 0.0f32);
                        p = look;
                        self.normalizeXYZ(p, look);
                        {
                            let place = item + field::HeldObject_shotVerticalSpeed;
                            self.put_f32(
                                place,
                                self.f32(place) + (18.0f32 * self.f32(look + field::Vec4_y)),
                            );
                        };
                    }
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_f32(item + field::HeldObject_spinSpeed, 0.0f32);
                    p = item + field::HeldObject_previousShot;
                    self.storeVector(
                        p,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    if !(self.i16(item + field::HeldObject_shotIndex) != 0) {
                        self.playSoundAtActor(51, item);
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_spinSpeed;
                        let changed = self.put_f32(
                            place,
                            self.f32(place) + self.f32(item + field::HeldObject_turnPerFrame),
                        );
                        changed
                    } as f32)
                        .abs()
                        >= (3.1415927410125732f32 / 6.0f32)
                    {
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.steerShot(
                        item,
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        0.0010000000474974513f32,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(item + field::HeldObject_flags) & 256) != 0 {
            p = start;
            self.storeVector(
                p,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            p = velocity;
            self.storeVector(p, item + field::HeldObject_velocity);
        } else {
            p = start;
            self.storeVector(
                p,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            self.put_f32(
                target + field::Vec4_x,
                self.f32(start + field::Vec4_x)
                    + self.f32((item + field::HeldObject_velocity) + field::Vec4_x),
            );
            self.put_f32(
                target + field::Vec4_z,
                self.f32(start + field::Vec4_z)
                    + self.f32((item + field::HeldObject_velocity) + field::Vec4_z),
            );
            self.put_f32(
                velocity + field::Vec4_x,
                self.f32(target + field::Vec4_x)
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                velocity + field::Vec4_y,
                self.f32((item + field::HeldObject_velocity) + field::Vec4_y),
            );
            self.put_f32(
                velocity + field::Vec4_z,
                self.f32(target + field::Vec4_z)
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            self.put_f32(
                start + field::Vec4_x,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                start + field::Vec4_z,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
        end = target;
        self.addVector(end, start, velocity);
        self.subtractVector(
            item + field::HeldObject_velocity,
            target,
            item + field::HeldObject_previousShot,
        );
        p = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.storeVector(p, item + field::HeldObject_previousShot);
        self.defaultVector(position);
        contact = self.traceItemPath(
            start,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            velocity,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        if contact != 0 {
            if contact == 2 {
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
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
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
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
            }
        }
        self.setHitSphere(
            item + field::HeldObject_hit,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            30.0f32,
            0,
        );
        self.drawShotModel(item);
    }
    pub(crate) fn redirectItem10094(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self.f32(
                                    ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                        + field::Vec4_y,
                                ),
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
                    self.steerShot(
                        item,
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        0.00800000037997961f32,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.traceVolleyShot(item, 5.0f32, 0);
        self.drawItem(item);
    }
    pub(crate) fn throwItem10094(&self, item: i32) {
        let mut previous: i32 = 0;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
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
                        0x402000b,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        5.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        20.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_i8(item + field::HeldObject_mode, 0);
                    self.put_f32(
                        item + field::HeldObject_speed,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            48.0f32
                        } else {
                            40.0f32
                        },
                    );
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) - (2.0f32 * self.randomFraction()));
                    };
                    {
                        let place = ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                            + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                    };
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.enableItemHit(item);
                    self.put_u16(
                        (item + field::HeldObject_hit) + field::Hitbox_serial,
                        self.i16(item + field::HeldObject_volleySerial) as u16,
                    );
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                    self.put_f32(item + field::HeldObject_shotVerticalSpeed, 0.0f32);
                    self.put_f32(item + field::HeldObject_shotAcceleration, 0.0f32);
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_f32(item + field::HeldObject_spinSpeed, 0.0f32);
                    {
                        let place = (((item + field::HeldObject_hit) + 80)
                            + field::Hitbox_position)
                            + field::Vec4_y;
                        self.put_f32(place, self.f32(place) + 30.0f32);
                    };
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                    previous = item + field::HeldObject_previousShot;
                    self.storeVector(
                        previous,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_spinSpeed;
                        let changed = self.put_f32(
                            place,
                            self.f32(place) + self.f32(item + field::HeldObject_turnPerFrame),
                        );
                        changed
                    } as f32)
                        .abs()
                        >= (3.1415927410125732f32 / 6.0f32)
                    {
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.steerShot(
                        item,
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        0.00039999998989515007f32,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.traceVolleyShot(item, 5.0f32, 0);
        self.drawItem(item);
    }
    pub(crate) fn throwItem10112(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let target = locals.at(0);
        let mut p: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(target);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                        self.i32(owner + field::Actor_victim),
                    );
                    owner = self.i32(owner + field::Actor_victim);
                    p = target;
                    self.storeVector(p, owner + field::Actor_position);
                    match self.i16(item + field::HeldObject_shotIndex) as i32 {
                        0 => {}
                        1 => {
                            yaw = self.wrapAngle(
                                1.5707963705062866f32
                                    + self.f32((owner + field::Actor_rotation) + field::Vec4_y),
                            );
                            {
                                let place = target + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place) + (30.0f32 * self.angleSin(yaw)),
                                );
                            };
                            {
                                let place = target + field::Vec4_z;
                                self.put_f32(
                                    place,
                                    self.f32(place) + (30.0f32 * self.angleCos(yaw)),
                                );
                            };
                        }
                        2 => {
                            yaw = self.wrapAngle(
                                self.f32((owner + field::Actor_rotation) + field::Vec4_y)
                                    - 1.5707963705062866f32,
                            );
                            {
                                let place = target + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place) + (30.0f32 * self.angleSin(yaw)),
                                );
                            };
                            {
                                let place = target + field::Vec4_z;
                                self.put_f32(
                                    place,
                                    self.f32(place) + (30.0f32 * self.angleCos(yaw)),
                                );
                            };
                        }
                        _ => {}
                    }
                    self.subtractVector(
                        item + field::HeldObject_velocity,
                        target,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    self.put_f32(item + field::HeldObject_flightFrames, 5.0f32);
                    self.scaleVectorXYZ(
                        item + field::HeldObject_velocity,
                        1.0f32 / self.f32(item + field::HeldObject_flightFrames),
                    );
                    self.createEffect(53, 0, 0, item, 0);
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        data::drawFlyingAlternate,
                    );
                    if !(self.i16(item + field::HeldObject_shotIndex) != 0) {
                        self.playSoundAtActor(51, item);
                    }
                    self.directionRotation(
                        (item + field::HeldObject_hit) + field::Hitbox_rotation,
                        item + field::HeldObject_velocity,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if {
                        let place = item + field::HeldObject_flightFrames;
                        let prior_value = self.f32(place);
                        let changed = self.put_f32(place, prior_value - 1.0f32);
                        changed
                    } <= 0.0f32
                    {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x200000);
                        };
                        self.put_i16(item + field::HeldObject_step, 3);
                    }
                    p = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                    self.accumulateVector(p, item + field::HeldObject_velocity);
                    self.setItemRotation(
                        item + field::HeldObject_model,
                        (item + field::HeldObject_hit) + field::Hitbox_rotation,
                        item,
                    );
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                    break 'cases1;
                }
                2 => {
                    self.steerShot(
                        item,
                        item + field::HeldObject_shotYaw,
                        0.0010000000474974513f32,
                    );
                    break 'cases1;
                }
                3 => {
                    if self.i32(owner + field::Actor_action) != 105 {
                        self.markItemForRemoval(item);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawFlyingModel(item);
    }
}
