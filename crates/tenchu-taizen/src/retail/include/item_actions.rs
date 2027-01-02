use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn horizontalVelocity(&self, item: i32) {
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_x,
            self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_x)
                * self.f32(item + field::HeldObject_speed),
        );
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_z,
            self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_z)
                * self.f32(item + field::HeldObject_speed),
        );
    }
    pub(crate) fn launchVelocity(&self, item: i32, origin: i32, reset: i32) {
        let locals = self.locals(16);
        let target = locals.at(0);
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
                self.f32(target + field::Vec4_x) - self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_z,
                self.f32(target + field::Vec4_z) - self.f32(origin + field::Vec4_z),
            );
            if reset != 0 {
                self.put_f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x,
                    self.f32(origin + field::Vec4_x),
                );
                self.put_f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z,
                    self.f32(origin + field::Vec4_z),
                );
            }
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
    }
    pub(crate) fn holdInterrupted(&self, item: i32) -> i32 {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        (((self.i16(item + field::HeldObject_parameter) as i32)
            != self.i32(owner + field::Actor_action))
            || ((self.u64(owner + field::Actor_statusFlags) & 0x1000000) != 0)) as i32
    }
    pub(crate) fn drawWeaponShot(&self, item: i32) {
        self.rotateMatrixX(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            data::identityMatrix,
            self.f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x),
        );
        self.rotateMatrixY(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            (item + field::HeldObject_model) + field::ItemModel_transform,
            self.f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y),
        );
        self.translateMatrix(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            (item + field::HeldObject_model) + field::ItemModel_position,
        );
        self.updateItemModel(item + field::HeldObject_model, 4098);
    }
}
