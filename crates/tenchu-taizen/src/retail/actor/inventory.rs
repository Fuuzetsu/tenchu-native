use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn itemQuantity(&self, id: i32, inventory: i32) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < (self.u8(inventory + field::Inventory_count) as i32) {
            if id
                == (self.i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                    as i32)
            {
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        if i < (self.u8(inventory + field::Inventory_count) as i32) {
            self.u8(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity)
                as i32
        } else {
            0
        }
    }
    pub(crate) fn canAddItem(&self, id: i32, inventory: i32, character: i32) -> i32 {
        let mut i: i32 = 0;
        if !(self.itemAllowed(character, id) != 0) {
            self.put_i16(inventory + field::Inventory_message, 2);
            return -1;
        }
        if (self.i32(inventory + field::Inventory_equipped) == id)
            && ((self.i32(inventory + field::Inventory_equipped) == 0x2766)
                || (self.i32(inventory + field::Inventory_equipped) == 0x2767))
        {
            return 0;
        }
        i = 0;
        'cycle1: while i < (self.u8(inventory + field::Inventory_count) as i32) {
            if (self.i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                as i32)
                == id
            {
                if (self
                    .u8(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity)
                    as i32)
                    >= 25
                {
                    return 0;
                }
                if (id == 0x2766) || (id == 0x2767) {
                    return 0;
                }
                return 1;
            }
            i = i.wrapping_add(1);
        }
        ((self.u8(inventory + field::Inventory_count) as i32) < 7) as i32
    }
    pub(crate) fn checkItemUse(&self, inventory: i32, index: i32) -> i32 {
        if !(self.i32(inventory + field::Inventory_checkUse) != 0) {
            return -1;
        }
        self.dispatch(
            self.i32(inventory + field::Inventory_checkUse),
            &[index as i32],
        )
    }
    pub(crate) fn useSelectedItem(&self, state: u32, inventory: i32) -> i32 {
        let mut index: i16 = 0;
        let mut result: i32 = 0;
        let mut id: i32 = 0;
        if (self.i8(inventory + field::Inventory_selected) as i32) == -1 {
            return -1;
        }
        index = ((self.i16(
            ((inventory + field::Inventory_items)
                + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                + field::ItemStack_id,
        ) as i32)
            - 10000) as i16;
        if (state & 256) != 0 {
            return -1;
        } else if (state & 8) != 0 {
            if !(((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags)
                as i32)
                & 4)
                != 0)
            {
                return -1;
            }
        } else if (state & 0x40000) != 0 {
            if !(((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags)
                as i32)
                & 8)
                != 0)
            {
                return -1;
            }
        } else if (state & 0x80000000) != 0 {
            if !(((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags)
                as i32)
                & 32)
                != 0)
            {
                return -1;
            }
        } else if (state & 0x20000000) != 0 {
            if !(((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags)
                as i32)
                & 512)
                != 0)
            {
                return -1;
            }
        } else if (state & 0x80000) != 0 {
            if ((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags) as i32)
                & 16)
                != 0
            {
                return -1;
            }
        }
        if (self.u32(inventory + field::Inventory_pending) & 0xc0000000) != 0 {
            return -1;
        }
        result = self.checkItemUse(inventory, index as i32);
        if result != -1 {
            if result == 1 {
                {
                    let place = inventory + field::Inventory_pending;
                    self.put_u32(place, self.u32(place) | 0x40000000);
                };
                {
                    let place = inventory + field::Inventory_pending;
                    self.put_u32(place, self.u32(place) | ((index as i8) as u32));
                };
                return -1;
            } else if result == 0 {
                return -1;
            }
        } else {
            if ((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags) as i32)
                & 256)
                != 0
            {
                return -1;
            }
            if ((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags) as i32)
                & 128)
                != 0
            {
                id = self.i16(
                    ((inventory + field::Inventory_items)
                        + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                        + field::ItemStack_id,
                ) as i32;
                if id == 0x2766 {
                    self.put_i16(
                        ((inventory + field::Inventory_items)
                            + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                            + field::ItemStack_id,
                        0x2762,
                    );
                } else if id == 0x2767 {
                    self.put_i16(
                        ((inventory + field::Inventory_items)
                            + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                            + field::ItemStack_id,
                        0x2763,
                    );
                } else {
                    self.put_i16(
                        ((inventory + field::Inventory_items)
                            + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                            + field::ItemStack_id,
                        self.i32(inventory + field::Inventory_equipped) as i16,
                    );
                }
                self.put_i32(inventory + field::Inventory_equipped, id);
                if !(((self.u16(
                    (data::itemRules
                        + ((self.i16(
                            ((inventory + field::Inventory_items)
                                + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                                + field::ItemStack_id,
                        ) as i32)
                            - 10000)
                            * 4)
                        + field::ItemRule_flags,
                ) as i32)
                    & 1)
                    != 0)
                {
                    self.removeItem(
                        self.i16(
                            ((inventory + field::Inventory_items)
                                + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                                + field::ItemStack_id,
                        ) as i32,
                        inventory,
                    );
                }
                return self.i32(inventory + field::Inventory_equipped);
            }
        }
        id = self.i16(
            ((inventory + field::Inventory_items)
                + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                + field::ItemStack_id,
        ) as i32;
        if !(((self.u16((data::itemRules + (index as i32) * 4) + field::ItemRule_flags) as i32)
            & 1)
            != 0)
        {
            {
                let place = ((inventory + field::Inventory_items)
                    + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                    + field::ItemStack_quantity;
                self.put_u8(place, self.u8(place).wrapping_sub(1));
            };
            if (self.u8(((inventory + field::Inventory_items)
                + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                + field::ItemStack_quantity) as i32)
                == 0
            {
                self.put_u8(
                    inventory + field::Inventory_count,
                    self.u8(inventory + field::Inventory_count).wrapping_sub(1),
                );
                index = self.i8(inventory + field::Inventory_selected) as i16;
                'cycle1: while (index as i32) < (self.u8(inventory + field::Inventory_count) as i32)
                {
                    self.put_i16(
                        ((inventory + field::Inventory_items) + (index as i32) * 4)
                            + field::ItemStack_id,
                        self.i16(
                            ((inventory + field::Inventory_items) + ((index as i32) + 1) * 4)
                                + field::ItemStack_id,
                        ),
                    );
                    self.put_u8(
                        ((inventory + field::Inventory_items) + (index as i32) * 4)
                            + field::ItemStack_quantity,
                        self.u8(
                            ((inventory + field::Inventory_items) + ((index as i32) + 1) * 4)
                                + field::ItemStack_quantity,
                        ),
                    );
                    self.put_u8(
                        ((inventory + field::Inventory_items) + (index as i32) * 4)
                            + field::ItemStack_iconSize,
                        self.u8(
                            ((inventory + field::Inventory_items) + ((index as i32) + 1) * 4)
                                + field::ItemStack_iconSize,
                        ),
                    );
                    index = index.wrapping_add(1);
                }
                if (self.i8(inventory + field::Inventory_firstVisible) as i32)
                    >= (self.u8(inventory + field::Inventory_count) as i32)
                {
                    self.put_i8(inventory + field::Inventory_firstVisible, 0);
                }
                self.put_i8(
                    inventory + field::Inventory_removed,
                    self.i8(inventory + field::Inventory_selected),
                );
                self.put_i8(inventory + field::Inventory_selected, -1);
            }
        }
        id
    }
    pub(crate) fn closeItemGap(&self, inventory: i32, mut i: i32) {
        self.put_u8(
            inventory + field::Inventory_count,
            self.u8(inventory + field::Inventory_count).wrapping_sub(1),
        );
        'cycle1: while i < (self.u8(inventory + field::Inventory_count) as i32) {
            self.put_i16(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id,
                self.i16(
                    ((inventory + field::Inventory_items) + (i + 1) * 4) + field::ItemStack_id,
                ),
            );
            self.put_u8(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity,
                self.u8(((inventory + field::Inventory_items) + (i + 1) * 4)
                    + field::ItemStack_quantity),
            );
            self.put_u8(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_iconSize,
                self.u8(((inventory + field::Inventory_items) + (i + 1) * 4)
                    + field::ItemStack_iconSize),
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn consumeItem(&self, mut id: i32, inventory: i32) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while self.u8(inventory + field::Inventory_count) != 0 {
            if id
                == (self.i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                    as i32)
            {
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        if i < (self.u8(inventory + field::Inventory_count) as i32) {
            id = id - 10000;
            if !(((self.u16((data::itemRules + id * 4) + field::ItemRule_flags) as i32) & 1) != 0) {
                {
                    let place =
                        ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity;
                    self.put_u8(place, self.u8(place).wrapping_sub(1));
                };
                if !(self
                    .u8(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity)
                    != 0)
                {
                    self.closeItemGap(inventory, i);
                    self.put_i8(
                        inventory + field::Inventory_removed,
                        self.i8(inventory + field::Inventory_selected),
                    );
                    self.put_i8(inventory + field::Inventory_selected, -1);
                }
            }
            return 1;
        }
        0
    }
    pub(crate) fn addItem(&self, id: i32, inventory: i32, quantity: i32) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < (self.u8(inventory + field::Inventory_count) as i32) {
            if (self.i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                as i32)
                == id
            {
                if (self
                    .u8(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity)
                    as i32)
                    >= 25
                {
                    return 0;
                }
                if id == 0x2765 {
                    {
                        let place = ((inventory + field::Inventory_items) + i * 4)
                            + field::ItemStack_quantity;
                        self.put_u8(place, ((self.u8(place) as i32) + 3) as u8);
                    };
                } else {
                    {
                        let place = ((inventory + field::Inventory_items) + i * 4)
                            + field::ItemStack_quantity;
                        self.put_u8(
                            place,
                            ((self.u8(place) as i32) + ((quantity as u8) as i32)) as u8,
                        );
                    };
                }
                if (self
                    .u8(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity)
                    as i32)
                    >= 25
                {
                    self.put_u8(
                        ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity,
                        25,
                    );
                }
                return 1;
            }
            i = i.wrapping_add(1);
        }
        if (self.u8(inventory + field::Inventory_count) as i32) < 7 {
            self.put_i16(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id,
                id as i16,
            );
            if id == 0x2765 {
                self.put_u8(
                    ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity,
                    3,
                );
            } else {
                self.put_u8(
                    ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity,
                    quantity as u8,
                );
            }
            self.put_u8(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_iconSize,
                16,
            );
            self.put_u8(
                inventory + field::Inventory_count,
                self.u8(inventory + field::Inventory_count).wrapping_add(1),
            );
            return 1;
        }
        0
    }
    pub(crate) fn notifyItemPickup(&self, id: i32) {}
    pub(crate) fn removeItem(&self, id: i32, inventory: i32) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < (self.u8(inventory + field::Inventory_count) as i32) {
            if id
                == (self.i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                    as i32)
            {
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        if i < (self.u8(inventory + field::Inventory_count) as i32) {
            {
                let place =
                    ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity;
                self.put_u8(place, self.u8(place).wrapping_sub(1));
            };
            if !(self
                .u8(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity)
                != 0)
            {
                self.closeItemGap(inventory, i);
                if ((self.i8(inventory + field::Inventory_selected) as i32) != -1)
                    && ((self.i8(inventory + field::Inventory_selected) as i32)
                        >= (self.u8(inventory + field::Inventory_count) as i32))
                {
                    if (self.i16(
                        ((inventory + field::Inventory_items)
                            + ((self.i8(inventory + field::Inventory_selected) as i32) - 1) * 4)
                            + field::ItemStack_id,
                    ) as i32)
                        != (self.i16(
                            ((inventory + field::Inventory_items)
                                + (self.i8(inventory + field::Inventory_selected) as i32) * 4)
                                + field::ItemStack_id,
                        ) as i32)
                    {
                        self.put_i8(
                            inventory + field::Inventory_removed,
                            self.i8(inventory + field::Inventory_selected),
                        );
                        self.put_i8(inventory + field::Inventory_selected, -1);
                    } else {
                        self.put_i8(inventory + field::Inventory_removed, -128);
                        self.put_i8(
                            inventory + field::Inventory_selected,
                            self.i8(inventory + field::Inventory_selected)
                                .wrapping_sub(1),
                        );
                        self.put_i8(
                            inventory + field::Inventory_cursorSlot,
                            self.i8(inventory + field::Inventory_selected),
                        );
                    }
                }
            }
            return 1;
        }
        0
    }
    pub(crate) fn refundItem(&self, id: i32, inventory: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < (self.u8(inventory + field::Inventory_count) as i32) {
            if (self.i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                as i32)
                == id
            {
                if !(((self.u16((data::itemRules + (id - 10000) * 4) + field::ItemRule_flags)
                    as i32)
                    & 1)
                    != 0)
                {
                    {
                        let place = ((inventory + field::Inventory_items) + i * 4)
                            + field::ItemStack_quantity;
                        self.put_u8(place, self.u8(place).wrapping_add(1));
                    };
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        i = self.u8(inventory + field::Inventory_count) as i32;
        'cycle2: while i > (self.i8(inventory + field::Inventory_removed) as i32) {
            self.put_i16(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id,
                self.i16(
                    ((inventory + field::Inventory_items) + (i - 1) * 4) + field::ItemStack_id,
                ),
            );
            self.put_u8(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_quantity,
                self.u8(((inventory + field::Inventory_items) + (i - 1) * 4)
                    + field::ItemStack_quantity),
            );
            self.put_u8(
                ((inventory + field::Inventory_items) + i * 4) + field::ItemStack_iconSize,
                self.u8(((inventory + field::Inventory_items) + (i - 1) * 4)
                    + field::ItemStack_iconSize),
            );
            i = i.wrapping_sub(1);
        }
        self.put_u8(
            inventory + field::Inventory_count,
            self.u8(inventory + field::Inventory_count).wrapping_add(1),
        );
        self.put_i16(
            ((inventory + field::Inventory_items)
                + (self.i8(inventory + field::Inventory_removed) as i32) * 4)
                + field::ItemStack_id,
            id as i16,
        );
        self.put_u8(
            ((inventory + field::Inventory_items)
                + (self.i8(inventory + field::Inventory_removed) as i32) * 4)
                + field::ItemStack_quantity,
            1,
        );
        self.put_u8(
            ((inventory + field::Inventory_items)
                + (self.i8(inventory + field::Inventory_removed) as i32) * 4)
                + field::ItemStack_iconSize,
            16,
        );
        self.put_i8(
            inventory + field::Inventory_cursorSlot,
            self.i8(inventory + field::Inventory_removed),
        );
        self.put_i8(
            inventory + field::Inventory_selected,
            self.i8(inventory + field::Inventory_cursorSlot),
        );
        self.put_i8(inventory + field::Inventory_removed, -128);
    }
}
