use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn blast10031(&self, item: i32) {
        let locals = self.locals(16);
        let offset = locals.at(0);
        let mut origin: i32 = 0;
        let mut p: i32 = 0;
        let mut radius: f32 = 0.0f32;
        let mut p2: i32 = 0;
        self.defaultVector(offset);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x10026051,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        45.0f32,
                    );
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.advanceHitSerial(item);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            9
                        } else {
                            11
                        }) as i16,
                    );
                    self.enableItemHit(item);
                    if self.i32(item + field::HeldObject_attachedTo) != 0 {
                        if self.i32((item + field::HeldObject_model) + field::ItemModel_parent) != 0
                        {
                            self.jointPosition(
                                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                                self.i32(
                                    (item + field::HeldObject_model) + field::ItemModel_parent,
                                ),
                                self.u16((item + field::HeldObject_model) + field::ItemModel_joint)
                                    as i32,
                            );
                        } else {
                            origin = (self.i32(item + field::HeldObject_attachedTo) + 80)
                                + field::Actor_collisionCenter;
                            self.storeVector(
                                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                                origin,
                            );
                            p = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                            self.addXYZ(
                                p,
                                p,
                                (item + field::HeldObject_model) + field::ItemModel_position,
                            );
                        }
                    }
                    self.playBlast(
                        item,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        65,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.markItemForRemoval(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        if !(self.i32(item + field::HeldObject_attachedTo) != 0) {
            radius = self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius);
            p2 = offset;
            self.scaleXYZ(p2, radius, item + field::HeldObject_contactNormal);
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_x,
                self.f32(
                    ((item + field::HeldObject_model) + field::ItemModel_position) + field::Vec4_x,
                ) + self.f32(offset + field::Vec4_x),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_z,
                self.f32(
                    ((item + field::HeldObject_model) + field::ItemModel_position) + field::Vec4_z,
                ) + self.f32(offset + field::Vec4_z),
            );
        }
        if !(self.nextItemHitPhase(item) != 0) {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                120.0f32,
                0,
            );
        }
    }
    pub(crate) fn monitorItem10031(&self, item: i32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if !(owner != 0) {
            return;
        }
        if (self.u64(owner + field::Actor_statusFlags) & 0x40801000000) != 0 {
            self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
            return;
        }
        if self.u32(item + field::HeldObject_flags) == 32 {
            return;
        }
        if (self.i16(item + field::HeldObject_timer) as i32) > 0 {
            self.put_i16(
                item + field::HeldObject_timer,
                self.i16(item + field::HeldObject_timer).wrapping_sub(1),
            );
            return;
        }
        if !(self.mapPositionVisible(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            item + field::HeldObject_visibilityCell,
        ) != 0)
        {
            return;
        }
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 0x10020);
        };
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
            0,
        );
        self.setItemAction(item, data::blast10031);
        self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
    }
    pub(crate) fn landItem10031(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        if self.i32((item + field::HeldObject_model) + field::ItemModel_parent) == 0 {
            match self.i16(item + field::HeldObject_step) as i32 {
                0 => {
                    if self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
                    ) > -0.30000001192092896f32
                    {
                        self.put_f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_x,
                            3.1415927410125732f32 / 3.0f32,
                        );
                        self.setItemRotation(
                            item + field::HeldObject_model,
                            (item + field::HeldObject_hit) + field::Hitbox_rotation,
                            item,
                        );
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                }
                _ => {}
            }
            if self.checkItemGround(item) == 2 {
                self.setItemAction(item, data::ricochetItem10031);
                self.put_i8(item + field::HeldObject_mode, 10);
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!4) as u32));
                };
            }
            self.drawItem(item);
            if !(self.nextItemHitPhase(item) != 0) {
                self.zeroVector(direction);
                self.setBodyCylinder(item + field::HeldObject_hit, 20.0f32, -20.0f32, direction);
            }
        } else {
            if !(self.i32(item + field::HeldObject_attachedTo) != 0) {
                self.markItemForRemoval(item);
                return;
            }
            if (self.u64(self.i32(item + field::HeldObject_attachedTo) + field::Actor_statusFlags)
                & 0x40801000000)
                != 0
            {
                self.markItemForRemoval(item);
                return;
            }
            self.drawItem(item);
            self.put_i32(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                0,
            );
        }
        self.itemPending(item);
    }
    pub(crate) fn drawGrabObject(&self, item: i32) {
        let actor: i32 = self.i32(item + field::HeldObject_attachedTo);
        if (self.u64(actor + field::Actor_statusFlags) & 0x40801000000) != 0 {
            self.markItemForRemoval(item);
            return;
        }
        if self.i32(actor + field::Actor_action)
            != (self.i16(item + field::HeldObject_parameter) as i32)
        {
            self.markItemForRemoval(item);
            return;
        }
        self.drawItem(item);
    }
    pub(crate) fn attachGrabObject(&self, item: i32, actor: i32, joint: i32, action: i32) {
        let locals = self.locals(32);
        let position = locals.at(0);
        let rotation = locals.at(16);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, -7.0f32);
        self.put_f32(position + 8, -8.0f32);
        self.put_f32(position + 12, 1.0f32);
        self.memset(rotation, 0, 16);
        self.put_f32(rotation + 0, -1.5707963705062866f32);
        self.put_f32(rotation + 4, 3.1415927410125732f32);
        self.put_f32(rotation + 8, 0.0f32);
        self.put_f32(rotation + 12, 0.0f32);
        self.setItemAction(item, data::drawGrabObject);
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 6144);
        };
        self.put_i32(item + field::HeldObject_attachedTo, actor);
        self.put_i16(item + field::HeldObject_joint, joint as i16);
        self.setItemParent(item + field::HeldObject_model, 0, 0, 0);
        self.setItemRotation(item + field::HeldObject_model, rotation, item);
        self.setItemPosition(item + field::HeldObject_model, position, item);
        self.setItemParent(
            item + field::HeldObject_model,
            actor + field::Actor_model,
            joint,
            0,
        );
        self.put_f32(
            ((item + field::HeldObject_model) + field::ItemModel_position) + field::Vec4_w,
            1.0f32,
        );
        self.put_i16(item + field::HeldObject_parameter, action as i16);
    }
    pub(crate) fn tickAttachedCharge(&self, item: i32) {
        if (self.u64(self.i32(item + field::HeldObject_attachedTo) + field::Actor_statusFlags)
            & 0x40801000000)
            != 0
        {
            self.markItemForRemoval(item);
            return;
        }
        if ({
            let place = item + field::HeldObject_timer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.jointPosition(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                self.i32((item + field::HeldObject_model) + field::ItemModel_parent),
                self.u16((item + field::HeldObject_model) + field::ItemModel_joint) as i32,
            );
            self.setItemPosition(
                item + field::HeldObject_model,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                item,
            );
            self.setItemParent(item + field::HeldObject_model, 0, 0, 0);
            self.setItemAction(item, data::blast10089);
            return;
        }
        self.requestItemLoop(self.i32(data::itemLoops + 4), item);
        self.drawItem(item);
    }
    pub(crate) fn attachTimedCharge(&self, item: i32, actor: i32, joint: i32) {
        let locals = self.locals(32);
        let position = locals.at(0);
        let rotation = locals.at(16);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        self.put_f32(position + 4, -7.0f32);
        self.put_f32(position + 8, -8.0f32);
        self.put_f32(position + 12, 1.0f32);
        self.memset(rotation, 0, 16);
        self.put_f32(rotation + 0, -1.5707963705062866f32);
        self.put_f32(rotation + 4, 3.1415927410125732f32);
        self.put_f32(rotation + 8, 0.0f32);
        self.put_f32(rotation + 12, 0.0f32);
        self.createEffect(62, 0, 0, item, 0);
        self.setItemAction(item, data::tickAttachedCharge);
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 6144);
        };
        self.put_i32(item + field::HeldObject_attachedTo, actor);
        self.put_i16(item + field::HeldObject_joint, joint as i16);
        self.setItemRotation(item + field::HeldObject_model, rotation, item);
        self.setItemPosition(item + field::HeldObject_model, position, item);
        self.setItemParent(
            item + field::HeldObject_model,
            actor + field::Actor_model,
            joint,
            0,
        );
        self.put_f32(
            ((item + field::HeldObject_model) + field::ItemModel_position) + field::Vec4_w,
            1.0f32,
        );
        self.put_i16(
            item + field::HeldObject_timer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                100
            } else {
                120
            }) as i16,
        );
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
            0,
        );
        self.clearHitVolume(item + field::HeldObject_hit, 0);
        self.disableItemHit(item);
    }
    pub(crate) fn spinAttachedItem(&self, item: i32) {
        let locals = self.locals(80);
        let transform = locals.at(0);
        let offset = locals.at(64);
        let mut actor: i32 = 0;
        let mut position: i32 = 0;
        self.memset(offset, 0, 16);
        self.put_f32(offset + 0, 0.0f32);
        self.put_f32(offset + 4, -17.0f32);
        self.put_f32(offset + 8, 0.0f32);
        self.put_f32(offset + 12, 1.0f32);
        actor = self.i32(item + field::HeldObject_attachedTo);
        if (self.u64(actor + field::Actor_statusFlags) & 0x200000000) != 0 {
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
                    ) + 16,
                ),
            );
            self.put_f32(
                item + field::HeldObject_dropYaw,
                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            );
            self.put_i16(item + field::HeldObject_bounces, 0);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!4096) as u32));
            };
            return;
        }
        if self.i32(actor + field::Actor_action) != 106 {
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
                    ) + 16,
                ),
            );
            self.put_f32(
                item + field::HeldObject_dropYaw,
                self.addYaw(
                    self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
                    1.8849557638168335f32 * (1.0f32 + self.randomFraction()),
                ),
            );
            self.put_i16(item + field::HeldObject_bounces, 0);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!4096) as u32));
            };
            return;
        }
        self.jointMatrix(
            transform,
            actor + field::Actor_model,
            self.i16(item + field::HeldObject_joint) as i32,
            0,
        );
        self.loadTransform(transform);
        position = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.transformVector(position, offset);
        self.put_f32(
            (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_w,
            1.0f32,
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
            self.wrapAngle(
                ((90.0f64 * (0.01745329238474369f32 as f64))
                    + (self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ) as f64)) as f32,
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
        self.drawItem(item);
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
            0,
        );
        self.requestItemLoop(self.i32(data::itemLoops), item);
    }
    pub(crate) fn attachSpinningItem(&self, item: i32, actor: i32, joint: i32) {
        self.setItemAction(item, data::spinAttachedItem);
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 6144);
        };
        self.put_i32(item + field::HeldObject_attachedTo, actor);
        self.put_i16(item + field::HeldObject_joint, joint as i16);
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
            0,
        );
        self.clearHitVolume(item + field::HeldObject_hit, 0);
        self.disableItemHit(item);
    }
    pub(crate) fn startNoiseItem(&self, item: i32, attached: i32) {
        self.playSoundAtActor(73, item);
        if attached != 0 {
            self.emitNoise(
                self.i32(item + field::HeldObject_attachedTo) + field::Actor_position,
                (900 * 900) as f32,
                1,
                7,
            );
        } else {
            self.emitNoise(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                (900 * 900) as f32,
                1,
                7,
            );
        }
        self.put_i16(
            item + field::HeldObject_timer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                500
            } else {
                600
            }) as i16,
        );
        self.put_i16(
            item + field::HeldObject_step,
            self.i16(item + field::HeldObject_step).wrapping_add(1),
        );
    }
    pub(crate) fn landItem10010(&self, item: i32) {
        let locals = self.locals(16);
        let mut interval: i32 = 0;
        let direction = locals.at(0);
        if self.i32((item + field::HeldObject_model) + field::ItemModel_parent) == 0 {
            match self.i16(item + field::HeldObject_step) as i32 {
                0 => {
                    self.startNoiseItem(item, 0);
                }
                1 => {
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
                }
                2 => {
                    if (self.i16(item + field::HeldObject_timer) as i32) > 39 {
                        self.markItemForRemoval(item);
                        return;
                    }
                    interval = ((self.i16(item + field::HeldObject_timer) as i32) / 10) + 1;
                    if (({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        % interval)
                        == 0
                    {
                        self.drawItem(item);
                    }
                    return;
                }
                _ => {}
            }
            if self.checkItemGround(item) == 2 {
                self.setItemAction(item, data::ricochetItem10031);
                self.put_i8(item + field::HeldObject_mode, 10);
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!4) as u32));
                };
            }
            self.drawItem(item);
            if !(self.nextItemHitPhase(item) != 0) {
                self.zeroVector(direction);
                self.setBodyCylinder(item + field::HeldObject_hit, 20.0f32, -20.0f32, direction);
            }
        } else {
            if self.i32(item + field::HeldObject_attachedTo) != 0 {
                match self.i16(item + field::HeldObject_step) as i32 {
                    0 => {
                        self.startNoiseItem(item, 1);
                    }
                    1 => {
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
                    }
                    2 => {
                        if (self.i16(item + field::HeldObject_timer) as i32) > 39 {
                            self.markItemForRemoval(item);
                            return;
                        }
                        interval = ((self.i16(item + field::HeldObject_timer) as i32) / 10) + 1;
                        if (({
                            let place = item + field::HeldObject_timer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_add(1));
                            prior_value
                        } as i32)
                            % interval)
                            == 0
                        {
                            self.drawItem(item);
                        }
                        return;
                    }
                    _ => {}
                }
            } else {
                self.markItemForRemoval(item);
                return;
            }
            if (self.u64(self.i32(item + field::HeldObject_attachedTo) + field::Actor_statusFlags)
                & 0x40801000000)
                != 0
            {
                self.markItemForRemoval(item);
                return;
            }
            self.drawItem(item);
            self.put_i32(
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                0,
            );
        }
    }
}
