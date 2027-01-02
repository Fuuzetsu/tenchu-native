use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn changeItemOwner7(&self, item: i32, owner: i32) {
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
            owner,
        );
        self.setItemAction(
            item,
            self.i32(
                self.i32(
                    (data::itemTypes
                        + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            - 10000)
                            * 12)
                        + field::ItemType_actions,
                ) + 28,
            ),
        );
    }
    pub(crate) fn changeItemOwner8(&self, item: i32, owner: i32) {
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
            owner,
        );
        self.setItemAction(
            item,
            self.i32(
                self.i32(
                    (data::itemTypes
                        + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            - 10000)
                            * 12)
                        + field::ItemType_actions,
                ) + 32,
            ),
        );
    }
    pub(crate) fn drawItemLineAlternate(&self, task: i32) {
        let item: i32 = task;
        self.dispatch(self.i32(item + field::HeldObject_drawLine), &[item as i32]);
    }
    pub(crate) fn skipItemLineAlternate(&self, task: i32) {}
    pub(crate) fn itemRemovalPending(&self, item: i32) -> i32 {
        (self.u32(item + field::HeldObject_flags) & 8) as i32
    }
    pub(crate) fn itemAttached(&self, item: i32) -> i32 {
        (self.u32(item + field::HeldObject_flags) & 0x4000) as i32
    }
    pub(crate) fn itemSpent(&self, item: i32) -> i32 {
        (self.u32(item + field::HeldObject_flags) & 1024) as i32
    }
    pub(crate) fn itemLaunchState(&self, item: i32) -> i32 {
        if self.itemRemovalPending(item) != 0 {
            return 1;
        }
        if self.itemSpent(item) != 0 {
            return 1;
        }
        if self.itemAttached(item) != 0 { 2 } else { 0 }
    }
    pub(crate) fn updateStageItem(&self, item: i32) {
        if self.checkItemGround(item) == 2 {
            self.setItemAction(item, data::fallStageItem);
            self.put_i8(item + field::HeldObject_mode, 10);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!4) as u32));
            };
        }
        self.drawItem(item);
        self.itemPending(item);
        if !(self.nextItemHitPhase(item) != 0) {
            self.refreshPickup(item);
        }
    }
    pub(crate) fn giveItemToActor(&self, item: i32, actor: i32, model: i32) {
        if item != 0 {
            self.put_i32(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                actor,
            );
            self.put_i16(
                item + field::HeldObject_parameter,
                self.i32(actor + field::Actor_action) as i16,
            );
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
                    ) + 0,
                ),
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 4096);
            };
        }
    }
    pub(crate) fn tossAside(&self, item: i32) {
        let mut yaw: f32 = 0.0f32;
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(
                    item + field::HeldObject_speed,
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        9.600000381469727f32
                    } else {
                        8.0f32
                    },
                );
                yaw = self.addYaw(
                    self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
                    1.5707963705062866f32,
                );
                self.put_f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    yaw,
                );
                self.put_f32(
                    ((item + 592) + field::HeldObject_direction) + field::Vec4_x,
                    -self.angleSin(yaw) * 2.0f32,
                );
                self.put_f32(
                    ((item + 592) + field::HeldObject_direction) + field::Vec4_z,
                    -self.angleCos(yaw) * 2.0f32,
                );
                self.put_f32(
                    ((item + 592) + field::HeldObject_direction) + field::Vec4_y,
                    self.put_f32(
                        ((item + 592) + field::HeldObject_direction) + field::Vec4_w,
                        0.0f32,
                    ),
                );
                self.normalizeInPlace((item + 592) + field::HeldObject_direction);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -6.0f32);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!4) as u32));
                };
                self.put_i16(item + field::HeldObject_bounces, 0);
                self.clearHitVolume(item + field::HeldObject_hit, 0);
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
            }
            _ => {}
        }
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
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
            self.addYaw(
                self.f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x),
                20.0f32 * 0.01745329238474369f32,
            ),
        );
        self.updateDroppedItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn tossItemFrom(&self, item: i32, actor: i32) {
        self.setItemAction(item, data::tossAside);
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
            actor,
        );
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) & ((!32) as u32));
        };
    }
    pub(crate) fn spinItem(&self, item: i32) {
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
            self.addYaw(
                self.f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x),
                20.0f32 * 0.01745329238474369f32,
            ),
        );
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
    }
    pub(crate) fn attachProp(&self, item: i32) {
        let parent: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
            + field::Actor_model;
        self.setItemParent(
            item + field::HeldObject_model,
            parent,
            self.i16(item + field::HeldObject_joint) as i32,
            0,
        );
        self.setItemAction(
            item,
            self.i32(
                self.i32(
                    (data::itemTypes
                        + ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            - 10000)
                            * 12)
                        + field::ItemType_actions,
                ) + 4,
            ),
        );
    }
    pub(crate) fn drawProp(&self, item: i32) {
        self.drawItem(item);
    }
    pub(crate) fn drawShotAlternate(&self, task: i32) {
        self.drawShotModel(task);
    }
    pub(crate) fn drawShotModel(&self, item: i32) {
        if self.itemVisible(item) != 0 {
            self.updateItemModel(item + field::HeldObject_model, 4098);
        }
    }
    pub(crate) fn drawFlyingModel(&self, item: i32) {
        self.updateItemModel(item + field::HeldObject_model, 4098);
        self.syncItemPosition(item + field::HeldObject_model, item);
    }
    pub(crate) fn drawFlyingAlternate(&self, task: i32) {
        let item: i32 = task;
        self.updateItemModel(item + field::HeldObject_model, 4098);
        self.syncItemPosition(item + field::HeldObject_model, item);
    }
    pub(crate) fn pickupInterrupted(&self, item: i32) -> i32 {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let interrupted: i32 = (((self.i16(item + field::HeldObject_parameter) as i32)
            != self.i32(owner + field::Actor_action))
            || ((self.u64(owner + field::Actor_statusFlags) & 0x1000000) != 0))
            as i32;
        interrupted
    }
    pub(crate) fn holdStageItem(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        if self.pickupInterrupted(item) != 0 {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!32) as u32));
            };
            self.setItemAction(item, data::updateStageItem);
            self.preparePickup(item);
        }
        self.drawItem(item);
    }
    pub(crate) fn holdDropItem(&self, item: i32) {
        if self.pickupInterrupted(item) != 0 {
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!36) as u32));
            };
            self.setItemAction(item, data::tossAside);
        }
        self.drawItem(item);
    }
    pub(crate) fn reservePickup(&self, item: i32, actor: i32, toss: i32) {
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
            actor,
        );
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 32);
        };
        self.put_i16(
            item + field::HeldObject_parameter,
            self.i32(actor + field::Actor_action) as i16,
        );
        self.setItemAction(
            item,
            if toss != 0 {
                data::holdDropItem
            } else {
                data::holdStageItem
            },
        );
    }
    pub(crate) fn itemContactTarget(&self, item: i32) -> i32 {
        let mut angle: f32 = 0.0f32;
        let target: i32 = self.i32((item + field::HeldObject_hit) + field::Hitbox_contactActor);
        if !(target != 0) {
            return 0;
        }
        if ((self.u32(item + field::HeldObject_flags) & 512) != 0)
            && (target == self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner))
        {
            return 0;
        }
        if self.i8((item + field::HeldObject_hit) + field::Hitbox_contactKind) != 0 {
            return target;
        }
        if !(self.isCombatantId(self.i16(target + field::Actor_id)) != 0) {
            return 0;
        }
        if (self.isCombatantId(self.i16(target + field::Actor_id)) != 0)
            && ((self.u64(target + field::Actor_actionFlags) & (1 as u64).wrapping_shl(46)) != 0)
        {
            angle = self.relativeBearing(
                self.f32((target + field::Actor_position) + field::Vec4_x)
                    - self.f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_x,
                    ),
                self.f32((target + field::Actor_position) + field::Vec4_z)
                    - self.f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_z,
                    ),
                self.f32((target + field::Actor_rotation) + field::Vec4_y),
            );
            if (angle >= -1.5707963705062866f32) && (angle <= 1.5707963705062866f32) {
                self.changeItemOwner8(item, target);
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 512);
                };
                return 0;
            }
        }
        target
    }
}
