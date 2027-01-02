use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn flightStep(&self, item: i32, owner: i32, step: i32, end: i32, fall: f32) {
        let mut dst: i32 = 0;
        if (self.u32(item + field::HeldObject_flags) & 256) != 0 {
            dst = step;
            self.storeVector(dst, item + field::HeldObject_velocity);
            {
                let place = step + field::Vec4_y;
                self.put_f32(place, self.f32(place) + fall);
            };
            if self.f32(step + field::Vec4_y) > 45.0f32 {
                self.put_f32(step + field::Vec4_y, 45.0f32);
            }
        } else {
            self.defaultVector(end);
            self.put_f32(
                end + field::Vec4_x,
                self.f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x,
                ) + self.f32((item + field::HeldObject_velocity) + field::Vec4_x),
            );
            self.put_f32(
                end + field::Vec4_z,
                self.f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z,
                ) + self.f32((item + field::HeldObject_velocity) + field::Vec4_z),
            );
            self.put_f32(
                step + field::Vec4_x,
                self.f32(end + field::Vec4_x)
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                step + field::Vec4_y,
                self.f32((item + field::HeldObject_velocity) + field::Vec4_y),
            );
            self.put_f32(
                step + field::Vec4_z,
                self.f32(end + field::Vec4_z)
                    - self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_x,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_x),
            );
            self.put_f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_z,
                self.f32(((owner + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            {
                let place = item + field::HeldObject_flags;
                self.put_u32(place, self.u32(place) | 256);
            };
        }
    }
    pub(crate) fn throwItem10006(&self, item: i32) {
        self.throwArcingItem(item, 0x406000f, 1.0f32, 1, 0, 2);
        self.drawFlyingModel(item);
    }
    pub(crate) fn throwItem10088(&self, item: i32) {
        self.throwArcingItem(item, 0x40204c0, 10.0f32, 1, 1, 3);
        self.drawItem(item);
    }
    pub(crate) fn throwItem10089(&self, item: i32) {
        self.throwArcingItem(item, 0x4020500, 0.0f32, 0, 1, 3);
        self.drawItem(item);
    }
    pub(crate) fn throwItem10091(&self, item: i32) {
        self.throwArcingItem(item, 0x402000c, 10.0f32, 0, 0, 3);
        self.drawFlyingModel(item);
    }
    pub(crate) fn throwItem10096(&self, item: i32) {
        self.throwArcingItem(item, 0x406000f, 10.0f32, 0, 0, 3);
        self.drawFlyingModel(item);
    }
    pub(crate) fn redirectFlyingItem(&self, item: i32) {
        self.redirectArc(item);
        self.drawFlyingModel(item);
    }
    pub(crate) fn redirectItem10055(&self, item: i32) {
        self.redirectArc(item);
        self.drawItem(item);
    }
    pub(crate) fn throwItem10055(&self, item: i32) {
        let locals = self.locals(80);
        let mut owner: i32 = 0;
        let mut fall: f32 = 0.0f32;
        let target = locals.at(0);
        let step = locals.at(16);
        let offset = locals.at(32);
        let end = locals.at(48);
        let mut p: i32 = 0;
        let mut contact: i32 = 0;
        let mut scale: f32 = 0.0f32;
        let position = locals.at(64);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        fall = 0.0f32;
        self.defaultVector(target);
        self.defaultVector(step);
        self.defaultVector(offset);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 512);
                    };
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        100.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        20.0f32,
                    );
                    self.enableItemHit(item);
                    self.aimItem10055(item, target);
                    p = (item + field::HeldObject_hit) + field::Hitbox_rotation;
                    self.storeVector(p, owner + field::Actor_collisionRotation);
                    self.createEffect(
                        70,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        item + field::HeldObject_slowVelocity,
                        0,
                        0,
                    );
                    self.playSoundAtActor(56, item);
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.put_f32(item + field::HeldObject_flightDistance, 0.0f32);
                    self.put_f32(item + field::HeldObject_flightPhase, 0.0f32);
                    self.put_f32(
                        item + field::HeldObject_shotVerticalSpeed,
                        -0.800000011920929f32,
                    );
                    self.put_f32(item + field::HeldObject_flightScale, 1.0f32);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    {
                        let place = item + field::HeldObject_flightDistance;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self.squareRoot(
                                    self.lengthSquaredXYZ(item + field::HeldObject_velocity),
                                ),
                        );
                    };
                    if self.f32(item + field::HeldObject_flightDistance) < 700.0f32 {
                        self.put_f32(
                            item + field::HeldObject_flightPhase,
                            self.wrapAngle(self.f32(item + field::HeldObject_flightPhase)),
                        );
                        fall = fall
                            + (0.4000000059604645f32
                                * self.angleSin(self.f32(item + field::HeldObject_flightPhase)));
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
                    {
                        let place = item + field::HeldObject_shotVerticalSpeed;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    1.2000000476837158f32 * 0.20000000298023224f32
                                } else {
                                    0.20000000298023224f32
                                }),
                        );
                    };
                    {
                        let place = item + field::HeldObject_flightScale;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    0.002400000113993883f32
                                } else {
                                    0.0020000000949949026f32
                                }),
                        );
                    };
                    if self.f32(item + field::HeldObject_flightScale) < 0.0f32 {
                        self.put_f32(item + field::HeldObject_flightScale, 0.0f32);
                    }
                    fall = fall + self.f32(item + field::HeldObject_shotVerticalSpeed);
                    scale = self.f32(item + field::HeldObject_flightScale);
                    p = item + field::HeldObject_velocity;
                    self.scaleXYZ(p, scale, item + field::HeldObject_velocity);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.flightStep(item, owner, step, end, fall);
        if self.findShotContact(item) != 0 {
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
            return;
        }
        self.defaultVector(position);
        contact = self.traceItemPath(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            step,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        if contact != 0 {
            if contact == 2 {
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
            } else {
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
            }
        } else if !(self.nextItemHitPhase(item) != 0) {
            self.zeroVector(offset);
            self.setBodySphere(item + field::HeldObject_hit, 20.0f32, offset);
        }
        self.drawItem(item);
    }
    pub(crate) fn deflectShot(&self, item: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut contact: i32 = 0;
        match self.i16(item + field::HeldObject_step) as i32 {
            0 => {
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) * -1.0f32);
                };
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 0.0f32);
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                self.normalizeInPlace(item + field::HeldObject_velocity);
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) * 2.0f32);
                };
                {
                    let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) * 2.0f32);
                };
                self.put_f32((item + field::HeldObject_velocity) + field::Vec4_y, 12.0f32);
                self.directionRotation(
                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                    item + field::HeldObject_velocity,
                );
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
        self.defaultVector(position);
        contact = self.traceItemPath(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            item + field::HeldObject_velocity,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        if contact != 0 {
            if contact == 2 {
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
            } else {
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
            }
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                15.0f32,
                0,
            );
        }
    }
    pub(crate) fn deflectFlyingItem(&self, item: i32) {
        self.deflectShot(item);
        self.drawFlyingModel(item);
    }
    pub(crate) fn deflectItem10095(&self, item: i32) {
        self.deflectShot(item);
    }
    pub(crate) fn shotSpeed10095(&self) -> f32 {
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            144.0f32
        } else {
            120.0f32
        }
    }
    pub(crate) fn throwItem10095(&self, item: i32) {
        let locals = self.locals(16);
        let mut owner: i32 = 0;
        let position = locals.at(0);
        let mut contact: i32 = 0;
        let mut lookAt: i32 = 0;
        let mut eye: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let mut velocity: i32 = 0;
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 512);
                    };
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x4020012,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        120.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        30.0f32,
                    );
                    self.enableItemHit(item);
                    self.jointPosition(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        owner + field::Actor_model,
                        self.i16(item + field::HeldObject_joint) as i32,
                    );
                    if (self.isPlayer(owner) != 0)
                        && ((self.i16(owner + field::Actor_stance) as i32) == 40)
                    {
                        eye = self.i32(owner + field::Actor_view) + field::ActorView_eye;
                        lookAt = self.i32(owner + field::Actor_view) + field::ActorView_lookAt;
                        self.subtractVector(
                            (item + 592) + field::HeldObject_direction,
                            lookAt,
                            eye,
                        );
                        self.normalizeInPlace((item + 592) + field::HeldObject_direction);
                    } else {
                        self.put_f32(
                            ((item + 592) + field::HeldObject_direction) + field::Vec4_x,
                            -self.angleSin(self.f32(
                                (self.i32(
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                                ) + field::Actor_collisionRotation)
                                    + field::Vec4_y,
                            )),
                        );
                        self.put_f32(
                            ((item + 592) + field::HeldObject_direction) + field::Vec4_z,
                            -self.angleCos(self.f32(
                                (self.i32(
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
                                ) + field::Actor_collisionRotation)
                                    + field::Vec4_y,
                            )),
                        );
                        self.put_f32(
                            ((item + 592) + field::HeldObject_direction) + field::Vec4_y,
                            0.0f32,
                        );
                    }
                    self.put_f32(item + field::HeldObject_flightDistance, 0.0f32);
                    self.createEffect(
                        68,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        (item + 592) + field::HeldObject_direction,
                        0,
                        0,
                    );
                    self.playSoundAtActor(57, item);
                    self.emitNoise(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        (2500 * 2500) as f32,
                        2,
                        7,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    speed = self.shotSpeed10095();
                    velocity = item + field::HeldObject_velocity;
                    self.scaleXYZ(velocity, speed, (item + 592) + field::HeldObject_direction);
                    {
                        let place = item + field::HeldObject_flightDistance;
                        self.put_f32(place, self.f32(place) + self.shotSpeed10095());
                    };
                    if self.f32(item + field::HeldObject_flightDistance) > 1000.0f32 {
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_x,
                        0.5f32
                            * (self
                                .f32(((item + 592) + field::HeldObject_direction) + field::Vec4_x)
                                * self.shotSpeed10095()),
                    );
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_z,
                        0.5f32
                            * (self
                                .f32(((item + 592) + field::HeldObject_direction) + field::Vec4_z)
                                * self.shotSpeed10095()),
                    );
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        self.shotSpeed10095(),
                    );
                    if self.f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_y,
                    ) > 10.0f32
                    {
                        self.put_i16(item + field::HeldObject_step, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    self.markItemForRemoval(item);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.defaultVector(position);
        contact = self.traceItemPath(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            self.f32(((item + field::HeldObject_hit) + 80) + field::Hitbox_radius),
            item + field::HeldObject_velocity,
            position,
        );
        self.put_f32(position + field::Vec4_w, 1.0f32);
        self.setItemRotation(
            item + field::HeldObject_model,
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item,
        );
        self.setItemPosition(item + field::HeldObject_model, position, item);
        if contact != 0 {
            if contact == 2 {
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
            } else {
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
            }
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                30.0f32,
                0,
            );
        }
    }
    pub(crate) fn spinShot10003(&self, item: i32, step: i32, radius: f32) {
        self.moveItem10003(item, step);
        self.directionRotation(
            (item + field::HeldObject_hit) + field::Hitbox_rotation,
            item + field::HeldObject_velocity,
        );
        self.put_f32(
            ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_z,
            -3.1415927410125732f32 / 4.0f32,
        );
        self.put_f32(
            item + field::HeldObject_modelYaw,
            self.addYaw(
                self.f32(item + field::HeldObject_modelYaw),
                3.1415927410125732f32 / 6.0f32,
            ),
        );
        self.drawItem10003(item);
        self.setHitSphere(
            item + field::HeldObject_hit,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            radius,
            0,
        );
        self.itemReady(item);
    }
    pub(crate) fn advanceSpinPhase(&self, item: i32, mut fall: f32) -> f32 {
        {
            let place = item + field::HeldObject_flightPhase;
            self.put_f32(
                place,
                self.f32(place)
                    + (6.2831854820251465f32 / self.f32(item + field::HeldObject_flightFrames)),
            );
        };
        if self.f32(item + field::HeldObject_flightPhase) < 3.1415927410125732f32 {
            self.put_f32(
                item + field::HeldObject_flightPhase,
                self.wrapAngle(self.f32(item + field::HeldObject_flightPhase)),
            );
            fall = fall
                + (0.4000000059604645f32
                    * self.angleSin(self.f32(item + field::HeldObject_flightPhase)));
        } else {
            self.put_i16(
                item + field::HeldObject_step,
                self.i16(item + field::HeldObject_step).wrapping_add(1),
            );
        }
        fall
    }
    pub(crate) fn advanceSpinFall(&self, item: i32, mut fall: f32) -> f32 {
        {
            let place = item + field::HeldObject_shotVerticalSpeed;
            self.put_f32(
                place,
                self.f32(place)
                    + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        0.14399999380111694f32
                    } else {
                        0.11999999731779099f32
                    }),
            );
        };
        {
            let place = item + field::HeldObject_flightScale;
            self.put_f32(
                place,
                self.f32(place)
                    - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        0.00011999999696854502f32
                    } else {
                        9.999999747378752e-05f32
                    }),
            );
        };
        if self.f32(item + field::HeldObject_flightScale) < 0.0f32 {
            self.put_f32(item + field::HeldObject_flightScale, 0.0f32);
        }
        fall = fall + self.f32(item + field::HeldObject_shotVerticalSpeed);
        self.scaleVectorXYZ(
            item + field::HeldObject_velocity,
            self.f32(item + field::HeldObject_flightScale),
        );
        fall
    }
    pub(crate) fn throwItem10003(&self, item: i32) {
        let locals = self.locals(48);
        let mut owner: i32 = 0;
        let mut fall: f32 = 0.0f32;
        let target = locals.at(0);
        let step = locals.at(16);
        let end = locals.at(32);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        fall = 0.0f32;
        self.defaultVector(target);
        self.defaultVector(step);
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
                        0x402000c,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        10.0f32,
                    );
                    self.advanceHitSerial(item);
                    if (owner != 0) && ((self.i16(owner + field::Actor_id) as i32) == 2) {
                        {
                            let place = (item + field::HeldObject_hit) + field::Hitbox_attackPower;
                            self.put_f32(place, self.f32(place) + 2.0f32);
                        };
                    }
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        10.0f32,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_offset,
                        10.0f32,
                    );
                    self.enableItemHit(item);
                    self.aimItemVelocity(
                        item,
                        target,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            57.599998474121094f32
                        } else {
                            48.0f32
                        },
                    );
                    self.put_f32(
                        item + field::HeldObject_flightFrames,
                        self.f32(target + field::Vec4_y)
                            - self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_y,
                            ),
                    );
                    {
                        let place = item + field::HeldObject_flightFrames;
                        self.put_f32(
                            place,
                            self.f32(place)
                                / self.f32((item + field::HeldObject_velocity) + field::Vec4_y),
                        );
                    };
                    if self.f32(item + field::HeldObject_flightFrames) > 75.0f32 {
                        self.put_f32(item + field::HeldObject_flightFrames, 75.0f32);
                    }
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    self.createEffect(53, 0, 0, item, 0);
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 512);
                    };
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        data::drawItem10003Alternate,
                    );
                    self.put_f32(item + field::HeldObject_flightPhase, 0.0f32);
                    self.put_f32(
                        item + field::HeldObject_shotVerticalSpeed,
                        -0.800000011920929f32,
                    );
                    self.put_f32(item + field::HeldObject_flightScale, 1.0f32);
                    self.put_f32(item + field::HeldObject_modelYaw, 0.0f32);
                    {
                        let place = (item + field::HeldObject_model) + field::ItemModel_flags;
                        self.put_u32(place, self.u32(place) | 0x100000);
                    };
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                    };
                    self.playSoundAtActor(51, item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    fall = self.advanceSpinPhase(item, fall);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    fall = self.advanceSpinFall(item, fall);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.flightStep(item, owner, step, end, fall);
        self.spinShot10003(item, step, 5.0f32);
    }
    pub(crate) fn redirectItem10003(&self, item: i32) {
        let locals = self.locals(16);
        let step = locals.at(0);
        let mut p: i32 = 0;
        let mut fall: f32 = 0.0f32;
        self.defaultVector(step);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = (item + field::HeldObject_velocity) + field::Vec4_x;
                        self.put_f32(place, self.f32(place) * -1.0f32);
                    };
                    {
                        let place = (item + field::HeldObject_velocity) + field::Vec4_z;
                        self.put_f32(place, self.f32(place) * -1.0f32);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    fall = self.advanceSpinPhase(item, fall);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    fall = self.advanceSpinFall(item, fall);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        p = step;
        self.storeVector(p, item + field::HeldObject_velocity);
        {
            let place = step + field::Vec4_y;
            self.put_f32(place, self.f32(place) + fall);
        };
        if self.f32(step + field::Vec4_y) > 45.0f32 {
            self.put_f32(step + field::Vec4_y, 45.0f32);
        }
        self.spinShot10003(item, step, 20.0f32);
    }
}
