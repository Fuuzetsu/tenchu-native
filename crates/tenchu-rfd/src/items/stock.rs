use super::{
    Bag, CAPACITY, DEFAULTS, EXCHANGE, Slot, Stock, UNLOCKED, flags,
    tables::{LIMITS, MENU},
};
use crate::save;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Inventory {
    pub(super) entries: [Stock; 66],
    pub(super) active: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Extra {
    pub size: u8,
    padding: u8,
    pub(super) slots: [Slot; CAPACITY],
}

impl Extra {
    pub fn set(&mut self, item: i16) {
        if self.size as usize >= CAPACITY {
            return;
        }
        let index = self.slots[..self.size as usize]
            .iter()
            .position(|s| s.item == item)
            .unwrap_or_else(|| {
                self.size += 1;
                self.size as usize - 1
            });
        self.slots[index] = Slot {
            item,
            count: 2,
            radius: 10,
        };
    }
}

impl Inventory {
    pub fn reset(&mut self, bag: &mut Bag) {
        self.active = 0;
        self.entries = DEFAULTS.map(|entry| Stock { count: 0, ..entry });
        bag.clear();
        bag.size = 0;
        bag.deferred = 0;
    }

    pub fn add(&mut self, id: i16, amount: u16) {
        if let Some(entry) = self.entries.get_mut(id as usize) {
            entry.flags |= UNLOCKED;
            entry.count = entry.count.wrapping_add(amount).min(99);
        }
    }

    pub fn store(&mut self, bag: &mut Bag, equipment_only: bool) {
        for slot in bag.held().iter().skip(1) {
            if !equipment_only || flags(slot.item) & EXCHANGE != 0 {
                self.add(slot.item, slot.count.into());
            }
        }
        if !equipment_only {
            if bag.reward != -1 {
                self.add(bag.reward, 1);
                bag.reward = -1;
            }
            bag.clear();
        }
    }

    pub fn save(&self, out: &mut save::Stock) {
        if self.active == 0 {
            return;
        }
        let mut persistent = self
            .entries
            .iter()
            .enumerate()
            .filter(|(id, entry)| matches!(id,0..=30|34..=45|58|59) && entry.flags & UNLOCKED != 0)
            .map(|(id, entry)| save::Item {
                id: id as i8,
                count: entry.count as u8,
            });
        out.items
            .fill_with(|| persistent.next().unwrap_or(save::Item::EMPTY));
    }
}

impl save::Progress {
    pub(super) fn grant_all_items(&mut self) {
        for (stock, menu) in self.inventory.iter_mut().zip(MENU) {
            let mut choices = menu
                .iter()
                .filter(|cell| cell.id >= 0)
                .map(|cell| save::Item {
                    id: cell.id as i8,
                    count: LIMITS[cell.id as usize].stock.min(100) as u8,
                });
            stock
                .items
                .fill_with(|| choices.next().unwrap_or(save::Item::EMPTY));
        }
    }
}

impl Bag {
    pub(super) fn clear(&mut self) {
        self.size = 1;
        self.selected = 0;
        self.cursor = 0;
        self.last_cursor = 0;
    }

    pub(super) fn reset(&mut self, extra: &mut Extra) {
        self.clear();
        self.previous = -1;
        self.deferred = 0;
        self.slots[0] = Slot::new(0, 1);
        extra.size = 0;
    }

    pub(super) fn setup(&mut self, extra: &mut Extra, reset: bool) {
        self.selected = 0;
        self.cursor = 0;
        self.last_cursor = 0;
        self.deferred = 0;
        self.reward = -1;
        if reset {
            self.reset(extra);
            self.unknown08 = 0;
            self.quick_item = 3;
        }
    }

    pub(super) fn give_starting(&mut self, stage: i32) {
        let preset: &[(i16, u8)] = match stage {
            17 => &[(3, 1), (5, 3), (12, 1), (8, 3)],
            // These stages only read the first entry of their six-item preset.
            20..=25 => &[(5, 4)],
            _ => &[(5, 4), (8, 4), (18, 3), (3, 1)],
        };
        for &(id, count) in preset {
            self.slots[self.size as usize] = Slot::new(id, count);
            self.size += 1;
        }
    }
}
