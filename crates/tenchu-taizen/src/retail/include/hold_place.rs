use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn holdItem10008(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.holdInterrupted(item) != 0 {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        if item != 0 {
                            self.detachItemAtJoint(
                                item,
                                self.i16(item + field::HeldObject_joint) as i32,
                            );
                            self.setItemAction(
                                item,
                                self.i32(
                                    self.i32(
                                        (data::itemTypes
                                            + ((self.i16(
                                                (item + field::HeldObject_hit) + field::Hitbox_id,
                                            )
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
                                        (self.i32(
                                            ((item + field::HeldObject_hit) + 80)
                                                + field::Hitbox_owner,
                                        ) + field::Actor_collisionRotation)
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
                        break 'cases1;
                    }
                    if !((self.u32(item + field::HeldObject_flags) & 0x8000) != 0) {
                        self.put_i16(
                            item + field::HeldObject_step,
                            (self.placeOnFloor(item) + 1) as i16,
                        );
                    }
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        == (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        })
                    {
                        self.collectItem(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                            item,
                        );
                        self.markItemForRemoval(item);
                    }
                    return;
                }
                3 => {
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
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn holdItem10015(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setItemRotation(
                        item + field::HeldObject_model,
                        self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation,
                        item,
                    );
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.holdInterrupted(item) != 0 {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        if item != 0 {
                            self.detachItemAtJoint(
                                item,
                                self.i16(item + field::HeldObject_joint) as i32,
                            );
                            self.setItemAction(
                                item,
                                self.i32(
                                    self.i32(
                                        (data::itemTypes
                                            + ((self.i16(
                                                (item + field::HeldObject_hit) + field::Hitbox_id,
                                            )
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
                                        (self.i32(
                                            ((item + field::HeldObject_hit) + 80)
                                                + field::Hitbox_owner,
                                        ) + field::Actor_collisionRotation)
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
                        break 'cases1;
                    }
                    if !((self.u32(item + field::HeldObject_flags) & 0x8000) != 0) {
                        self.put_i16(
                            item + field::HeldObject_step,
                            (self.placeOnFloor(item) + 1) as i16,
                        );
                    }
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        == (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        })
                    {
                        self.collectItem(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                            item,
                        );
                        self.markItemForRemoval(item);
                    }
                    return;
                }
                3 => {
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
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn holdItem10018(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.holdInterrupted(item) != 0 {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        if item != 0 {
                            self.detachItemAtJoint(
                                item,
                                self.i16(item + field::HeldObject_joint) as i32,
                            );
                            self.setItemAction(
                                item,
                                self.i32(
                                    self.i32(
                                        (data::itemTypes
                                            + ((self.i16(
                                                (item + field::HeldObject_hit) + field::Hitbox_id,
                                            )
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
                                        (self.i32(
                                            ((item + field::HeldObject_hit) + 80)
                                                + field::Hitbox_owner,
                                        ) + field::Actor_collisionRotation)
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
                        break 'cases1;
                    }
                    if !((self.u32(item + field::HeldObject_flags) & 0x8000) != 0) {
                        self.put_i16(
                            item + field::HeldObject_step,
                            (self.placeOnFloor(item) + 1) as i16,
                        );
                    }
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        == (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        })
                    {
                        self.collectItem(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                            item,
                        );
                        self.markItemForRemoval(item);
                    }
                    return;
                }
                3 => {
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
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn holdItem10038(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.holdInterrupted(item) != 0 {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        if item != 0 {
                            self.detachItemAtJoint(
                                item,
                                self.i16(item + field::HeldObject_joint) as i32,
                            );
                            self.setItemAction(
                                item,
                                self.i32(
                                    self.i32(
                                        (data::itemTypes
                                            + ((self.i16(
                                                (item + field::HeldObject_hit) + field::Hitbox_id,
                                            )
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
                                        (self.i32(
                                            ((item + field::HeldObject_hit) + 80)
                                                + field::Hitbox_owner,
                                        ) + field::Actor_collisionRotation)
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
                        break 'cases1;
                    }
                    if !((self.u32(item + field::HeldObject_flags) & 0x8000) != 0) {
                        self.put_i16(
                            item + field::HeldObject_step,
                            (self.placeOnNearFloor(item) + 1) as i16,
                        );
                    }
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        == (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        })
                    {
                        self.collectItem(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                            item,
                        );
                        self.markItemForRemoval(item);
                    }
                    return;
                }
                3 => {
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
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn holdItem10053(&self, item: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x8000);
                    };
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.holdInterrupted(item) != 0 {
                        {
                            let place = item + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        if item != 0 {
                            self.detachItemAtJoint(
                                item,
                                self.i16(item + field::HeldObject_joint) as i32,
                            );
                            self.setItemAction(
                                item,
                                self.i32(
                                    self.i32(
                                        (data::itemTypes
                                            + ((self.i16(
                                                (item + field::HeldObject_hit) + field::Hitbox_id,
                                            )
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
                                        (self.i32(
                                            ((item + field::HeldObject_hit) + 80)
                                                + field::Hitbox_owner,
                                        ) + field::Actor_collisionRotation)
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
                        break 'cases1;
                    }
                    if !((self.u32(item + field::HeldObject_flags) & 0x8000) != 0) {
                        self.put_i16(
                            item + field::HeldObject_step,
                            (self.placeOnFloor(item) + 1) as i16,
                        );
                    }
                    break 'cases1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        == (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        })
                    {
                        self.collectItem(
                            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                            item,
                        );
                        self.markItemForRemoval(item);
                    }
                    return;
                }
                3 => {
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
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
