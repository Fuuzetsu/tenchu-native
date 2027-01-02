use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn landItem10015(&self, item: i32) {
        let mut interval: i32 = 0;
        let mut center: i32 = 0;
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.clearHitVolume(item + field::HeldObject_hit, 0);
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        45.0f32,
                    );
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
                        break 'cases1;
                    }
                    if (self.u32(item + field::HeldObject_flags) & 32) != 0 {
                        break 'cases1;
                    }
                    if (({
                        let place = self.i32(data::itemPool) + field::ItemPool_hitPhase;
                        let prior_value = self.u8(place);
                        let changed = self.put_u8(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        & 3)
                        != 0
                    {
                        break 'cases1;
                    }
                    if !(self.detectItemTarget(
                        item,
                        (500 * 500) as f32,
                        15.0f32 * 0.01745329238474369f32,
                    ) != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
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
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            7
                        }) as i16,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        break 'cases1;
                    }
                    self.playSoundAtActor(61, item);
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x22100,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.advanceHitSerial(item);
                    self.enableItemHit(item);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        }) as i16,
                    );
                    self.put_f32(item + field::HeldObject_trapSpeed, 25.0f32);
                    self.put_f32(item + field::HeldObject_trapExpansion, -25.0f32);
                    if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        {
                            let place = item + field::HeldObject_trapSpeed;
                            self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                        };
                        {
                            let place = item + field::HeldObject_trapExpansion;
                            self.put_f32(place, self.f32(place) * 1.2000000476837158f32);
                        };
                    }
                    self.put_f32(item + field::HeldObject_trapRadius, 0.0f32);
                    self.put_f32(item + field::HeldObject_trapOffset, 0.0f32);
                    center = item + field::HeldObject_trapCenter;
                    self.storeVector(
                        center,
                        (item + field::HeldObject_model) + field::ItemModel_position,
                    );
                    {
                        let place = (item + field::HeldObject_trapCenter) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (10.0f32
                                    * self.angleSin(self.f32(
                                        ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    {
                        let place = (item + field::HeldObject_trapCenter) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (10.0f32
                                    * self.angleCos(self.f32(
                                        ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    self.updateItemModel(item + field::HeldObject_model, 4098);
                    return;
                }
                4 => {
                    {
                        let place = item + field::HeldObject_trapRadius;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(item + field::HeldObject_trapSpeed) / 2.0f32),
                        );
                    };
                    {
                        let place = item + field::HeldObject_trapOffset;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32(item + field::HeldObject_trapExpansion) / 2.0f32),
                        );
                    };
                    {
                        let place = (item + field::HeldObject_trapCenter) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (self.f32(item + field::HeldObject_trapSpeed)
                                    * self.angleSin(self.f32(
                                        ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    {
                        let place = (item + field::HeldObject_trapCenter) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                - (self.f32(item + field::HeldObject_trapSpeed)
                                    * self.angleCos(self.f32(
                                        ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                            + field::Vec4_y,
                                    ))),
                        );
                    };
                    self.setHitVolume(
                        item + field::HeldObject_hit,
                        item + field::HeldObject_trapCenter,
                        self.f32(item + field::HeldObject_trapRadius),
                        self.f32(item + field::HeldObject_trapOffset),
                        0,
                    );
                    self.updateItemModel(item + field::HeldObject_model, 4098);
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
                    return;
                }
                5 => {
                    self.setHitVolume(
                        item + field::HeldObject_hit,
                        item + field::HeldObject_trapCenter,
                        self.f32(item + field::HeldObject_trapRadius),
                        self.f32(item + field::HeldObject_trapOffset),
                        0,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    return;
                }
                6 => {
                    self.disableItemHit(item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 7;
                    continue 'cases1;
                }
                7 => {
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
                    } else {
                        interval = ((self.i16(item + field::HeldObject_timer) as i32) / 10) + 1;
                        if ((self.i16(item + field::HeldObject_timer) as i32) % interval) == 0 {
                            self.updateItemModel(item + field::HeldObject_model, 4098);
                        }
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        self.drawItem(item);
    }
    pub(crate) fn landItem10053(&self, item: i32) {
        let locals = self.locals(336);
        let hit = locals.at(0);
        let mut flare: i32 = 0;
        let mut start: i32 = 0;
        let red = locals.at(240);
        let green = locals.at(256);
        let blue = locals.at(272);
        let indigo = locals.at(288);
        let purple = locals.at(304);
        let lime = locals.at(320);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.zeroVector((item + 592) + field::HeldObject_offset);
                    {
                        let place = ((item + 592) + field::HeldObject_offset) + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 60.0f32);
                    };
                    flare = item + field::HeldObject_flarePosition;
                    start = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                    self.addVector(flare, start, (item + 592) + field::HeldObject_offset);
                    self.zeroVector(item + field::HeldObject_velocity);
                    self.put_f32(
                        (item + field::HeldObject_velocity) + field::Vec4_y,
                        -40.0f32,
                    );
                    self.put_f32(item + field::HeldObject_flareHeight, 0.0f32);
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            75
                        } else {
                            90
                        }) as i16,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        >= 0
                    {
                        break 'cases1;
                    }
                    self.createEffect(
                        72,
                        (item + field::HeldObject_model) + field::ItemModel_position,
                        0,
                        0,
                        0,
                    );
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x10023100,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.advanceHitSerial(item);
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        40.0f32,
                    );
                    self.enableItemHit(item);
                    self.playSoundAtActor(63, item);
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                2 => {
                    if self.traceTerrain(
                        item + field::HeldObject_flarePosition,
                        item + field::HeldObject_velocity,
                        hit,
                        0x40000,
                        0,
                        0,
                    ) != 0
                    {
                        self.put_i16(item + field::HeldObject_step, 10);
                        self.put_i16(
                            item + field::HeldObject_timer,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                4
                            } else {
                                5
                            }) as i16,
                        );
                        break 'cases1;
                    }
                    {
                        let place = ((item + 592) + field::HeldObject_offset) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self.f32((item + field::HeldObject_velocity) + field::Vec4_y),
                        );
                    };
                    {
                        let place = (item + field::HeldObject_flarePosition) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self.f32((item + field::HeldObject_velocity) + field::Vec4_y),
                        );
                    };
                    {
                        let place = item + field::HeldObject_flareHeight;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self
                                    .f32((item + field::HeldObject_velocity) + field::Vec4_y)
                                    .abs(),
                        );
                    };
                    if self.f32(item + field::HeldObject_flareHeight) > 3000.0f32 {
                        self.put_i16(item + field::HeldObject_step, 3);
                    }
                    if self.nextItemHitPhase(item) != 0 {
                        self.setHitSphere(
                            item + field::HeldObject_hit,
                            item + field::HeldObject_flarePosition,
                            60.0f32,
                            0,
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    self.startItemTimer(
                        (5 * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            25
                        } else {
                            30
                        })) as i16,
                        item + field::HeldObject_flarePosition,
                    );
                    self.memset(red, 0, 16);
                    self.put_f32(red + 0, 128.0f32);
                    self.put_f32(red + 4, 0.0f32);
                    self.put_f32(red + 8, 0.0f32);
                    self.put_f32(red + 12, 255.0f32);
                    self.memset(green, 0, 16);
                    self.put_f32(green + 0, 0.0f32);
                    self.put_f32(green + 4, 128.0f32);
                    self.put_f32(green + 8, 0.0f32);
                    self.put_f32(green + 12, 255.0f32);
                    self.memset(blue, 0, 16);
                    self.put_f32(blue + 0, 16.0f32);
                    self.put_f32(blue + 4, 32.0f32);
                    self.put_f32(blue + 8, 64.0f32);
                    self.put_f32(blue + 12, 0.0f32);
                    self.memset(indigo, 0, 16);
                    self.put_f32(indigo + 0, 32.0f32);
                    self.put_f32(indigo + 4, 32.0f32);
                    self.put_f32(indigo + 8, 148.0f32);
                    self.put_f32(indigo + 12, 0.0f32);
                    self.memset(purple, 0, 16);
                    self.put_f32(purple + 0, 148.0f32);
                    self.put_f32(purple + 4, 16.0f32);
                    self.put_f32(purple + 8, 148.0f32);
                    self.put_f32(purple + 12, 255.0f32);
                    self.memset(lime, 0, 16);
                    self.put_f32(lime + 0, 64.0f32);
                    self.put_f32(lime + 4, 120.0f32);
                    self.put_f32(lime + 8, 16.0f32);
                    self.put_f32(lime + 12, 0.0f32);
                    self.createEffect(
                        73,
                        (item + field::HeldObject_model) + field::ItemModel_position,
                        0,
                        0,
                        0,
                    );
                    self.disableItemHit(item);
                    self.playSoundAtActor(64, item);
                    self.put_i16(item + field::HeldObject_step, 20);
                    break 'cases1;
                }
                10 => {
                    self.disableItemHit(item);
                    self.put_i32(
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                        0,
                    );
                    self.put_u32(
                        (item + field::HeldObject_hit) + field::Hitbox_flags,
                        0x26111,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_group;
                        self.put_u16(place, ((self.u16(place) as i32) | 4) as u16);
                    };
                    self.put_f32(
                        (item + field::HeldObject_hit) + field::Hitbox_attackPower,
                        70.0f32,
                    );
                    self.enableItemHit(item);
                    self.addBlastSource(
                        item + field::HeldObject_flarePosition,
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
                    self.createEffect(63, item + field::HeldObject_flarePosition, 0, 0, 0);
                    self.emitNoise(
                        item + field::HeldObject_flarePosition,
                        (2500 * 2500) as f32,
                        2,
                        7,
                    );
                    {
                        let place = (item + field::HeldObject_hit) + field::Hitbox_type;
                        self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
                    };
                    self.emitNoise(
                        item + field::HeldObject_flarePosition,
                        (2500 * 2500) as f32,
                        2,
                        7,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if self.nextItemHitPhase(item) != 0 {
                        self.setHitSphere(
                            item + field::HeldObject_hit,
                            item + field::HeldObject_flarePosition,
                            100.0f32,
                            0,
                        );
                    }
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.disableItemHit(item);
                        self.put_i16(item + field::HeldObject_step, 20);
                    }
                    break 'cases1;
                }
                20 => {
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
