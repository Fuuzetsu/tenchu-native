use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn throwItem10010(&self, item: i32) {
        let locals = self.locals(32);
        let mut owner: i32 = 0;
        let mut multiplier: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut velocity: i32 = 0;
        let target = locals.at(0);
        let direction = locals.at(16);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 512);
                    };
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x40000) as u32));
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
                    self.zeroVector(item + field::HeldObject_contactNormal);
                    self.enableItemHit(item);
                    self.put_f32(
                        item + field::HeldObject_speed,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            57.599998474121094f32
                        } else {
                            48.0f32
                        },
                    );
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
                    self.aimThrownItem(
                        item,
                        (item + 592) + field::HeldObject_direction,
                        self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.0f32 * 0.01745329238474369f32,
                        ),
                    );
                    self.put_i16(item + field::HeldObject_bounces, 0);
                    speed = self.f32(item + field::HeldObject_speed);
                    velocity = item + field::HeldObject_velocity;
                    self.scaleXYZ(velocity, speed, (item + 592) + field::HeldObject_direction);
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                    self.playSoundAtActor(51, item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.checkItem10031(item) != 0 {
                        return;
                    }
                    {
                        let place = item + field::HeldObject_turnPerFrame;
                        self.put_f32(place, self.f32(place) + 0.00800000037997961f32);
                    };
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(item + field::HeldObject_flags) & 256) != 0 {
            self.horizontalVelocity(item);
        } else {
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
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_z,
                self.f32(target + field::Vec4_z)
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_x,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_z,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
        self.moveItem10010(item);
        self.directionRotation(
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item + field::HeldObject_velocity,
        );
        self.drawItem(item);
        self.zeroVector(direction);
        self.setBodySphere(
            item + field::HeldObject_hit,
            (if 0 != 0 { 10 } else { 5 }) as f32,
            direction,
        );
        self.itemReady(item);
    }
    pub(crate) fn throwItem10031(&self, item: i32) {
        let locals = self.locals(32);
        let mut owner: i32 = 0;
        let mut multiplier: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut velocity: i32 = 0;
        let target = locals.at(0);
        let direction = locals.at(16);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 512);
                    };
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        5.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        10.0f32,
                    );
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    self.put_i32(item + field::HeldObject_attachedTo, 0);
                    self.zeroVector(item + field::HeldObject_contactNormal);
                    self.put_i16(item + field::HeldObject_timer, 200);
                    self.put_i32(item + field::HeldObject_afterUpdate, data::monitorItem10031);
                    self.enableItemHit(item);
                    self.put_f32(
                        item + field::HeldObject_speed,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            57.599998474121094f32
                        } else {
                            48.0f32
                        },
                    );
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
                    self.aimThrownItem(
                        item,
                        (item + 592) + field::HeldObject_direction,
                        self.addYaw(
                            self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                            3.0f32 * 0.01745329238474369f32,
                        ),
                    );
                    self.put_i16(item + field::HeldObject_bounces, 0);
                    speed = self.f32(item + field::HeldObject_speed);
                    velocity = item + field::HeldObject_velocity;
                    self.scaleXYZ(velocity, speed, (item + 592) + field::HeldObject_direction);
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                    self.playSoundAtActor(51, item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.checkItem10031(item) != 0 {
                        return;
                    }
                    {
                        let place = item + field::HeldObject_turnPerFrame;
                        self.put_f32(place, self.f32(place) + 0.00800000037997961f32);
                    };
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(item + field::HeldObject_flags) & 256) != 0 {
            self.horizontalVelocity(item);
        } else {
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
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_z,
                self.f32(target + field::Vec4_z)
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_x,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_z,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
        self.moveItem10031(item);
        self.directionRotation(
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item + field::HeldObject_velocity,
        );
        self.drawItem(item);
        self.zeroVector(direction);
        self.setBodySphere(
            item + field::HeldObject_hit,
            (if 1 != 0 { 10 } else { 5 }) as f32,
            direction,
        );
        self.itemReady(item);
    }
}
