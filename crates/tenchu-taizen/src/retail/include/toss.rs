use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn throwItem10016(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut position: i32 = 0;
        let mut normal: i32 = 0;
        let mut direction: i32 = 0;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i16(item + field::HeldObject_timer, 0);
                match self.i8(item + field::HeldObject_mode) as i32 {
                    2 => {
                        self.put_f32(item + field::HeldObject_speed, 10.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32 * (160.0f32 / 180.0f32),
                        );
                        side = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(place, self.f32(place) - (30.0f32 * self.angleSin(side)));
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(place, self.f32(place) - (30.0f32 * self.angleCos(side)));
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    1 => {
                        self.put_f32(item + field::HeldObject_speed, 10.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            -3.1415927410125732f32 * (160.0f32 / 180.0f32),
                        );
                        side = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(place, self.f32(place) + (30.0f32 * self.angleSin(side)));
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(place, self.f32(place) + (30.0f32 * self.angleCos(side)));
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    8 | 10 => {
                        self.put_f32(item + field::HeldObject_speed, 0.0f32);
                        yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    }
                    11 => {
                        self.put_f32(
                            item + field::HeldObject_speed,
                            10.0f32 + (2.0f32 * self.randomFraction()),
                        );
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32,
                        );
                        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(position, owner + field::Actor_position);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x4100);
                        };
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    }
                    _ => {
                        self.put_f32(item + field::HeldObject_speed, 12.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 24.0f32);
                        yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
                    }
                }
                self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                    };
                }
                self.put_f32(item + field::HeldObject_bounceSpeed, -1.0f32);
                self.itemDirection(item, (item + 592) + field::HeldObject_direction, yaw);
                normal = item + field::HeldObject_contactNormal;
                direction = (item + 592) + field::HeldObject_direction;
                self.scaleXYZ(normal, -1.0f32, direction);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.put_i16(item + field::HeldObject_bounces, 0);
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
    }
    pub(crate) fn throwItem10017(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut position: i32 = 0;
        let mut normal: i32 = 0;
        let mut direction: i32 = 0;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i16(item + field::HeldObject_timer, 0);
                match self.i8(item + field::HeldObject_mode) as i32 {
                    2 => {
                        self.put_f32(item + field::HeldObject_speed, 10.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32 * (160.0f32 / 180.0f32),
                        );
                        side = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(place, self.f32(place) - (30.0f32 * self.angleSin(side)));
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(place, self.f32(place) - (30.0f32 * self.angleCos(side)));
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    1 => {
                        self.put_f32(item + field::HeldObject_speed, 10.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            -3.1415927410125732f32 * (160.0f32 / 180.0f32),
                        );
                        side = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(place, self.f32(place) + (30.0f32 * self.angleSin(side)));
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(place, self.f32(place) + (30.0f32 * self.angleCos(side)));
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    8 | 10 => {
                        self.put_f32(item + field::HeldObject_speed, 0.0f32);
                        yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    }
                    11 => {
                        self.put_f32(
                            item + field::HeldObject_speed,
                            10.0f32 + (2.0f32 * self.randomFraction()),
                        );
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32,
                        );
                        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(position, owner + field::Actor_position);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x4100);
                        };
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    }
                    _ => {
                        self.put_f32(item + field::HeldObject_speed, 6.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                        yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
                    }
                }
                self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                    };
                }
                self.put_f32(item + field::HeldObject_bounceSpeed, -1.0f32);
                self.itemDirection(item, (item + 592) + field::HeldObject_direction, yaw);
                normal = item + field::HeldObject_contactNormal;
                direction = (item + 592) + field::HeldObject_direction;
                self.scaleXYZ(normal, -1.0f32, direction);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.put_i16(item + field::HeldObject_bounces, 0);
                self.put_i32(
                    item + field::HeldObject_afterUpdate,
                    data::playItem10017Loop,
                );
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
    }
    pub(crate) fn throwItem10019(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut position: i32 = 0;
        let mut normal: i32 = 0;
        let mut direction: i32 = 0;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i32(item + field::HeldObject_afterUpdate, data::updateItem10019);
                self.put_i16(item + field::HeldObject_timer, 0);
                match self.i8(item + field::HeldObject_mode) as i32 {
                    2 => {
                        self.put_f32(item + field::HeldObject_speed, 10.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32 * (160.0f32 / 180.0f32),
                        );
                        side = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(place, self.f32(place) - (30.0f32 * self.angleSin(side)));
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(place, self.f32(place) - (30.0f32 * self.angleCos(side)));
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    1 => {
                        self.put_f32(item + field::HeldObject_speed, 10.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            -3.1415927410125732f32 * (160.0f32 / 180.0f32),
                        );
                        side = self.wrapAngle(
                            1.5707963705062866f32
                                + self
                                    .f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                        );
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_x;
                            self.put_f32(place, self.f32(place) + (30.0f32 * self.angleSin(side)));
                        };
                        {
                            let place = (((item + field::HeldObject_hit) + 80)
                                + field::Hitbox_position)
                                + field::Vec4_z;
                            self.put_f32(place, self.f32(place) + (30.0f32 * self.angleCos(side)));
                        };
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                    }
                    8 | 10 => {
                        self.put_f32(item + field::HeldObject_speed, 0.0f32);
                        yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    }
                    11 => {
                        self.put_f32(
                            item + field::HeldObject_speed,
                            10.0f32 + (2.0f32 * self.randomFraction()),
                        );
                        yaw = self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.1415927410125732f32,
                        );
                        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                        self.storeVector(position, owner + field::Actor_position);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x4100);
                        };
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    }
                    _ => {
                        self.put_f32(item + field::HeldObject_speed, 12.0f32);
                        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 24.0f32);
                        yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
                    }
                }
                self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
                self.put_f32(item + field::HeldObject_gravity, 0.5f32);
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    {
                        let place = item + field::HeldObject_speed;
                        self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                    };
                }
                self.put_f32(item + field::HeldObject_bounceSpeed, -1.0f32);
                self.itemDirection(item, (item + 592) + field::HeldObject_direction, yaw);
                normal = item + field::HeldObject_contactNormal;
                direction = (item + 592) + field::HeldObject_direction;
                self.scaleXYZ(normal, -1.0f32, direction);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.put_i16(item + field::HeldObject_bounces, 0);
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
    }
}
