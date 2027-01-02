use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn attachWeaponShot(&self, item: i32) -> i32 {
        let locals = self.locals(32);
        let mut target: i32 = 0;
        let nearest = locals.at(0);
        let point = locals.at(16);
        let mut i: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut p: i32 = 0;
        let mut dst: i32 = 0;
        let mut p2: i32 = 0;
        let mut best: f32 = (1000 * 1000) as f32;
        let mut scale: f32 = if 0 != 0 {
            0.699999988079071f32
        } else {
            -0.699999988079071f32
        };
        let mut joint: i32 = -1;
        self.defaultVector(nearest);
        self.defaultVector(point);
        target = if 0 != 0 {
            self.i32((item + field::HeldObject_hit) + field::Hitbox_contactActor)
        } else {
            self.i32((item + field::HeldObject_hit) + field::Hitbox_lastContact)
        };
        if (target != 0)
            && (!(0 != 0)
                || !(self.i8((item + field::HeldObject_hit) + field::Hitbox_contactKind) != 0))
        {
            if (0 != 0)
                && (target == self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner))
            {
                return 0;
            }
            if (((self.i16(target + field::Actor_id) as i32) > 0)
                && ((self.i16(target + field::Actor_id) as i32) < 6))
                || (((self.i16(target + field::Actor_id) as i32) >= 100)
                    && ((self.i16(target + field::Actor_id) as i32) < 10000))
            {
                if (0 != 0) && ((self.u64(target + field::Actor_actionFlags) & 0x400000000000) != 0)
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
                                ) + 32,
                            ),
                        );
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 512);
                        };
                        return 0;
                    }
                }
                i = 8;
                'cycle1: while i
                    < (self.u16((target + field::Actor_model) + field::ActorModel_jointCount)
                        as i32)
                {
                    self.jointPosition(point, target + field::Actor_model, i);
                    p = point;
                    distance = self.distanceSquaredXYZ(
                        p,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    if distance < best {
                        dst = nearest;
                        self.storeVector(dst, point);
                        best = distance;
                        joint = i;
                    }
                    i = i.wrapping_add(1);
                }
                if joint > -1 {
                    self.put_i32(item + field::HeldObject_attachedTo, target);
                    p2 = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                    self.subtractPosition(p2, nearest);
                    if best > ((20 * 20) as f32) {
                        scale = if 0 != 0 {
                            0.3499999940395355f32
                        } else {
                            -0.3499999940395355f32
                        };
                    }
                    self.scaleVectorXYZ(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        scale,
                    );
                    self.put_f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    if 0 != 0 {
                        self.put_f32(
                            (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                + field::Vec4_w,
                            1.0f32,
                        );
                    } else {
                        {
                            let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                            self.put_u32(place, self.u32(place) & ((!0x100000) as u32));
                        };
                    }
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
                    self.setItemParent(
                        item + field::HeldObject_model,
                        target + field::Actor_model,
                        joint,
                        0,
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
                            ) + 12,
                        ),
                    );
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 6144);
                    };
                    if 0 != 0 {
                        self.put_i16(item + field::HeldObject_timer, 200);
                    }
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    self.disableItemHit(item);
                }
                return self.i32(item + field::HeldObject_attachedTo);
            } else if !(0 != 0) {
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
                        ) + 8,
                    ),
                );
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.clearHitVolume(item + field::HeldObject_hit, 0);
                self.disableItemHit(item);
                return target;
            }
        }
        0
    }
    pub(crate) fn checkItem10031(&self, item: i32) -> i32 {
        let locals = self.locals(32);
        let mut target: i32 = 0;
        let nearest = locals.at(0);
        let point = locals.at(16);
        let mut i: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut p: i32 = 0;
        let mut dst: i32 = 0;
        let mut p2: i32 = 0;
        let mut best: f32 = (1000 * 1000) as f32;
        let mut scale: f32 = if 1 != 0 {
            0.699999988079071f32
        } else {
            -0.699999988079071f32
        };
        let mut joint: i32 = -1;
        self.defaultVector(nearest);
        self.defaultVector(point);
        target = if 1 != 0 {
            self.i32((item + field::HeldObject_hit) + field::Hitbox_contactActor)
        } else {
            self.i32((item + field::HeldObject_hit) + field::Hitbox_lastContact)
        };
        if (target != 0)
            && (!(1 != 0)
                || !(self.i8((item + field::HeldObject_hit) + field::Hitbox_contactKind) != 0))
        {
            if (1 != 0)
                && (target == self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner))
            {
                return 0;
            }
            if (((self.i16(target + field::Actor_id) as i32) > 0)
                && ((self.i16(target + field::Actor_id) as i32) < 6))
                || (((self.i16(target + field::Actor_id) as i32) >= 100)
                    && ((self.i16(target + field::Actor_id) as i32) < 10000))
            {
                if (1 != 0) && ((self.u64(target + field::Actor_actionFlags) & 0x400000000000) != 0)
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
                                ) + 32,
                            ),
                        );
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 512);
                        };
                        return 0;
                    }
                }
                i = 8;
                'cycle1: while i
                    < (self.u16((target + field::Actor_model) + field::ActorModel_jointCount)
                        as i32)
                {
                    self.jointPosition(point, target + field::Actor_model, i);
                    p = point;
                    distance = self.distanceSquaredXYZ(
                        p,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    if distance < best {
                        dst = nearest;
                        self.storeVector(dst, point);
                        best = distance;
                        joint = i;
                    }
                    i = i.wrapping_add(1);
                }
                if joint > -1 {
                    self.put_i32(item + field::HeldObject_attachedTo, target);
                    p2 = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                    self.subtractPosition(p2, nearest);
                    if best > ((20 * 20) as f32) {
                        scale = if 1 != 0 {
                            0.3499999940395355f32
                        } else {
                            -0.3499999940395355f32
                        };
                    }
                    self.scaleVectorXYZ(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        scale,
                    );
                    self.put_f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_w,
                        1.0f32,
                    );
                    if 1 != 0 {
                        self.put_f32(
                            (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                + field::Vec4_w,
                            1.0f32,
                        );
                    } else {
                        {
                            let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                            self.put_u32(place, self.u32(place) & ((!0x100000) as u32));
                        };
                    }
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
                    self.setItemParent(
                        item + field::HeldObject_model,
                        target + field::Actor_model,
                        joint,
                        0,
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
                            ) + 12,
                        ),
                    );
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 6144);
                    };
                    if 1 != 0 {
                        self.put_i16(item + field::HeldObject_timer, 200);
                    }
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    self.disableItemHit(item);
                }
                return self.i32(item + field::HeldObject_attachedTo);
            } else if !(1 != 0) {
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
                        ) + 8,
                    ),
                );
                self.put_i32(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                    0,
                );
                self.clearHitVolume(item + field::HeldObject_hit, 0);
                self.disableItemHit(item);
                return target;
            }
        }
        0
    }
}
