use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn findShotContact(&self, item: i32) -> i32 {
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
        if self.isCombatantId(self.i16(target + field::Actor_id)) != 0 {
            return target;
        }
        0
    }
    pub(crate) fn bounceToss(&self, item: i32, speed: f32) {
        self.put_f32(
            item + field::HeldObject_speed,
            speed + (1.5f32 * self.randomFraction()),
        );
        self.put_f32(
            (item + field::HeldObject_velocity) + field::Vec4_y,
            self.f32(item + field::HeldObject_bounceSpeed),
        );
        {
            let place = item + field::HeldObject_bounceSpeed;
            self.put_f32(
                place,
                self.f32(place) * (0.5f32 + (0.20000000298023224f32 * self.randomFraction())),
            );
        };
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
        self.put_i16(
            item + field::HeldObject_step,
            self.i16(item + field::HeldObject_step).wrapping_add(1),
        );
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) & ((!512) as u32));
        };
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            {
                let place = item + field::HeldObject_speed;
                self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
            };
            {
                let place = item + field::HeldObject_bounceSpeed;
                self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
            };
        }
    }
    pub(crate) fn checkTossGround(&self, item: i32) {
        if self.checkItemGround(item) == 2 {
            self.setItemAction(item, data::throwItem10009);
            self.put_i8(item + field::HeldObject_mode, 10);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!4) as u32));
            };
        }
    }
    pub(crate) fn landItem10039(&self, item: i32) {
        let locals = self.locals(16);
        let mut limit: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let down = locals.at(0);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    limit = 2;
                    speed = 2.0f32;
                    if ({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        < limit
                    {
                        self.bounceToss(item, speed);
                    } else {
                        self.drawItem(item);
                        self.put_i16(item + field::HeldObject_timer, 10);
                        self.put_i16(item + field::HeldObject_step, 2);
                        return;
                    }
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    break 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        <= 0
                    {
                        self.memset(down, 0, 16);
                        self.put_f32(down + 0, 0.0f32);
                        self.put_f32(down + 4, -1.0f32);
                        self.put_f32(down + 8, 0.0f32);
                        self.put_f32(down + 12, 0.0f32);
                        self.playSoundAtActor(74, item);
                        self.trackItem(item);
                        self.put_i16(item + field::HeldObject_timer, 240);
                        self.put_i16(item + field::HeldObject_step, 4);
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.checkTossGround(item);
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.refreshPickup(item);
                    }
                    self.drawItem(item);
                    return;
                }
                4 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        <= 0
                    {
                        self.untrackItem(item);
                        self.put_i16(item + field::HeldObject_step, 5);
                    }
                    self.checkTossGround(item);
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.refreshPickup(item);
                    }
                    self.drawItem(item);
                    return;
                }
                5 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            33
                        } else {
                            40
                        })
                    {
                        self.markItemForRemoval(item);
                    } else if ((self.i16(item + field::HeldObject_timer) as i32)
                        % (((self.i16(item + field::HeldObject_timer) as i32) / 10) + 1))
                        == 0
                    {
                        self.drawItem(item);
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn reboundOffActor(&self, item: i32) {
        let target: i32 = self.findShotContact(item);
        if (target != 0) && (self.i32(item + field::HeldObject_attachedTo) != target) {
            self.put_i32(item + field::HeldObject_attachedTo, target);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) & ((!512) as u32));
            };
            self.put_f32(
                ((item + 592) + field::HeldObject_direction) + field::Vec4_x,
                -(self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_x)
                    * (0.699999988079071f32 + (0.6000000238418579f32 * self.randomFraction()))),
            );
            self.put_f32(
                ((item + 592) + field::HeldObject_direction) + field::Vec4_z,
                -(self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_z)
                    * (0.699999988079071f32 + (0.6000000238418579f32 * self.randomFraction()))),
            );
            self.put_f32(
                ((item + 592) + field::HeldObject_direction) + field::Vec4_w,
                0.0f32,
            );
            self.normalizeInPlace((item + 592) + field::HeldObject_direction);
            {
                let place = item + field::HeldObject_speed;
                self.put_f32(place, self.f32(place) * 0.699999988079071f32);
            };
            self.put_f32(
                ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
                self.addYaw(
                    self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
                    ),
                    3.1415927410125732f32,
                ),
            );
            self.setItemRotation(
                item + field::HeldObject_model,
                (item + field::HeldObject_hit) + field::Hitbox_rotation,
                item,
            );
            {
                let place = item + field::HeldObject_bounces;
                self.put_i16(place, ((self.i16(place) as i32) + 2) as i16);
            };
        }
    }
    pub(crate) fn landItem10009(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        let mut limit: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    limit = 4;
                    speed = 2.0f32;
                    if ({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        < limit
                    {
                        self.bounceToss(item, speed);
                    } else {
                        self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                        self.preparePickup(item);
                        self.put_i16(item + field::HeldObject_step, 2);
                        self.drawItem(item);
                        return;
                    }
                    break 'cases1;
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    break 'cases1;
                }
                2 | 3 => {
                    self.checkTossGround(item);
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.zeroVector(direction);
                        self.setPickupCylinder(item, direction);
                    }
                    self.drawItem(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.reboundOffActor(item);
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn ricochetItem10009(&self, item: i32) {
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.put_f32(
                    ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    self.reflectItem(
                        item,
                        (item + 592) + field::HeldObject_direction,
                        item + field::HeldObject_contactNormal,
                    ),
                );
                self.setItemRotation(
                    item + field::HeldObject_model,
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item,
                );
                self.put_i32(item + field::HeldObject_attachedTo, 0);
                {
                    let place = item + field::HeldObject_speed;
                    self.put_f32(place, self.f32(place) * 0.4000000059604645f32);
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) & ((!512) as u32));
                };
                self.put_i16(
                    item + field::HeldObject_step,
                    self.i16(item + field::HeldObject_step).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.reboundOffActor(item);
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn landMissionItem(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                if ({
                    let place = item + field::HeldObject_bounces;
                    let prior_value = self.i16(place);
                    self.put_i16(place, prior_value.wrapping_sub(1));
                    prior_value
                } as i32)
                    > 0
                {
                    self.put_f32(
                        item + field::HeldObject_speed,
                        4.0f32 + (1.5f32 * self.randomFraction()),
                    );
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        self.f32(item + field::HeldObject_bounceSpeed),
                    );
                    {
                        let place = item + field::HeldObject_bounceSpeed;
                        self.put_f32(
                            place,
                            self.f32(place)
                                * (0.5f32 + (0.20000000298023224f32 * self.randomFraction())),
                        );
                    };
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        {
                            let place = item + field::HeldObject_speed;
                            self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                        };
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                } else {
                    if !((self.u32(item + field::HeldObject_flags) & 0x80000) != 0) {
                        self.createEffect(74, 0, 0, item, 0);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) | 0x80000);
                        };
                    }
                    self.preparePickup(item);
                    self.enableItemHit(item);
                    self.drawItem(item);
                    self.setItemAction(item, data::updateStageItem);
                    return;
                }
            }
            1 => {}
            2 | 3 => {
                if self.checkItemGround(item) == 2 {
                    self.setItemAction(item, data::fallStageItem);
                    self.put_i8(item + field::HeldObject_mode, 10);
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!4) as u32));
                    };
                }
                if !(self.nextItemHitPhase(item) != 0) {
                    self.zeroVector(direction);
                    self.setPickupCylinder(item, direction);
                }
                self.drawItem(item);
                return;
            }
            10 => {}
            _ => {}
        }
        self.horizontalVelocity(item);
        self.updateDroppedItem(item);
        self.drawItem(item);
    }
    pub(crate) fn setTossVerticalSpeed(&self, item: i32) {
        let mut vertical: f32 = 0.0f32;
        let mut choice1 = self.i8(item + field::HeldObject_mode) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    vertical =
                        self.f32(((item + 592) + field::HeldObject_direction) + field::Vec4_y);
                    if vertical <= -0.41999998688697815f32 {
                        vertical = -0.41999998688697815f32;
                    }
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        if vertical < 0.0f32 {
                            26.0f32 * vertical
                        } else {
                            1.600000023841858f32
                        },
                    );
                    choice1 = 8;
                    continue 'cases1;
                }
                8 | 10 => {
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 1.0f32);
                    break 'cases1;
                }
                _ => {
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, -2.0f32);
                    break 'cases1;
                }
            }
            break;
        }
        self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
    }
    pub(crate) fn beginSideToss(&self, item: i32, owner: i32, spin: i32, hit: i32) {
        let mut yaw: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut normal: i32 = 0;
        match self.i8(item + field::HeldObject_mode) as i32 {
            2 => {
                self.put_f32(item + field::HeldObject_speed, 7.0f32);
                yaw = self.addYaw(
                    self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                    (3.1415927410125732f32 * 160.0f32) / 180.0f32,
                );
                side = self.wrapAngle(
                    1.5707963705062866f32
                        + self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                );
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x;
                    self.put_f32(place, self.f32(place) - (30.0f32 * self.angleSin(side)));
                };
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z;
                    self.put_f32(place, self.f32(place) - (30.0f32 * self.angleCos(side)));
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 256);
                };
            }
            1 => {
                self.put_f32(item + field::HeldObject_speed, 7.0f32);
                yaw = self.addYaw(
                    self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                    (-3.1415927410125732f32 * 160.0f32) / 180.0f32,
                );
                side = self.wrapAngle(
                    1.5707963705062866f32
                        + self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                );
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x;
                    self.put_f32(place, self.f32(place) + (30.0f32 * self.angleSin(side)));
                };
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z;
                    self.put_f32(place, self.f32(place) + (30.0f32 * self.angleCos(side)));
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 256);
                };
            }
            8 | 10 => {
                self.put_f32(item + field::HeldObject_speed, 0.0f32);
                yaw = self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y);
            }
            _ => {
                self.put_f32(item + field::HeldObject_speed, 14.0f32);
                yaw = self.addYaw(
                    self.f32((owner + field::Actor_collisionRotation) + field::Vec4_y),
                    3.0f32 * 0.01745329238474369f32,
                );
            }
        }
        self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
        self.put_f32(item + field::HeldObject_gravity, 0.5f32);
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            {
                let place = item + field::HeldObject_speed;
                self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
            };
        }
        self.put_i16(item + field::HeldObject_bounces, 0);
        if spin == 2 {
            self.put_i32(item + field::HeldObject_afterUpdate, data::spinItem);
        }
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
            yaw,
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_x,
            0.0f32,
        );
        self.itemDirection(item, (item + 592) + field::HeldObject_direction, yaw);
        normal = item + field::HeldObject_contactNormal;
        self.normalizeXYZ(normal, (item + 592) + field::HeldObject_direction);
        if spin == 1 {
            self.put_i32(item + field::HeldObject_afterUpdate, data::spinItem);
        }
        self.setTossVerticalSpeed(item);
        if spin == 2 {
            self.zeroVector(hit);
            self.setBodyCylinder(item + field::HeldObject_hit, 10.0f32, -10.0f32, hit);
            self.clearHitVolume(item + field::HeldObject_hit, 0);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 512);
            };
            self.put_i32(item + field::HeldObject_attachedTo, 0);
            self.enableNearbyItem(item);
        }
        self.put_f32(item + field::HeldObject_bounceSpeed, -4.0f32);
        self.put_i16(
            item + field::HeldObject_step,
            self.i16(item + field::HeldObject_step).wrapping_add(1),
        );
    }
    pub(crate) fn throwItem10039(&self, item: i32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginSideToss(item, owner, 0, 0);
            }
            _ => {}
        }
        self.launchVelocity(item, owner + field::Actor_position, 1);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn throwItem10012(&self, item: i32) {
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginSideToss(item, owner, 1, 0);
            }
            _ => {}
        }
        self.launchVelocity(item, owner + field::Actor_position, 1);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn throwItem10009(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let hit = locals.at(0);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        self.defaultVector(hit);
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                self.beginSideToss(item, owner, 2, hit);
            }
            _ => {}
        }
        self.reboundOffActor(item);
        self.launchVelocity(item, owner + field::Actor_position, 1);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn landItem10018(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    self.enableItemHit(item);
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        45.0f32,
                    );
                    self.enableItemHit(item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.checkItemGround(item) == 2 {
                        self.setItemAction(item, data::fallStageItem);
                        self.put_i8(item + field::HeldObject_mode, 10);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!4) as u32));
                        };
                    }
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.zeroVector(direction);
                        self.setBodyCylinder(
                            item + field::HeldObject_hit,
                            10.0f32,
                            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_offset),
                            direction,
                        );
                    }
                    if !(self.findShotContact(item) != 0) {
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
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x10027051,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.advanceHitSerial(item);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            8
                        } else {
                            10
                        }) as i16,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    self.addBlastSource(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        15.0f32,
                        100.0f32,
                        13.0f32,
                    );
                    self.shakeCameraAt(
                        6.0f32,
                        0.3499999940395355f32,
                        1.0f32,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        50,
                    );
                    self.playItemSound(item, 61, 0, 10);
                    self.createEffect(
                        64,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        0,
                        0,
                        0,
                    );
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
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.setHitVolume(
                            item + field::HeldObject_hit,
                            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            150.0f32,
                            -200.0f32,
                            0,
                        );
                    }
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        return;
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.markItemForRemoval(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawItem(item);
    }
    pub(crate) fn landItem10012(&self, item: i32) {
        let locals = self.locals(16);
        let direction = locals.at(0);
        let mut limit: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    limit = 4;
                    speed = 2.0f32;
                    if ({
                        let place = item + field::HeldObject_bounces;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        < limit
                    {
                        self.bounceToss(item, speed);
                        break 'cases1;
                    } else {
                        self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                        self.put_i16(item + field::HeldObject_step, 2);
                        if ((self.u8(self.i32(data::itemPool) + field::ItemPool_activeEffects)
                            as i32)
                            & 1)
                            != 0
                        {
                            self.put_i16(item + field::HeldObject_step, 20);
                        } else {
                            {
                                let place =
                                    self.i32(data::itemPool) + field::ItemPool_activeEffects;
                                self.put_u8(place, ((self.u8(place) as i32) | 1) as u8);
                            };
                        }
                        self.drawItem(item);
                        return;
                    }
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    break 'cases1;
                }
                2 => {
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
                3 => {
                    self.releaseItemModel(item + field::HeldObject_model);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if !(self.initItemModel(item + field::HeldObject_model, 70, 13) != 0) {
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
                            4
                        } else {
                            5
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
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i16(
                            item + field::HeldObject_timer,
                            (20.0f32
                                * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    50.0f32
                                } else {
                                    60.0f32
                                })) as i16,
                        );
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    self.drawItem(item);
                    return;
                }
                6 => {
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
                    self.drawItem(item);
                    return;
                }
                7 => {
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
                        != 0
                    {
                        self.drawItem(item);
                        return;
                    }
                    return;
                }
                20 => {
                    self.preparePickup(item);
                    self.enableItemHit(item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 21;
                    continue 'cases1;
                }
                21 => {
                    if !(self.nextItemHitPhase(item) != 0) {
                        self.zeroVector(direction);
                        self.setPickupCylinder(item, direction);
                    }
                    self.drawItem(item);
                    return;
                }
                _ => {}
            }
            break;
        }
        self.horizontalVelocity(item);
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
    pub(crate) fn beginTimedThrow(&self, item: i32) {
        let locals = self.locals(16);
        let mut yaw: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut normal: i32 = 0;
        let mut direction: i32 = 0;
        let hit = locals.at(0);
        let mut start: i32 = 0;
        self.zeroVector(hit);
        self.put_i32(item + field::HeldObject_afterUpdate, data::updateItem10005);
        self.put_i16(
            item + field::HeldObject_timer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                720.0f32
            } else {
                600.0f32
            }) as i16,
        );
        {
            let place = (item + field::HeldObject_hit) + field::Hitbox_type;
            self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
        };
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 512);
        };
        self.clearHitVolume(item + field::HeldObject_hit, 0);
        self.clearHitVolume(item + field::HeldObject_hit, 1);
        self.setBodySphere(item + field::HeldObject_hit, 20.0f32, hit);
        self.put_f32(
            (item + field::HeldObject_hit) + field::Hitbox_attackPower,
            0.0f32,
        );
        self.enableItemHit(item);
        match self.i8(item + field::HeldObject_mode) as i32 {
            2 => {
                self.put_f32(item + field::HeldObject_speed, 7.0f32);
                yaw = self.addYaw(
                    self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
                    (3.1415927410125732f32 * 160.0f32) / 180.0f32,
                );
                side = self.wrapAngle(
                    1.5707963705062866f32
                        + self.f32(
                            (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + field::Actor_collisionRotation)
                                + field::Vec4_y,
                        ),
                );
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x;
                    self.put_f32(place, self.f32(place) - (30.0f32 * self.angleSin(side)));
                };
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z;
                    self.put_f32(place, self.f32(place) - (30.0f32 * self.angleCos(side)));
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 256);
                };
            }
            1 => {
                self.put_f32(item + field::HeldObject_speed, 7.0f32);
                yaw = self.addYaw(
                    self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
                    (-3.1415927410125732f32 * 160.0f32) / 180.0f32,
                );
                side = self.wrapAngle(
                    1.5707963705062866f32
                        + self.f32(
                            (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + field::Actor_collisionRotation)
                                + field::Vec4_y,
                        ),
                );
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x;
                    self.put_f32(place, self.f32(place) + (30.0f32 * self.angleSin(side)));
                };
                {
                    let place = (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z;
                    self.put_f32(place, self.f32(place) + (30.0f32 * self.angleCos(side)));
                };
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 256);
                };
            }
            8 | 10 => {
                self.put_f32(item + field::HeldObject_speed, 0.0f32);
                yaw = self.f32(
                    (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                        + field::Actor_collisionRotation)
                        + field::Vec4_y,
                );
            }
            11 => {
                self.put_f32(
                    item + field::HeldObject_speed,
                    10.0f32 + (2.0f32 * self.randomFraction()),
                );
                yaw = self.addYaw(
                    self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
                    3.1415927410125732f32,
                );
                start = (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                    + 80)
                    + field::Actor_collisionCenter;
                self.storeVector(
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    start,
                );
                {
                    let place = item + field::HeldObject_flags;
                    self.put_u32(place, self.u32(place) | 0x4100);
                };
            }
            _ => {
                self.put_f32(item + field::HeldObject_speed, 18.0f32);
                yaw = self.addYaw(
                    self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
                    3.0f32 * 0.01745329238474369f32,
                );
            }
        }
        self.put_f32(item + field::HeldObject_drag, 0.05999999865889549f32);
        self.put_f32(item + field::HeldObject_gravity, 0.5f32);
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            {
                let place = item + field::HeldObject_speed;
                self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
            };
        }
        self.itemDirection(item, (item + 592) + field::HeldObject_direction, yaw);
        normal = item + field::HeldObject_contactNormal;
        direction = (item + 592) + field::HeldObject_direction;
        self.scaleXYZ(normal, -1.0f32, direction);
        self.put_i16(item + field::HeldObject_bounces, 0);
        self.setTossVerticalSpeed(item);
        if !((self.u32(item + field::HeldObject_flags) & 0x80000) != 0) {
            self.createEffect(62, 0, 0, item, 0);
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 0x80000);
            };
        }
    }
    pub(crate) fn throwItem10005(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let target = locals.at(0);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.beginTimedThrow(item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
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
                self.f32(target + field::Vec4_x)
                    - self.f32((owner + field::Actor_position) + field::Vec4_x),
            );
            self.put_f32(
                (item + field::HeldObject_velocity) + field::Vec4_z,
                self.f32(target + field::Vec4_z)
                    - self.f32((owner + field::Actor_position) + field::Vec4_z),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_x,
                self.f32((owner + field::Actor_position) + field::Vec4_x),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_z,
                self.f32((owner + field::Actor_position) + field::Vec4_z),
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
        self.updateThrownItem(item);
        self.drawItem(item);
        self.itemReady(item);
    }
}
