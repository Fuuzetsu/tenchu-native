use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn throwArcingItem(
        &self,
        item: i32,
        hitFlags: u32,
        attackPower: f32,
        guardZero: i32,
        spin: i32,
        impact: i32,
    ) {
        let locals = self.locals(64);
        let mut owner: i32 = 0;
        let mut fall: f32 = 0.0f32;
        let target = locals.at(0);
        let step = locals.at(16);
        let mut p: i32 = 0;
        let mut contact: i32 = 0;
        let mut scale: f32 = 0.0f32;
        let end = locals.at(32);
        let position = locals.at(48);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        fall = 0.0f32;
        self.defaultVector(target);
        self.defaultVector(step);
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
                        hitFlags,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        attackPower,
                    );
                    self.put_f32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_radius,
                        15.0f32,
                    );
                    self.enableItemHit(item);
                    self.aimFlyingItem(item, target);
                    p = (item + field::HeldObject_hit) + field::Hitbox_rotation;
                    self.storeVector(p, owner + field::Actor_collisionRotation);
                    self.put_f32(
                        item + field::HeldObject_flightFrames,
                        self.f32(target + field::Vec4_y)
                            - self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_y,
                            ),
                    );
                    if !(guardZero != 0)
                        || (self.f32((item + field::HeldObject_velocity) + field::Vec4_y) != 0.0f32)
                    {
                        {
                            let place = item + field::HeldObject_flightFrames;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    / self.f32((item + field::HeldObject_velocity) + field::Vec4_y),
                            );
                        };
                    } else {
                        {
                            let place = item + field::HeldObject_flightFrames;
                            self.put_f32(place, self.f32(place) / 9.99999993922529e-09f32);
                        };
                    }
                    if self.f32(item + field::HeldObject_flightFrames) > 75.0f32 {
                        self.put_f32(item + field::HeldObject_flightFrames, 75.0f32);
                    }
                    self.put_f32((item + field::HeldObject_velocity) + field::Vec4_w, 0.0f32);
                    if !(spin != 0) {
                        self.createEffect(53, 0, 0, item, 0);
                        self.put_i32(
                            ((item + field::HeldObject_hit) + field::Hitbox_task)
                                + field::Task_alternate,
                            data::drawFlyingAlternate,
                        );
                    }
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
                    if !(guardZero != 0)
                        || (self.f32((item + field::HeldObject_velocity) + field::Vec4_y) != 0.0f32)
                    {
                        {
                            let place = item + field::HeldObject_flightPhase;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (6.2831854820251465f32
                                        / self.f32(item + field::HeldObject_flightFrames)),
                            );
                        };
                    } else {
                        {
                            let place = item + field::HeldObject_flightPhase;
                            self.put_f32(place, self.f32(place) + 62831856.0f32);
                        };
                    }
                    if self.f32(item + field::HeldObject_flightPhase) < 3.1415927410125732f32 {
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
                    scale = self.f32(item + field::HeldObject_flightScale);
                    p = item + field::HeldObject_velocity;
                    self.scaleXYZ(p, scale, item + field::HeldObject_velocity);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(item + field::HeldObject_flags) & 256) != 0 {
            p = step;
            self.storeVector(p, item + field::HeldObject_velocity);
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
        if spin != 0 {
            self.put_f32(
                ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                self.wrapAngle(
                    self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ) - (3.1415927410125732f32 / 8.0f32),
                ),
            );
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
                        ) + impact * 4,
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
    pub(crate) fn redirectArc(&self, item: i32) {
        let locals = self.locals(48);
        let mut owner: i32 = 0;
        let mut fall: f32 = 0.0f32;
        let step = locals.at(0);
        let mut p: i32 = 0;
        let mut contact: i32 = 0;
        let mut scale: f32 = 0.0f32;
        let end = locals.at(16);
        let position = locals.at(32);
        owner = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        fall = 0.0f32;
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
                    if !(0 != 0)
                        || (self.f32((item + field::HeldObject_velocity) + field::Vec4_y) != 0.0f32)
                    {
                        {
                            let place = item + field::HeldObject_flightPhase;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (6.2831854820251465f32
                                        / self.f32(item + field::HeldObject_flightFrames)),
                            );
                        };
                    } else {
                        {
                            let place = item + field::HeldObject_flightPhase;
                            self.put_f32(place, self.f32(place) + 62831856.0f32);
                        };
                    }
                    if self.f32(item + field::HeldObject_flightPhase) < 3.1415927410125732f32 {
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
                    scale = self.f32(item + field::HeldObject_flightScale);
                    p = item + field::HeldObject_velocity;
                    self.scaleXYZ(p, scale, item + field::HeldObject_velocity);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(item + field::HeldObject_flags) & 256) != 0 {
            p = step;
            self.storeVector(p, item + field::HeldObject_velocity);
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
        if 0 != 0 {
            self.put_f32(
                ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                self.wrapAngle(
                    self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ) - (3.1415927410125732f32 / 8.0f32),
                ),
            );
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
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                15.0f32,
                0,
            );
        }
    }
    pub(crate) fn redirectItem10095(&self, item: i32) {
        let locals = self.locals(32);
        let mut fall: f32 = 0.0f32;
        let step = locals.at(0);
        let mut p: i32 = 0;
        let mut contact: i32 = 0;
        let mut scale: f32 = 0.0f32;
        let position = locals.at(16);
        fall = 0.0f32;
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
                    if !(0 != 0)
                        || (self.f32((item + field::HeldObject_velocity) + field::Vec4_y) != 0.0f32)
                    {
                        {
                            let place = item + field::HeldObject_flightPhase;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (6.2831854820251465f32
                                        / self.f32(item + field::HeldObject_flightFrames)),
                            );
                        };
                    } else {
                        {
                            let place = item + field::HeldObject_flightPhase;
                            self.put_f32(place, self.f32(place) + 62831856.0f32);
                        };
                    }
                    if self.f32(item + field::HeldObject_flightPhase) < 3.1415927410125732f32 {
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
                    scale = self.f32(item + field::HeldObject_flightScale);
                    p = item + field::HeldObject_velocity;
                    self.scaleXYZ(p, scale, item + field::HeldObject_velocity);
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
        if 0 != 0 {
            self.put_f32(
                ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                self.wrapAngle(
                    self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ) - (3.1415927410125732f32 / 8.0f32),
                ),
            );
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
        } else {
            self.setHitSphere(
                item + field::HeldObject_hit,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                15.0f32,
                0,
            );
        }
    }
}
