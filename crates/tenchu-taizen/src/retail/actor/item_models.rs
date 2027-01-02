use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn positionItem10030(&self, item: i32) {
        let mut difference: f32 = 0.0f32;
        let parent: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if (self.i16(item + field::HeldObject_timer) as i32) <= 0 {
            self.put_i16(
                item + field::HeldObject_timer,
                (self.randomBelow(40) + 40) as i16,
            );
            self.put_f32(
                item + field::HeldObject_turnPerFrame,
                (20.0f32 * 0.01745329238474369f32) * self.randomFraction(),
            );
        }
        difference = self.f32(item + field::HeldObject_turnPerFrame)
            - self.f32(item + field::HeldObject_spinSpeed);
        if difference > (0.20000000298023224f32 * 0.01745329238474369f32) {
            {
                let place = item + field::HeldObject_spinSpeed;
                self.put_f32(
                    place,
                    self.f32(place) + (0.20000000298023224f32 * 0.01745329238474369f32),
                );
            };
        } else if difference < (-0.20000000298023224f32 * 0.01745329238474369f32) {
            {
                let place = item + field::HeldObject_spinSpeed;
                self.put_f32(
                    place,
                    self.f32(place) - (0.20000000298023224f32 * 0.01745329238474369f32),
                );
            };
        } else {
            self.put_f32(
                item + field::HeldObject_spinSpeed,
                self.f32(item + field::HeldObject_turnPerFrame),
            );
            self.put_i16(
                item + field::HeldObject_timer,
                self.i16(item + field::HeldObject_timer).wrapping_sub(1),
            );
        }
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
            self.wrapAngle(
                self.f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y)
                    + self.f32(item + field::HeldObject_spinSpeed),
            ),
        );
        self.setItemPosition(
            item + field::HeldObject_model,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            item,
        );
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.rotateMatrixY(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            data::identityMatrix,
            self.f32(
                ((item + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_y,
            ),
        );
        self.rotateMatrixX(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            (item + field::HeldObject_model) + field::ItemModel_transform,
            self.f32(
                ((item + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_x,
            ),
        );
        self.rotateMatrixY(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            (item + field::HeldObject_model) + field::ItemModel_transform,
            self.f32(
                ((parent + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_y,
            ),
        );
        self.translateMatrix(
            (item + field::HeldObject_model) + field::ItemModel_transform,
            (item + field::HeldObject_model) + field::ItemModel_position,
        );
    }
    pub(crate) fn holdItem10030(&self, item: i32) {
        let mut position: i32 = 0;
        let parent: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if self.itemRemovalPending(parent) != 0 {
            self.markItemForRemoval(item);
            return;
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
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                        self.put_u32(place, self.u32(place) | 0x100000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.i32((parent + field::HeldObject_model) + field::ItemModel_parent)
                        != 0)
                    {
                        self.setItemParent(item + field::HeldObject_model, 0, 0, 0);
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
                                ) + 4,
                            ),
                        );
                    } else {
                        self.positionItem10030(item);
                        if !((self.u32(parent + field::HeldObject_flags) & 0x8000) != 0) {
                            self.updateItemModel(item + field::HeldObject_model, 4098);
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn drawSpinningModel(&self, item: i32) {
        if self.itemVisible(item) != 0 {
            self.rotateMatrixY(
                (item + field::HeldObject_model) + field::ItemModel_transform,
                data::identityMatrix,
                self.f32(item + field::HeldObject_modelYaw),
            );
            self.rotateMatrixX(
                (item + field::HeldObject_model) + field::ItemModel_transform,
                (item + field::HeldObject_model) + field::ItemModel_transform,
                self.f32(
                    ((item + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_x,
                ),
            );
            self.rotateMatrixZ(
                (item + field::HeldObject_model) + field::ItemModel_transform,
                (item + field::HeldObject_model) + field::ItemModel_transform,
                self.f32(
                    ((item + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_z,
                ),
            );
            self.rotateMatrixY(
                (item + field::HeldObject_model) + field::ItemModel_transform,
                (item + field::HeldObject_model) + field::ItemModel_transform,
                self.f32(
                    ((item + field::HeldObject_model) + field::ItemModel_rotation) + field::Vec4_y,
                ),
            );
            self.translateMatrix(
                (item + field::HeldObject_model) + field::ItemModel_transform,
                (item + field::HeldObject_model) + field::ItemModel_position,
            );
            self.updateItemModel(item + field::HeldObject_model, 4098);
        }
    }
    pub(crate) fn drawItem10003(&self, item: i32) {
        self.drawSpinningModel(item);
    }
    pub(crate) fn drawItem10003Alternate(&self, task: i32) {
        self.drawSpinningModel(task);
    }
}
