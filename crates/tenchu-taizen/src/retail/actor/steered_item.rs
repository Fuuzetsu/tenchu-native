use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn runAlongGround(&self, item: i32, velocity: i32, position: i32, fall: i32) {
        let mut result: i32 = 0;
        self.put_f32(
            velocity + field::Vec4_x,
            8.0f32
                * -self.angleSin(self.f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                )),
        );
        self.put_f32(
            velocity + field::Vec4_z,
            8.0f32
                * -self.angleCos(self.f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                )),
        );
        self.put_f32(
            velocity + field::Vec4_y,
            self.put_f32(velocity + field::Vec4_w, 0.0f32),
        );
        if fall == 17 {
            {
                let place = item + field::HeldObject_flightDistance;
                self.put_f32(place, self.f32(place) + 8.0f32);
            };
        }
        result = self.moveGroundItem(item, velocity, position);
        if (result & 1) != 0 {
            self.put_i16(item + field::HeldObject_step, 20);
        } else if (result & 4) != 0 {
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
                    ) + 36,
                ),
            );
        } else if (result & 2) != 0 {
            self.put_f32(item + field::HeldObject_groundSpeed, 8.0f32);
            self.put_f32(item + field::HeldObject_bounceVelocity, 8.0f32);
            self.put_i16(item + field::HeldObject_step, fall as i16);
        }
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
    }
    pub(crate) fn beginGroundFall(&self, item: i32, velocity: i32) {
        self.zeroVector(velocity);
        {
            let place = item + field::HeldObject_groundSpeed;
            self.put_f32(place, self.f32(place) * 0.8999999761581421f32);
        };
        {
            let place = item + field::HeldObject_bounceVelocity;
            self.put_f32(place, self.f32(place) + 0.20000000298023224f32);
        };
        if self.f32(item + field::HeldObject_bounceVelocity) > 20.0f32 {
            self.put_f32(item + field::HeldObject_bounceVelocity, 20.0f32);
        }
        self.put_f32(
            velocity + field::Vec4_x,
            self.f32(item + field::HeldObject_groundSpeed)
                * -self.angleSin(self.f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                )),
        );
        self.put_f32(
            velocity + field::Vec4_z,
            self.f32(item + field::HeldObject_groundSpeed)
                * -self.angleCos(self.f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                )),
        );
        self.put_f32(
            velocity + field::Vec4_y,
            self.f32(item + field::HeldObject_bounceVelocity),
        );
        if !(self.nextItemHitPhase(item) != 0) {
            self.setBodySphere(
                item + field::HeldObject_hit,
                10.0f32,
                (item + 592) + field::HeldObject_offset,
            );
        }
    }
    pub(crate) fn finishGroundFall(&self, item: i32, velocity: i32, position: i32, next: i32) {
        let result: i32 = self.moveGroundItem(item, velocity, position);
        if (result & 4) != 0 {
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
                    ) + 36,
                ),
            );
        } else if !((result & 2) != 0) {
            self.put_i16(item + field::HeldObject_step, next as i16);
        }
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
    }
    pub(crate) fn limitSteering(&self, turn: f32) -> f32 {
        if turn <= (-4.0f32 * 0.01745329238474369f32) {
            return -4.0f32 * 0.01745329238474369f32;
        }
        if turn >= (4.0f32 * 0.01745329238474369f32) {
            return 4.0f32 * 0.01745329238474369f32;
        }
        turn
    }
    pub(crate) fn landItem10038(&self, item: i32) {
        let locals = self.locals(32);
        let mut owner: i32 = 0;
        let velocity = locals.at(0);
        let position = locals.at(16);
        let mut turn: f32 = 0.0f32;
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(velocity);
        self.defaultVector(position);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.zeroVector(position);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            2160.0f32
                        } else {
                            1800.0f32
                        }) as i16,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        20.0f32,
                    );
                    self.setItemRotation(
                        item + field::HeldObject_model,
                        owner + field::Actor_collisionRotation,
                        item,
                    );
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    self.clearHitVolume(item + field::HeldObject_hit, 1);
                    self.setBodySphere(item + field::HeldObject_hit, 10.0f32, position);
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        0.0f32,
                    );
                    self.zeroVector((item + 592) + field::HeldObject_offset);
                    self.enableItemHit(item);
                    self.createEffect(62, 0, 0, item, 0);
                    self.put_i16(item + field::HeldObject_loopSlot, 1);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.requestItemLoop(
                        self.i32(
                            data::itemLoops
                                + (self.i16(item + field::HeldObject_loopSlot) as i32) * 4,
                        ),
                        item,
                    );
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.setBodySphere(
                            item + field::HeldObject_hit,
                            10.0f32,
                            (item + 592) + field::HeldObject_offset,
                        );
                    }
                    if self.itemContactTarget(item) != 0 {
                        self.put_i16(item + field::HeldObject_step, 20);
                        return;
                    }
                    if (({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32) as f32)
                        < (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            720.0f32
                        } else {
                            600.0f32
                        })
                    {
                        if !((self.u32(item + field::HeldObject_flags) & 0x80000) != 0) {
                            self.createEffect(62, 0, 0, item, 0);
                            {
                                let place = item + field::HeldObject_flags;
                                self.put_u32(place, self.u32(place) | 0x80000);
                            };
                        }
                        self.put_i16(item + field::HeldObject_loopSlot, 2);
                    }
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x10000);
                        };
                        self.put_i16(item + field::HeldObject_step, 10);
                        break 'cases1;
                    }
                    if !(owner != 0) {
                        self.put_i16(item + field::HeldObject_step, 10);
                        break 'cases1;
                    }
                    if self.i32(owner + field::Actor_motion) != 123 {
                        self.put_i16(item + field::HeldObject_step, 10);
                        break 'cases1;
                    }
                    if !(self.i16(owner + field::Actor_stick) != 0) {
                        break 'cases1;
                    }
                    turn = self.wrapAngle(
                        self.f32(owner + field::Actor_moveYaw)
                            - self.f32(
                                ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                    + field::Vec4_y,
                            ),
                    );
                    turn = self.limitSteering(turn);
                    self.put_f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                        self.wrapAngle(
                            self.f32(
                                ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                    + field::Vec4_y,
                            ) + turn,
                        ),
                    );
                    self.runAlongGround(item, velocity, position, 5);
                    self.requestItemLoop(self.i32(data::itemLoops + 12), item);
                    break 'cases1;
                }
                5 => {
                    self.requestItemLoop(
                        self.i32(
                            data::itemLoops
                                + (self.i16(item + field::HeldObject_loopSlot) as i32) * 4,
                        ),
                        item,
                    );
                    self.requestItemLoop(self.i32(data::itemLoops + 12), item);
                    self.beginGroundFall(item, velocity);
                    if self.itemContactTarget(item) != 0 {
                        self.put_i16(item + field::HeldObject_step, 20);
                        return;
                    }
                    self.finishGroundFall(item, velocity, position, 1);
                    break 'cases1;
                }
                10 => {
                    self.requestItemLoop(
                        self.i32(
                            data::itemLoops
                                + (self.i16(item + field::HeldObject_loopSlot) as i32) * 4,
                        ),
                        item,
                    );
                    self.requestItemLoop(self.i32(data::itemLoops + 12), item);
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.setBodySphere(
                            item + field::HeldObject_hit,
                            10.0f32,
                            (item + 592) + field::HeldObject_offset,
                        );
                    }
                    if self.itemContactTarget(item) != 0 {
                        self.put_i16(item + field::HeldObject_step, 20);
                        return;
                    }
                    if (({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32) as f32)
                        < (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            720.0f32
                        } else {
                            600.0f32
                        })
                    {
                        if !((self.u32(item + field::HeldObject_flags) & 0x80000) != 0) {
                            {
                                let place = item + field::HeldObject_flags;
                                self.put_u32(place, self.u32(place) | 0x80000);
                            };
                        }
                        self.put_i16(item + field::HeldObject_loopSlot, 2);
                    }
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.playItemSound(item, 62, 0, 10);
                        self.put_i16(item + field::HeldObject_step, 15);
                    }
                    self.runAlongGround(item, velocity, position, 12);
                    break 'cases1;
                }
                12 => {
                    self.requestItemLoop(
                        self.i32(
                            data::itemLoops
                                + (self.i16(item + field::HeldObject_loopSlot) as i32) * 4,
                        ),
                        item,
                    );
                    self.requestItemLoop(self.i32(data::itemLoops + 12), item);
                    self.beginGroundFall(item, velocity);
                    if self.itemContactTarget(item) != 0 {
                        self.put_i16(item + field::HeldObject_step, 20);
                        return;
                    }
                    self.finishGroundFall(item, velocity, position, 10);
                    break 'cases1;
                }
                15 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x26051,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        15.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        100.0f32,
                    );
                    self.advanceHitSerial(item);
                    self.put_f32(item + field::HeldObject_flightDistance, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 16;
                    continue 'cases1;
                }
                16 => {
                    self.requestItemLoop(self.i32(data::itemLoops + 12), item);
                    if self.f32(item + field::HeldObject_flightDistance) > 500.0f32 {
                        self.put_i16(item + field::HeldObject_step, 20);
                        break 'cases1;
                    }
                    self.runAlongGround(item, velocity, position, 17);
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.setHitSphere(
                            item + field::HeldObject_hit,
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            150.0f32,
                            0,
                        );
                    }
                    break 'cases1;
                }
                17 => {
                    self.requestItemLoop(self.i32(data::itemLoops + 12), item);
                    self.beginGroundFall(item, velocity);
                    if self.itemContactTarget(item) != 0 {
                        self.put_i16(item + field::HeldObject_step, 20);
                        return;
                    }
                    self.finishGroundFall(item, velocity, position, 16);
                    break 'cases1;
                }
                20 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x200000);
                    };
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x10000);
                    };
                    self.shakeCameraAt(
                        6.0f32,
                        0.3499999940395355f32,
                        1.0f32,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        50,
                    );
                    self.playItemSound(item, 61, 0, 10);
                    self.emitNoise(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        (2500 * 2500) as f32,
                        2,
                        7,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
                    };
                    self.put_i16(item + field::HeldObject_timer, 5);
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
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
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        50.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        15.0f32,
                    );
                    self.advanceHitSerial(item);
                    self.enableItemHit(item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                21 => {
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
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.setHitSphere(
                            item + field::HeldObject_hit,
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            150.0f32,
                            0,
                        );
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawItem(item);
    }
}
