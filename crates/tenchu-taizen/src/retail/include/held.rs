use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn detachItemAtJoint(&self, object: i32, joint: i32) {
        let locals = self.locals(96);
        let position = locals.at(0);
        let rotation = locals.at(16);
        let transform = locals.at(32);
        let owner: i32 = self.i32(((object + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(position);
        self.defaultVector(rotation);
        self.jointMatrix(transform, owner + field::Actor_model, joint, 0);
        self.loadTransform(transform);
        self.transformVector(
            position,
            (object + field::HeldObject_model) + field::ItemModel_position,
        );
        self.setItemParent(object + field::HeldObject_model, 0, 0, 0);
        self.zeroVector(rotation);
        self.setItemRotation(object + field::HeldObject_model, rotation, object);
        self.setItemPosition(object + field::HeldObject_model, position, object);
    }
    pub(crate) fn setPickupCylinder(&self, item: i32, direction: i32) {
        self.put_f32(
            direction + field::Vec4_y,
            self.f32(
                (data::itemTypes
                    + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                        - 10000)
                        * 12)
                    + field::ItemType_height,
            ),
        );
        self.setBodyCylinder(
            item + field::HeldObject_hit,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_offset),
            direction,
        );
    }
    pub(crate) fn refreshPickup(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        self.zeroVector(direction);
        self.setPickupCylinder(item, direction);
    }
    pub(crate) fn preparePickup(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        self.zeroVector(direction);
        self.setPickupCylinder(item, direction);
        self.clearHitVolume(item + field::HeldObject_hit, 0);
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 4);
        };
    }
}
