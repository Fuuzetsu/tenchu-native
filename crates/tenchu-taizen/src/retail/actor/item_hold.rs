use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn dropInterruptedItem(&self, item: i32) {
        if item != 0 {
            self.detachItem(item, self.i16(item + field::HeldObject_joint) as i32);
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
        }
    }
    pub(crate) fn holdItem(&self, item: i32) {
        let locals = self.locals(32);
        let mut model: i32 = 0;
        let offset = locals.at(0);
        let rotation = locals.at(16);
        model = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
            + field::Actor_model;
        self.zeroVector(offset);
        self.put_f32(offset + field::Vec4_w, 1.0f32);
        self.zeroVector(rotation);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                    let mut choice2 =
                        self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32;
                    'cases2: loop {
                        match choice2 {
                            0x2780 => {
                                self.put_f32(rotation + field::Vec4_x, 3.1415927410125732f32);
                                choice2 = 0x2742;
                                continue 'cases2;
                            }
                            0x2742 => {
                                self.put_f32(
                                    rotation + field::Vec4_y,
                                    self.wrapAngle(
                                        (-3.1415927410125732f32 / 4.0f32)
                                            + ((-3.1415927410125732f32 / 16.0f32)
                                                * ((self.i16(item + field::HeldObject_shotIndex)
                                                    as i32)
                                                    as f32)),
                                    ),
                                );
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                choice2 = 0x276a;
                                continue 'cases2;
                            }
                            0x276a => {
                                self.put_i16(item + field::HeldObject_step, 2);
                                break 'cases2;
                            }
                            10000 | 0x273a => {
                                self.put_f32(
                                    rotation + field::Vec4_x,
                                    -3.1415927410125732f32 / 10.0f32,
                                );
                                self.put_f32(rotation + field::Vec4_y, 1.5707963705062866f32);
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                self.put_f32(offset + field::Vec4_y, 5.0f32);
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 2);
                                break 'cases2;
                            }
                            0x2711 | 0x2712 | 0x2744 | 0x274f | 0x2750 | 0x2724 => {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x8000);
                                };
                                self.put_f32(rotation + field::Vec4_x, 1.5707963705062866f32);
                                self.put_f32(offset + field::Vec4_y, 5.0f32);
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 1);
                                break 'cases2;
                            }
                            0x2765 => {
                                self.put_f32(rotation + field::Vec4_y, -1.5707963705062866f32);
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                self.put_f32(offset + field::Vec4_x, 75.0f32);
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 2);
                                break 'cases2;
                            }
                            0x276b => {
                                self.put_i16(item + field::HeldObject_step, 3);
                                break 'cases2;
                            }
                            0x2717 | 0x276c | 0x276d | 0x276e | 0x276f | 0x2770 | 0x2771
                            | 0x2747 | 0x271b => {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x8000);
                                };
                                self.put_i16(item + field::HeldObject_step, 3);
                                break 'cases2;
                            }
                            0x2769 => {
                                if (self.i8(item + field::HeldObject_mode) as i32) == 6 {
                                    self.put_i16(item + field::HeldObject_step, 2);
                                    break 'cases2;
                                }
                                choice2 = 0x2768;
                                continue 'cases2;
                            }
                            0x2768 => {
                                self.put_i16(item + field::HeldObject_step, 1);
                                break 'cases2;
                            }
                            0x2772 => {
                                self.put_i16(item + field::HeldObject_step, 2);
                                break 'cases2;
                            }
                            0x2716 => {
                                self.put_f32(offset + field::Vec4_z, 25.0f32);
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 8);
                                break 'cases2;
                            }
                            0x271a => {
                                self.put_f32(offset + field::Vec4_z, 10.0f32);
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 8);
                                break 'cases2;
                            }
                            0x2730 | 0x2731 | 0x2738 => {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x8000);
                                };
                                self.put_i16(item + field::HeldObject_step, 4);
                                return;
                            }
                            0x2779 => {
                                self.put_f32(offset + field::Vec4_z, 40.0f32);
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 9);
                                break 'cases2;
                            }
                            0x274e => {
                                self.put_f32(
                                    rotation + field::Vec4_x,
                                    -3.1415927410125732f32 / 10.0f32,
                                );
                                self.put_f32(rotation + field::Vec4_y, 1.5707963705062866f32);
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                self.put_i16(item + field::HeldObject_step, 10);
                                break 'cases2;
                            }
                            0x2748 => {
                                self.put_f32(
                                    rotation + field::Vec4_x,
                                    -3.1415927410125732f32 / 10.0f32,
                                );
                                self.put_f32(rotation + field::Vec4_y, 1.5707963705062866f32);
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                self.put_f32(offset + field::Vec4_y, 5.0f32);
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 13);
                                break 'cases2;
                            }
                            0x2746 => {
                                self.put_i16(item + field::HeldObject_step, 8);
                                break 'cases2;
                            }
                            0x2749 => {
                                self.put_f32(rotation + field::Vec4_y, 3.1415927410125732f32);
                                self.put_f32(rotation + field::Vec4_x, 3.1415927410125732f32);
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                self.put_i16(item + field::HeldObject_step, 8);
                                break 'cases2;
                            }
                            0x274d => {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x8000);
                                };
                                self.put_i16(item + field::HeldObject_step, 14);
                                break 'cases2;
                            }
                            0x2714 => {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x8000);
                                };
                                self.put_i16(item + field::HeldObject_step, 12);
                                return;
                            }
                            _ => {
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    rotation,
                                    item,
                                );
                                self.setItemPosition(item + field::HeldObject_model, offset, item);
                                self.put_i16(item + field::HeldObject_step, 1);
                                break 'cases2;
                            }
                        }
                        break;
                    }
                    self.setItemParent(
                        item + field::HeldObject_model,
                        model,
                        self.i16(item + field::HeldObject_joint) as i32,
                        0,
                    );
                    break 'cases1;
                }
                1 => {
                    if self.holdInterrupted(item) != 0 {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        self.dropInterruptedItem(item);
                    }
                    break 'cases1;
                }
                2 => {
                    if self.holdInterrupted(item) != 0 {
                        self.markItemForRemoval(item);
                    }
                    break 'cases1;
                }
                3 => {
                    if self.holdInterrupted(item) != 0 {
                        self.markItemForRemoval(item);
                    }
                    return;
                }
                4 => {
                    if self.holdInterrupted(item) != 0 {
                        self.dropInterruptedItem(item);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                    }
                    return;
                }
                7 => {
                    self.requestItemLoop(self.i32(data::itemLoops + 4), item);
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.holdInterrupted(item) != 0 {
                        if (self.u32(item + field::HeldObject_flags) & 0x10000) != 0 {
                            self.markItemForRemoval(item);
                        } else {
                            self.dropInterruptedItem(item);
                            {
                                let place = item + field::HeldObject_flags;
                                self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                            };
                            return;
                        }
                    }
                    break 'cases1;
                }
                6 => {
                    if self.holdInterrupted(item) != 0 {
                        self.dropInterruptedItem(item);
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        return;
                    }
                    break 'cases1;
                }
                8 => {
                    if self.holdInterrupted(item) != 0 {
                        if (self.u32(item + field::HeldObject_flags) & 0x10000) != 0 {
                            self.markItemForRemoval(item);
                        } else {
                            self.dropInterruptedItem(item);
                            {
                                let place = item + field::HeldObject_flags;
                                self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                            };
                        }
                    }
                    break 'cases1;
                }
                9 => {
                    if !(self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) != 0)
                        || (self.i32(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + field::Actor_motion,
                        ) != 200)
                    {
                        self.markItemForRemoval(item);
                    }
                    break 'cases1;
                }
                10 => {
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if (self.holdInterrupted(item) != 0)
                        || ((self.i16(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                                + field::Actor_actionStep,
                        ) as i32)
                            > 9)
                    {
                        self.markItemForRemoval(item);
                    }
                    break 'cases1;
                }
                12 => {
                    break 'cases1;
                }
                13 => {
                    if (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) != 0)
                        && (self.holdInterrupted(item) != 0)
                    {
                        self.collectItem(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                            item,
                        );
                        self.markItemForRemoval(item);
                    }
                    break 'cases1;
                }
                14 => {
                    if self.holdInterrupted(item) != 0 {
                        self.throwHeldItem(item);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if !((self.u32(item + field::HeldObject_flags) & 0x8000) != 0) {
            self.drawItem(item);
        }
    }
}
