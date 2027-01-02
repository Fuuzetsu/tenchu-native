use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn throwItem10042(&self, item: i32) {
        let locals = self.locals(48);
        let facing = locals.at(0);
        let mut out: i32 = 0;
        let mut p: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut vertical: f32 = 0.0f32;
        let position = locals.at(16);
        let normal = locals.at(32);
        let mut contact: i32 = 0;
        self.defaultVector(facing);
        if self.holdInterrupted(item) != 0 {
            self.markItemForRemoval(item);
            return;
        }
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.put_u32(
                    (item + field::HeldObject_hit) + field::Hitbox_flags,
                    (if 0 != 0 { 0x222c0 } else { 0x22340 }) as u32,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                    self.put_u16(place, ((self.u16(place) as i32) | 5) as u16);
                };
                self.put_f32(
                    (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                    (if 0 != 0 { 10 } else { 0 }) as f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                    20.0f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                    -50.0f32,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                };
                self.enableItemHit(item);
                if (self.i8(item + field::HeldObject_mode) as i32) == 6 {
                    yaw = self.wrapAngle(self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ));
                    self.put_f32(
                        ((item + 592) + field::HeldObject_direction) + field::Vec4_x,
                        -self.angleSin(yaw),
                    );
                    self.put_f32(
                        ((item + 592) + field::HeldObject_direction) + field::Vec4_z,
                        -self.angleCos(yaw),
                    );
                    self.put_f32(
                        ((item + 592) + field::HeldObject_direction) + field::Vec4_y,
                        -0.10000000149011612f32,
                    );
                    self.put_f32(
                        ((item + 592) + field::HeldObject_direction) + field::Vec4_w,
                        0.0f32,
                    );
                    self.normalizeInPlace((item + 592) + field::HeldObject_direction);
                } else {
                    self.itemViewTarget(
                        item,
                        (item + 592) + field::HeldObject_direction,
                        2000.0f32,
                    );
                    p = (item + 592) + field::HeldObject_direction;
                    self.subtractPosition(
                        p,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    self.put_f32(
                        ((item + 592) + field::HeldObject_direction) + field::Vec4_w,
                        0.0f32,
                    );
                    self.normalizeInPlace((item + 592) + field::HeldObject_direction);
                }
                self.put_f32(
                    item + field::HeldObject_hookFrames,
                    800.0f32
                        / (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            115.19999694824219f32
                        } else {
                            96.0f32
                        }),
                );
                self.put_f32(
                    item + field::HeldObject_speed,
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        115.19999694824219f32
                    } else {
                        96.0f32
                    },
                );
                out = facing;
                p = (item + 592) + field::HeldObject_direction;
                self.scaleXYZ(out, -1.0f32, p);
                self.directionRotation(
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    facing,
                );
                self.setItemRotation(
                    item + field::HeldObject_model,
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item,
                );
                self.put_f32(
                    item + field::HeldObject_lineVerticalOffset,
                    6.2831854820251465f32 / self.f32(item + field::HeldObject_hookFrames),
                );
                self.put_f32(item + field::HeldObject_drag, 0.0f32);
                self.put_f32(item + field::HeldObject_lineSideSpeed, 2.0f32);
                self.put_f32(item + field::HeldObject_lineVerticalSpeed, 2.0f32);
                self.put_i32(
                    ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_alternate,
                    data::drawLineShot,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                p = (item + 592) + field::HeldObject_hookTarget;
                self.storeVector(
                    p,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        speed = self.f32(item + field::HeldObject_speed);
        p = item + field::HeldObject_velocity;
        self.scaleXYZ(p, speed, (item + 592) + field::HeldObject_direction);
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
        yaw = self.wrapAngle(
            1.5707963705062866f32
                + self
                    .f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y),
        );
        {
            let place = item + field::HeldObject_lineSideSpeed;
            self.put_f32(
                place,
                self.f32(place)
                    - (0.10000000149011612f32
                        * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            1.2000000476837158f32
                        } else {
                            1.0f32
                        })),
            );
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(item + field::HeldObject_lineSideSpeed) * self.angleSin(yaw)),
            );
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(item + field::HeldObject_lineSideSpeed) * self.angleCos(yaw)),
            );
        };
        vertical = {
            let place = item + field::HeldObject_lineVerticalSpeed;
            let changed = self.put_f32(
                place,
                self.f32(place)
                    - (0.10000000149011612f32
                        * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            1.2000000476837158f32
                        } else {
                            1.0f32
                        })),
            );
            changed
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(place, self.f32(place) - vertical);
        };
        self.defaultVector(position);
        self.defaultVector(normal);
        contact = self.moveItem(
            item,
            item + field::HeldObject_velocity,
            position,
            normal,
            item + field::HeldObject_flags,
        );
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        if contact != 0 {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 1024);
            };
            self.setItemAction(item, data::returnLineShot);
        }
        self.drawItem(item);
        if {
            let place = item + field::HeldObject_hookFrames;
            let changed = self.put_f32(place, self.f32(place) - 1.0f32);
            changed
        } <= 0.0f32
        {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 1024);
            };
            self.setItemAction(item, data::returnLineShot);
        }
        self.drawShotLine(item);
        self.setHitSphere(
            item + field::HeldObject_hit,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            20.0f32,
            0,
        );
    }
    pub(crate) fn throwItem10056(&self, item: i32) {
        let locals = self.locals(48);
        let facing = locals.at(0);
        let mut out: i32 = 0;
        let mut p: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut vertical: f32 = 0.0f32;
        let position = locals.at(16);
        let normal = locals.at(32);
        let mut contact: i32 = 0;
        self.defaultVector(facing);
        if self.holdInterrupted(item) != 0 {
            self.markItemForRemoval(item);
            return;
        }
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.put_u32(
                    (item + field::HeldObject_hit) + field::Hitbox_flags,
                    (if 1 != 0 { 0x222c0 } else { 0x22340 }) as u32,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                    self.put_u16(place, ((self.u16(place) as i32) | 5) as u16);
                };
                self.put_f32(
                    (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                    (if 1 != 0 { 10 } else { 0 }) as f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                    20.0f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                    -50.0f32,
                );
                {
                    let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                    self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                };
                self.enableItemHit(item);
                self.itemViewTarget(item, (item + 592) + field::HeldObject_direction, 2000.0f32);
                self.jointPosition(
                    facing,
                    self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                        + field::Actor_model,
                    9,
                );
                self.put_f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x,
                    self.f32(facing + field::Vec4_x),
                );
                self.put_f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z,
                    self.f32(facing + field::Vec4_z),
                );
                p = (item + 592) + field::HeldObject_direction;
                self.subtractPosition(
                    p,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.put_f32(
                    ((item + 592) + field::HeldObject_direction) + field::Vec4_w,
                    0.0f32,
                );
                self.normalizeInPlace((item + 592) + field::HeldObject_direction);
                self.put_f32(
                    item + field::HeldObject_hookFrames,
                    800.0f32
                        / (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            115.19999694824219f32
                        } else {
                            96.0f32
                        }),
                );
                self.put_f32(
                    item + field::HeldObject_speed,
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        115.19999694824219f32
                    } else {
                        96.0f32
                    },
                );
                out = facing;
                p = (item + 592) + field::HeldObject_direction;
                self.scaleXYZ(out, -1.0f32, p);
                self.directionRotation(
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    facing,
                );
                self.setItemRotation(
                    item + field::HeldObject_model,
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item,
                );
                self.put_f32(
                    item + field::HeldObject_lineVerticalOffset,
                    6.2831854820251465f32 / self.f32(item + field::HeldObject_hookFrames),
                );
                self.put_f32(item + field::HeldObject_drag, 0.0f32);
                self.put_f32(item + field::HeldObject_lineSideSpeed, 2.0f32);
                self.put_f32(item + field::HeldObject_lineVerticalSpeed, 2.0f32);
                self.put_i32(
                    ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_alternate,
                    data::drawLineShot,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            1 => {
                p = (item + 592) + field::HeldObject_hookTarget;
                self.storeVector(
                    p,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        speed = self.f32(item + field::HeldObject_speed);
        p = item + field::HeldObject_velocity;
        self.scaleXYZ(p, speed, (item + 592) + field::HeldObject_direction);
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
        yaw = self.wrapAngle(
            1.5707963705062866f32
                + self
                    .f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y),
        );
        {
            let place = item + field::HeldObject_lineSideSpeed;
            self.put_f32(
                place,
                self.f32(place)
                    - (0.10000000149011612f32
                        * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            1.2000000476837158f32
                        } else {
                            1.0f32
                        })),
            );
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(item + field::HeldObject_lineSideSpeed) * self.angleSin(yaw)),
            );
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(item + field::HeldObject_lineSideSpeed) * self.angleCos(yaw)),
            );
        };
        vertical = {
            let place = item + field::HeldObject_lineVerticalSpeed;
            let changed = self.put_f32(
                place,
                self.f32(place)
                    - (0.10000000149011612f32
                        * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            1.2000000476837158f32
                        } else {
                            1.0f32
                        })),
            );
            changed
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(place, self.f32(place) - vertical);
        };
        self.defaultVector(position);
        self.defaultVector(normal);
        contact = self.moveItem(
            item,
            item + field::HeldObject_velocity,
            position,
            normal,
            item + field::HeldObject_flags,
        );
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        if contact != 0 {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 1024);
            };
            self.setItemAction(item, data::returnLineShot);
        }
        self.drawItem(item);
        if {
            let place = item + field::HeldObject_hookFrames;
            let changed = self.put_f32(place, self.f32(place) - 1.0f32);
            changed
        } <= 1.0f32
        {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 1024);
            };
            self.setItemAction(item, data::returnLineShot);
        }
        self.drawShotLine(item);
        self.setHitSphere(
            item + field::HeldObject_hit,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            20.0f32,
            0,
        );
    }
}
