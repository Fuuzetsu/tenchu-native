use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn driftItem(&self, item: i32, maxFall: f32) {
        let mut position: i32 = 0;
        self.horizontalVelocity(item);
        if self.f32((item + field::HeldObject_velocity) + field::Vec4_y) < maxFall {
            {
                let place = (item + field::HeldObject_velocity) + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place) + self.f32(item + field::HeldObject_gravity),
                );
            };
        }
        if {
            let place = item + field::HeldObject_speed;
            let changed = self.put_f32(
                place,
                self.f32(place)
                    - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        ((2.0f32 * self.f32(item + field::HeldObject_drag)) * 6.0f32) / 5.0f32
                    } else {
                        2.0f32 * self.f32(item + field::HeldObject_drag)
                    }),
            );
            changed
        } <= 0.0f32
        {
            self.put_f32(item + field::HeldObject_speed, 0.0f32);
        }
        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.accumulateVector(position, item + field::HeldObject_velocity);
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
        self.drawItem(item);
    }
    pub(crate) fn beginItemFade(&self, item: i32, clearUpdate: i32, nearby: i32, flying: i32) {
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 0x200000);
        };
        if clearUpdate != 0 {
            self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
        }
        if flying != 0 {
            {
                let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                self.put_u32(place, self.u32(place) & ((!0x100000) as u32));
            };
        }
        if nearby != 0 {
            self.disableNearbyItem(item);
        } else {
            self.disableItemHit(item);
        }
        if flying != 0 {
            if clearUpdate != 0 {
                self.normalizeInPlace((item + 592) + field::HeldObject_direction);
            }
            {
                let place = item + field::HeldObject_drag;
                self.put_f32(place, self.f32(place) * 0.20000000298023224f32);
            };
        }
        {
            let place = item + field::HeldObject_speed;
            self.put_f32(place, self.f32(place) * 0.0020000000949949026f32);
        };
        {
            let place = (item + field::HeldObject_velocity) + field::Vec4_y;
            self.put_f32(place, self.f32(place) * 0.0020000000949949026f32);
        };
        self.put_f32(
            item + field::HeldObject_gravity,
            if flying != 0 {
                0.019999999552965164f32
            } else {
                0.20000000298023224f32
            },
        );
        self.put_i16(
            item + field::HeldObject_timer,
            (if flying != 0 { 300 } else { 90 }) as i16,
        );
        self.put_i16(
            item + field::HeldObject_step,
            self.i16(item + field::HeldObject_step).wrapping_add(1),
        );
    }
    pub(crate) fn finishStandardItem(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginItemFade(item, 0, 0, 0);
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            return;
        }
        self.driftItem(item, (if 0 != 0 { 1 } else { 2 }) as f32);
    }
    pub(crate) fn finishCommonItem(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginItemFade(item, 1, 0, 0);
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            return;
        }
        self.driftItem(item, (if 0 != 0 { 1 } else { 2 }) as f32);
    }
    pub(crate) fn finishItem10009(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginItemFade(item, 1, 1, 0);
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            return;
        }
        self.driftItem(item, (if 0 != 0 { 1 } else { 2 }) as f32);
    }
    pub(crate) fn finishItem10003(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginItemFade(item, 0, 0, 1);
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            return;
        }
        self.driftItem(item, (if 1 != 0 { 1 } else { 2 }) as f32);
    }
    pub(crate) fn finishFlyingItem(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginItemFade(item, 1, 0, 1);
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            return;
        }
        self.driftItem(item, (if 1 != 0 { 1 } else { 2 }) as f32);
    }
    pub(crate) fn finishItem10055(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginItemFade(item, 1, 0, 1);
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            return;
        }
        self.driftItem(item, (if 1 != 0 { 1 } else { 2 }) as f32);
    }
    pub(crate) fn finishMissionItem(&self, mut item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginItemFade(item, 1, 0, 0);
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            item = self.createHeldObject(0, self.missionEventId(), 19, 0, 0);
            self.registerMissionObject(
                item,
                self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32,
                0,
            );
            self.createEffect(74, 0, 0, item, 0);
            return;
        }
        self.driftItem(item, 2.0f32);
    }
    pub(crate) fn finishItem10038(&self, item: i32) {
        let mut position: i32 = 0;
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x10000);
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x200000);
                };
                self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                self.disableItemHit(item);
                self.zeroVector(item + field::HeldObject_velocity);
                {
                    let place = item + field::HeldObject_speed;
                    self.put_f32(place, self.f32(place) * 0.0020000000949949026f32);
                };
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                self.put_f32(item + field::HeldObject_gravity, 0.20000000298023224f32);
                self.put_i16(item + field::HeldObject_timer, 90);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        {
            let place = ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w;
            self.put_f32(place, self.f32(place) * 0.9900000095367432f32);
        };
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.markItemForRemoval(item);
            return;
        }
        if self.f32((item + field::HeldObject_velocity) + field::Vec4_y) < 2.0f32 {
            {
                let place = (item + field::HeldObject_velocity) + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place) + self.f32(item + field::HeldObject_gravity),
                );
            };
        }
        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.accumulateVector(position, item + field::HeldObject_velocity);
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
        self.drawItem(item);
    }
    pub(crate) fn ricochetItem10064(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    return;
                }
                1 => {
                    self.releaseItemModel(item + field::HeldObject_model);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !(self.initItemModel(item + field::HeldObject_model, 70, 65) != 0) {
                        return;
                    }
                    self.setItemPosition(
                        item + field::HeldObject_model,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item,
                    );
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            58
                        } else {
                            70
                        }) as i16,
                    );
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    {
                        let place = ((item + field::HeldObject_model) + field::ItemModel_color)
                            + field::Vec4_w;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    3.359999895095825f32
                                } else {
                                    2.799999952316284f32
                                }),
                        );
                    };
                    if self.f32(
                        ((item + field::HeldObject_model) + field::ItemModel_color) + field::Vec4_w,
                    ) < 10.0f32
                    {
                        self.markItemForRemoval(item);
                        return;
                    }
                    if (({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        % 4)
                        == 0
                    {
                        return;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawItem(item);
    }
}
