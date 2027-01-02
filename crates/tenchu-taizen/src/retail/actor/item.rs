use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn detachItem(&self, object: i32, joint: i32) {
        self.detachItemAtJoint(object, joint);
    }
    pub(crate) fn throwHeldItem(&self, object: i32) {
        self.detachItemAtJoint(object, self.i16(object + field::HeldObject_joint) as i32);
        self.setItemAction(
            object,
            self.i32(
                self.i32(
                    (data::itemTypes
                        + ((self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            - 10000)
                            * 12)
                        + field::ItemType_actions,
                ) + 4,
            ),
        );
        {
            let place = object + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) & ((!4096) as u32));
        };
    }
    pub(crate) fn markItemForRemoval(&self, object: i32) {
        {
            let place = object + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 8);
        };
    }
    pub(crate) fn setItemAction(&self, object: i32, action: i32) {
        self.put_i32(object + field::HeldObject_update, action);
        self.put_i16(object + field::HeldObject_step, 0);
    }
    pub(crate) fn setItemParent(&self, model: i32, parent: i32, joint: i32, mode: i32) {
        self.put_i32(model + field::ItemModel_parent, parent);
        self.put_u16(model + field::ItemModel_joint, joint as u16);
        self.put_u16(model + field::ItemModel_mode, mode as u16);
    }
    pub(crate) fn setItemPosition(&self, model: i32, position: i32, object: i32) {
        if self.i32(model + field::ItemModel_parent) == 0 {
            self.storeVector(model + field::ItemModel_previousPosition, position);
            self.storeVector(model + field::ItemModel_position, position);
            self.storeVector(
                ((object + field::HeldObject_hit) + 80) + field::Hitbox_position,
                position,
            );
        }
    }
    pub(crate) fn setItemRotation(&self, model: i32, rotation: i32, object: i32) {
        if self.i32(model + field::ItemModel_parent) == 0 {
            self.storeVector(model + field::ItemModel_rotation, rotation);
            self.storeVector(
                (object + field::HeldObject_hit) + field::Hitbox_rotation,
                rotation,
            );
        }
    }
    pub(crate) fn enableItemHit(&self, object: i32) {
        if !((self.u32(object + field::HeldObject_flags) & 64) != 0) {
            self.registerHitbox(object + field::HeldObject_hit);
            {
                let place = object + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 64);
            };
            self.advanceHitSerial(object);
        }
    }
    pub(crate) fn disableItemHit(&self, object: i32) {
        if (self.u32(object + field::HeldObject_flags) & 64) != 0 {
            self.unregisterHitbox(object + field::HeldObject_hit);
            {
                let place = object + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!64) as u32));
            };
        }
    }
    pub(crate) fn enableNearbyItem(&self, object: i32) {
        if !((self.u32(object + field::HeldObject_flags) & 128) != 0) {
            self.registerNearbyItem(object);
            {
                let place = object + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 128);
            };
        }
    }
    pub(crate) fn disableNearbyItem(&self, object: i32) {
        if (self.u32(object + field::HeldObject_flags) & 128) != 0 {
            self.unregisterNearbyItem(object);
            {
                let place = object + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & 128);
            };
        }
    }
    pub(crate) fn setItemParameter(&self, object: i32, value: i16) {
        self.put_i16(object + field::HeldObject_parameter, value);
    }
    pub(crate) fn itemFinished(&self, object: i32) -> i32 {
        (self.u32(object + field::HeldObject_flags) & 0x200008) as i32
    }
    pub(crate) fn itemVisible(&self, item: i32) -> i32 {
        let mut position: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut range: f32 = 0.0f32;
        let mut maxHeight: f32 = 0.0f32;
        if (self.i32((item + field::HeldObject_model) + field::ItemModel_parent) != 0)
            && !((self.u32(
                self.i32((item + field::HeldObject_model) + field::ItemModel_parent)
                    + field::ActorModel_state,
            ) & 256)
                != 0)
        {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 0x8000);
            };
            return 0;
        }
        position = if ((self.u32(item + field::HeldObject_flags) & 4096) != 0)
            && (self.i32((item + field::HeldObject_model) + field::ItemModel_parent) != 0)
        {
            self.i32((item + field::HeldObject_model) + field::ItemModel_parent)
                + field::ActorModel_position
        } else {
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position
        };
        distance = ((self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_y)
            - self.f32(position + field::Vec4_y)) as f32)
            .abs();
        if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
            range = 1000.0f32 * 1000.0f32;
            maxHeight = 700.0f32;
        } else {
            range = 2500.0f32 * 2500.0f32;
            maxHeight = 1500.0f32;
        }
        if distance > maxHeight {
            return 0;
        }
        dx = self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_x)
            - self.f32(position + field::Vec4_x);
        dz = self.f32((self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_z)
            - self.f32(position + field::Vec4_z);
        distance = (dx * dx) + (dz * dz);
        if (self.mapPositionVisible(position, item + field::HeldObject_visibilityCell) != 0)
            && (distance < range)
        {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
            };
            return 1;
        }
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 0x8000);
        };
        0
    }
    pub(crate) fn drawItem(&self, item: i32) {
        if self.itemVisible(item) != 0 {
            self.updateItemModel(item + field::HeldObject_model, 4098);
            self.syncItemPosition(item + field::HeldObject_model, item);
        }
    }
    pub(crate) fn syncItemPosition(&self, model: i32, object: i32) {
        let mut position: i32 = 0;
        self.transformItemModel(model);
        position = ((object + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.storeVector(position, model + field::ItemModel_previousPosition);
    }
}
