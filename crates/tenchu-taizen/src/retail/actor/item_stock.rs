use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn addProfileStock(&self, character: i32, slot: i32, amount: i32) {
        let stock: i32 = ((data::profileData + field::SaveProfile_stock) + character * 68)
            + field::CharacterStock_count;
        let count: i32 = stock + slot;
        {
            let place = count;
            self.put_i8(
                place,
                ((self.i8(place) as i32) + ((amount as i8) as i32)) as i8,
            );
        };
        if (self.i8(count) as i32) > 99 {
            self.put_i8(count, 99);
        }
    }
    pub(crate) fn canStoreItem(&self, id: i32) -> i32 {
        let mut keep: i32 = 1;
        match id {
            0x2739 | 0x2743 | 0x274e => keep = 0,
            _ => {}
        }
        keep
    }
    pub(crate) fn storePlayerInventory(&self, character: i32, inventory: i32) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        if self.u8(inventory + field::Inventory_count) != 0 {
            count = self.u8(inventory + field::Inventory_count) as i32;
            i = 0;
            'cycle1: while i < count {
                if self.canStoreItem(
                    self.i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                        as i32,
                ) != 0
                {
                    match self
                        .i16(((inventory + field::Inventory_items) + i * 4) + field::ItemStack_id)
                        as i32
                    {
                        0x2711 => {
                            self.addProfileStock(
                                character,
                                0,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2713 => {
                            self.addProfileStock(
                                character,
                                1,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2718 => {
                            self.addProfileStock(
                                character,
                                2,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2724 => {
                            self.addProfileStock(
                                character,
                                3,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2719 => {
                            self.addProfileStock(
                                character,
                                4,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2742 => {
                            self.addProfileStock(
                                character,
                                5,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2730 => {
                            self.addProfileStock(
                                character,
                                6,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2739 => {
                            self.addProfileStock(
                                character,
                                7,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2748 => {
                            self.addProfileStock(
                                character,
                                8,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2749 => {
                            self.addProfileStock(
                                character,
                                9,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2746 => {
                            self.addProfileStock(
                                character,
                                10,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x274d => {
                            self.addProfileStock(
                                character,
                                11,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2745 => {
                            self.addProfileStock(
                                character,
                                12,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2744 => {
                            self.addProfileStock(
                                character,
                                13,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2723 => {
                            self.addProfileStock(
                                character,
                                14,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2715 => {
                            self.addProfileStock(
                                character,
                                15,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2714 => {
                            self.addProfileStock(
                                character,
                                16,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2734 => {
                            self.addProfileStock(
                                character,
                                17,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2722 => {
                            self.addProfileStock(
                                character,
                                18,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x272f => {
                            self.addProfileStock(
                                character,
                                19,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2716 => {
                            self.addProfileStock(
                                character,
                                20,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        0x2743 => {
                            self.addProfileStock(
                                character,
                                21,
                                self.u8(((inventory + field::Inventory_items) + i * 4)
                                    + field::ItemStack_quantity)
                                    as i32,
                            );
                        }
                        _ => {}
                    }
                }
                i = i.wrapping_add(1);
            }
            self.put_u8(
                inventory + field::Inventory_count,
                self.u8(inventory + field::Inventory_count).wrapping_sub(1),
            );
            'cycle3: while self.u8(inventory + field::Inventory_count) != 0 {
                self.put_u8(
                    inventory + field::Inventory_count,
                    self.u8(inventory + field::Inventory_count).wrapping_sub(1),
                );
            }
        }
    }
    pub(crate) fn restoreSelectedItems(&self, character: i32, items: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 6 {
            if !(self.i16((items + field::SelectedItems_id) + i * 2) != 0) {
                break 'cycle1;
            }
            match self.i16((items + field::SelectedItems_id) + i * 2) as i32 {
                0x2711 => {
                    self.addProfileStock(
                        character,
                        0,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2713 => {
                    self.addProfileStock(
                        character,
                        1,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2718 => {
                    self.addProfileStock(
                        character,
                        2,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2724 => {
                    self.addProfileStock(
                        character,
                        3,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2719 => {
                    self.addProfileStock(
                        character,
                        4,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2742 => {
                    self.addProfileStock(
                        character,
                        5,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2730 => {
                    self.addProfileStock(
                        character,
                        6,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2739 => {
                    self.addProfileStock(
                        character,
                        7,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2748 => {
                    self.addProfileStock(
                        character,
                        8,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2749 => {
                    self.addProfileStock(
                        character,
                        9,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2746 => {
                    self.addProfileStock(
                        character,
                        10,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x274d => {
                    self.addProfileStock(
                        character,
                        11,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2745 => {
                    self.addProfileStock(
                        character,
                        12,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2744 => {
                    self.addProfileStock(
                        character,
                        13,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2723 => {
                    self.addProfileStock(
                        character,
                        14,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2715 => {
                    self.addProfileStock(
                        character,
                        15,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2714 => {
                    self.addProfileStock(
                        character,
                        16,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2734 => {
                    self.addProfileStock(
                        character,
                        17,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2722 => {
                    self.addProfileStock(
                        character,
                        18,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x272f => {
                    self.addProfileStock(
                        character,
                        19,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2716 => {
                    self.addProfileStock(
                        character,
                        20,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                0x2743 => {
                    self.addProfileStock(
                        character,
                        21,
                        self.u8((items + field::SelectedItems_count) + i) as i32,
                    );
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }
}
