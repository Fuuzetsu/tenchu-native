use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn placeOnFloor(&self, item: i32) -> i32 {
        let locals = self.locals(32);
        let position = locals.at(0);
        let mut distance: f32 = 0.0f32;
        let height = locals.at(16);
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut result: i32 = 1;
        let yaw: f32 = self.wrapAngle(self.f32(
            (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                + field::Actor_collisionRotation)
                + field::Vec4_y,
        ));
        distance = 20.0f32
            + self.f32(
                (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) + 80)
                    + field::Actor_radius,
            );
        x = -self.angleSin(yaw);
        z = -self.angleCos(yaw);
        self.put_f32(position + field::Vec4_x, x * (20.0f32 + distance));
        self.put_f32(position + field::Vec4_z, z * (20.0f32 + distance));
        self.put_f32(
            position + field::Vec4_y,
            self.put_f32(position + field::Vec4_w, 0.0f32),
        );
        if !(self.placementBlocked(item, position) != 0) {
            {
                let place = position + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        + (self.f32(
                            ((self
                                .i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_x,
                        ) - (20.0f32 * x)),
                );
            };
            self.put_f32(
                position + field::Vec4_y,
                self.f32(
                    ((self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) + 80)
                        + field::Actor_collisionCenter)
                        + field::Vec4_y,
                ) - 100.0f32,
            );
            {
                let place = position + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        + (self.f32(
                            ((self
                                .i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_z,
                        ) - (20.0f32 * z)),
                );
            };
            if self.placementFloor(item, position, 1000.0f32, height) != 0 {
                self.put_f32(position + field::Vec4_y, self.f32(height));
                self.put_f32(position + field::Vec4_w, 1.0f32);
                self.setItemPosition(item + field::HeldObject_model, position, item);
                result = result.wrapping_add(1);
            }
        }
        self.put_i16(item + field::HeldObject_timer, 0);
        result
    }
    pub(crate) fn placeOnNearFloor(&self, item: i32) -> i32 {
        let locals = self.locals(32);
        let position = locals.at(0);
        let mut distance: f32 = 0.0f32;
        let height = locals.at(16);
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut result: i32 = 1;
        self.defaultVector(position);
        yaw = self.wrapAngle(self.f32(
            (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                + field::Actor_collisionRotation)
                + field::Vec4_y,
        ));
        distance = 20.0f32
            + self.f32(
                (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) + 80)
                    + field::Actor_radius,
            );
        x = -self.angleSin(yaw);
        z = -self.angleCos(yaw);
        self.put_f32(position + field::Vec4_x, x * (20.0f32 + distance));
        self.put_f32(position + field::Vec4_z, z * (20.0f32 + distance));
        self.put_f32(
            position + field::Vec4_y,
            self.put_f32(position + field::Vec4_w, 0.0f32),
        );
        if !(self.placementBlocked(item, position) != 0) {
            {
                let place = position + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        + (self.f32(
                            ((self
                                .i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_x,
                        ) - (20.0f32 * x)),
                );
            };
            self.put_f32(
                position + field::Vec4_y,
                self.f32(
                    ((self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) + 80)
                        + field::Actor_collisionCenter)
                        + field::Vec4_y,
                ) - 100.0f32,
            );
            {
                let place = position + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        + (self.f32(
                            ((self
                                .i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_z,
                        ) - (20.0f32 * z)),
                );
            };
            if self.placementFloor(item, position, 200.0f32, height) != 0 {
                self.put_f32(position + field::Vec4_y, self.f32(height));
                self.put_f32(position + field::Vec4_w, 1.0f32);
                self.setItemPosition(item + field::HeldObject_model, position, item);
                result = result.wrapping_add(1);
            }
        }
        self.put_i16(item + field::HeldObject_timer, 0);
        result
    }
}
