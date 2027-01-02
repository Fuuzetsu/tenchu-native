use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn createStageItem(
        &self,
        id: i32,
        x: f32,
        y: f32,
        z: f32,
        pickupId: i32,
        count: i32,
        mode: i32,
        direction: i32,
    ) -> i32 {
        let locals = self.locals(32);
        let mut item: i32 = 0;
        let yaw = locals.at(0);
        let mut flags: i32 = 0;
        self.memset(yaw, 0, 32);
        self.put_f32(yaw + 0, 0.0f32);
        self.put_f32(yaw + 4, -3.1415927410125732f32 / 4.0f32);
        self.put_f32(yaw + 8, -1.5707963705062866f32);
        self.put_f32(yaw + 12, (-3.0f32 * 3.1415927410125732f32) / 4.0f32);
        self.put_f32(yaw + 16, 3.1415927410125732f32);
        self.put_f32(yaw + 20, (3.0f32 * 3.1415927410125732f32) / 4.0f32);
        self.put_f32(yaw + 24, 1.5707963705062866f32);
        self.put_f32(yaw + 28, 3.1415927410125732f32 / 4.0f32);
        flags = (mode == 14) as i32;
        item = self.allocateItem(data::setupItem, data::setupItem, flags as u16);
        if item != 0 {
            self.zeroVector((item + 592) + field::HeldObject_offset);
            self.zeroVector((item + field::HeldObject_hit) + field::Hitbox_rotation);
            self.put_f32(
                ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                self.f32(yaw + direction * 4),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_x,
                x,
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_y,
                y,
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_z,
                z,
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_w,
                1.0f32,
            );
            self.put_u16(item + field::HeldObject_pickupId, pickupId as u16);
            self.put_u16(item + field::HeldObject_pickupCount, count as u16);
            self.initHitbox(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                (item + field::HeldObject_hit) + field::Hitbox_rotation,
                10.0f32,
                -10.0f32,
                (id as i16) as i32,
                0,
            );
            self.put_i16(item + field::HeldObject_parameter, 0);
            self.put_i16(item + field::HeldObject_joint, 0);
            self.put_i8(item + field::HeldObject_mode, mode as i8);
            self.put_i32(item + field::HeldObject_parent, 0);
            self.put_i16(item + field::HeldObject_step, 0);
        }
        item
    }
    pub(crate) fn initHeldHit(&self, item: i32, actor: i32, id: i32) {
        self.initHitbox(
            item + field::HeldObject_hit,
            (item + 592) + field::HeldObject_offset,
            (item + 592) + field::HeldObject_offset,
            10.0f32,
            -10.0f32,
            (id as i16) as i32,
            actor,
        );
        self.put_u16(item + field::HeldObject_pickupId, 0);
        self.put_u16(item + field::HeldObject_pickupCount, 0);
    }
    pub(crate) fn createHeldObject(
        &self,
        actor: i32,
        id: i32,
        mode: i32,
        joint: i32,
        action: i16,
    ) -> i32 {
        let item: i32 = self.allocateItem(data::setupItem, data::setupItem, 0);
        if item != 0 {
            self.zeroVector((item + 592) + field::HeldObject_offset);
            if mode == 5 {
                match id {
                    0x2714 | 0x271f | 0x2732 | 0x2733 | 0x2739 | 0x2742 | 0x2743 | 0x2745
                    | 0x2748 | 0x274d | 0x274e | 0x2760 | 0x2761 | 0x2762 | 0x2763 => {
                        self.initHitbox(
                            item + field::HeldObject_hit,
                            (item + 592) + field::HeldObject_offset,
                            (item + 592) + field::HeldObject_offset,
                            10.0f32,
                            -10.0f32,
                            0x2774,
                            actor,
                        );
                        self.put_u16(item + field::HeldObject_pickupId, id as u16);
                        self.put_u16(item + field::HeldObject_pickupCount, 1);
                    }
                    _ => {
                        self.initHeldHit(item, actor, id);
                    }
                }
            } else {
                self.initHeldHit(item, actor, id);
            }
            self.put_i16(item + field::HeldObject_shotIndex, 0);
            self.put_i16(item + field::HeldObject_parameter, action);
            self.put_i16(item + field::HeldObject_joint, joint as i16);
            self.put_i8(item + field::HeldObject_mode, mode as i8);
            self.put_i32(item + field::HeldObject_parent, 0);
            self.put_i16(item + field::HeldObject_step, 0);
        }
        item
    }
    pub(crate) fn createChildItem(
        &self,
        actor: i32,
        id: i32,
        mode: i32,
        joint: i32,
        action: i16,
        parent: i32,
    ) -> i32 {
        let item: i32 = self.createHeldObject(actor, id, mode, joint, action);
        if item != 0 {
            self.put_i32(item + field::HeldObject_parent, parent);
        }
        item
    }
    pub(crate) fn updateItem(&self, task: i32) {
        let item: i32 = task;
        if ((((self.u32(item + field::HeldObject_flags) & 24) != 0)
            || ((self.i8(data::itemDelay) as i32) > 0))
            || ((self.i8(data::stopMapTraps) as i32) != 0))
            || (self.f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_y,
            ) >= 3000.0f32)
        {
            self.put_i32(
                ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_update,
                data::cleanupItem,
            );
            self.put_i16(item + field::HeldObject_step, 0);
            self.cleanupItem(task);
            return;
        }
        self.dispatch(self.i32(item + field::HeldObject_update), &[item as i32]);
        self.dispatch(
            self.i32(item + field::HeldObject_afterUpdate),
            &[item as i32],
        );
    }
    pub(crate) fn drawItemAlternate(&self, task: i32) {
        let item: i32 = task;
        if !((self.u32(item + field::HeldObject_flags) & 0x8000) != 0) {
            self.drawItem(item);
        }
    }
    pub(crate) fn itemCleaningUp(&self, item: i32) -> i32 {
        (self.i32(((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_update)
            == data::cleanupItem) as i32
    }
}
