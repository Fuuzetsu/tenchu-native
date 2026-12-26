//! Carried equipment, stock and pickups. Inventory slots use item indices,
//! while stage objects and actions refer to the same items with a 10000 bias.
use crate::host::Memory;
use bytemuck::{Pod, Zeroable, bytes_of};
use tables::DEFAULTS;
use tenchu_assets::Result;

pub(crate) mod aim;
pub(crate) mod attachment;
pub(crate) mod bridge;
pub(crate) mod caltrops;
pub(crate) mod charm;
pub(crate) mod contacts;
pub(crate) mod dispatch;
pub(crate) mod draw;
pub(crate) mod equipment;
pub(crate) mod flight;
pub(crate) mod fuse;
pub(crate) mod grapple;
pub(crate) mod hold;
mod icons;
pub(crate) use icons::controls;
pub(crate) mod lifetime;
pub(crate) mod loss;
pub(crate) mod manager;
pub(crate) mod motion;
pub(crate) mod pickup;
pub(crate) mod placements;
pub(crate) mod retrieve;
pub(crate) mod rewards;
pub(crate) mod rocket;
pub(crate) mod room;
pub(crate) mod settle;
pub(crate) mod shadow;
pub(crate) mod spawn;
mod stock;
mod tables;
pub(crate) mod transition;
pub(crate) mod world;

pub(crate) const BAG: u32 = 1840;
pub(crate) const BASE: i32 = 10000;
const CAPACITY: usize = 7;
const MAX_STACK: u8 = 25;
const BOW: i16 = 33;
const REUSABLE: u16 = 1;
const UNLOCKED: u16 = 2;
const EXCHANGE: u16 = 0x80;
const STAGE_ONLY: u16 = 0x100;
const SHRINK: u8 = 0xc0;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Stock {
    flags: u16,
    count: u16,
}

#[derive(
    Clone, Copy, Pod, Zeroable, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[repr(C)]
struct Slot {
    item: i16,
    count: u8,
    radius: u8,
}

impl Slot {
    fn new(item: i16, count: u8) -> Self {
        Self {
            item,
            count,
            radius: 16,
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Bag {
    size: u8,
    selected: i8,
    cursor: i8,
    last_cursor: i8,
    previous: i8,
    deferred: u8,
    reward: i16,
    unknown08: i32,
    quick_item: i32,
    equipped: i32,
    stage: u32,
    // The extra slot overlaps the pickup timer/status. Only the item
    // room's removal operation copies the spare slot over the last one.
    slots: [Slot; CAPACITY + 1],
}

pub(crate) fn edit_bag(
    ram: &mut crate::host::Memory<'_>,
    actor: u32,
    counts: &[u8; 60],
) -> Result<()> {
    let mut bag: Bag = ram.read(actor + 1840)?;
    if bag.deferred & 0xc0 != 0 || matches!(ram.read::<u32>(actor + 808)?, 90 | 84) {
        return Err("Finish using the current item first.".into());
    }
    if bag.size as usize > CAPACITY || bag.stage == 0 {
        return Err("This player has no active loadout.".into());
    }
    bag.edit(counts)?;
    ram.write(actor + 1840, bytemuck::bytes_of(&bag))
}

pub(crate) fn pickup_restriction(character: i32) -> u32 {
    match character {
        10 | 37 | 76..=78 => 1,
        57..=59 | 61 | 63 | 72 => 2,
        _ => 0,
    }
}

pub(crate) fn inspect_bag(ram: &Memory<'_>, actor: u32, player: &mut crate::Player) -> Result<()> {
    let bag: Bag = ram.read(actor + BAG)?;
    player.selected = -1;
    for (i, slot) in bag.slots[..CAPACITY]
        .iter()
        .take(usize::from(bag.size))
        .enumerate()
    {
        if let Some(count) = player.items.get_mut(slot.item as usize) {
            *count = slot.count;
            if i as i8 == bag.selected {
                player.selected = i32::from(slot.item);
            }
        }
    }
    Ok(())
}

fn read_bag(ram: &Memory<'_>, address: u32) -> Result<Bag> {
    let bag: Bag = ram.read(address)?;
    if bag.size as usize > bag.slots.len() {
        return Err("Invalid RFD bag length".into());
    }
    Ok(bag)
}

pub(crate) fn loadout(base: u32, player: u32) -> u32 {
    base + player * size_of::<Bag>() as u32
}

pub(crate) fn equip_player(
    ram: &mut Memory<'_>,
    actor: u32,
    source: u32,
    character: u8,
) -> Result<()> {
    let mut bag = read_bag(ram, source)?;
    bag.slots[CAPACITY] = Slot::zeroed();
    if bag.find(45).is_some_and(|i| bag.slots[i].count != 0) {
        let flags = ram.read::<u8>(actor + 914)?;
        ram.write(actor + 914, &[flags | 64])?;
    }
    ram.write(actor + 1370, &[0; 2])?;
    bag.equipped = BASE + i32::from(weapon(character));
    ram.write(actor + BAG, bytes_of(&bag))
}

fn weapon(character: u8) -> i16 {
    match character {
        1 => 37,
        2 => 40,
        _ => 34,
    }
}

// Exchanging equipment moves the borrowed weapon into the bag.
pub(crate) fn restore_weapon(
    ram: &mut Memory<'_>,
    actor: u32,
    swap: crate::model::requests::Swap,
) -> Result<()> {
    let mut bag: Bag = ram.read(actor + BAG)?;
    let borrowed = weapon(swap.fighter);
    let original = weapon(swap.original);
    if bag.equipped == BASE + i32::from(borrowed) {
        bag.equipped = BASE + i32::from(original);
    } else {
        for slot in &mut bag.slots {
            if slot.item == borrowed {
                slot.item = original;
            }
        }
    }
    ram.write(actor + BAG, bytes_of(&bag))
}

pub(crate) fn return_equipment(
    ram: &mut Memory<'_>,
    actor: u32,
    player: u32,
    inventories: u32,
    loadouts: u32,
) -> Result<()> {
    let bag: Bag = ram.read(actor + BAG)?;
    ram.write(loadout(loadouts, player), bytes_of(&bag))?;
    let address = inventories + player * size_of::<stock::Inventory>() as u32;
    let mut inventory: stock::Inventory = ram.read(address)?;
    let id = bag.equipped.wrapping_sub(BASE);
    if matches!(id, 32 | 34..=40 | 47) && inventory.entries[id as usize].count == 0 {
        inventory.add(id as i16, 1);
    }
    if ram.read::<u8>(actor + 914)? & 1 != 0 {
        inventory.add(21, 1);
    }
    ram.write(address, bytes_of(&inventory))
}

pub(crate) fn refund(ram: &mut Memory<'_>, actor: u32, id: i16) -> Result<()> {
    let mut bag = read_bag(ram, actor + BAG)?;
    bag.restore(id);
    ram.write(actor + BAG, bytes_of(&bag))
}

pub(crate) fn has_item(ram: &Memory<'_>, address: u32, id: i16) -> Result<bool> {
    Ok(read_bag(ram, address)?.find(id).is_some())
}

pub(crate) fn take_item(ram: &mut Memory<'_>, address: u32, id: i16) -> Result<bool> {
    let mut bag = read_bag(ram, address)?;
    let used = bag.take(id);
    if used {
        ram.write(address, bytes_of(&bag))?;
    }
    Ok(used)
}

fn flags(item: i16) -> u16 {
    DEFAULTS.get(item as usize).map_or(0, |entry| entry.flags)
}

impl Bag {
    fn held(&self) -> &[Slot] {
        &self.slots[..usize::from(self.size)]
    }

    fn find(&self, id: i16) -> Option<usize> {
        self.held().iter().position(|s| s.item == id)
    }

    fn remove(&mut self, i: usize, spare: bool) {
        self.slots
            .copy_within(i + 1..usize::from(self.size) + usize::from(spare), i);
        self.size -= 1;
    }

    fn spend(&mut self, i: usize) -> bool {
        let s = &mut self.slots[i];
        s.count = s.count.wrapping_sub(1);
        if s.count != 0 {
            return false;
        }
        self.remove(i, false);
        true
    }

    fn can_carry(&self, id: i16) -> bool {
        let unique = matches!(id, 32 | 47);
        if unique && self.equipped == BASE + i32::from(id) {
            return false;
        }
        match self.find(id) {
            Some(i) => !unique && self.slots[i].count < MAX_STACK,
            None => self.held().len() < CAPACITY,
        }
    }

    fn add(&mut self, id: i16, amount: u8) -> bool {
        let amount = if id == BOW { 3 } else { amount };
        if let Some(i) = self.find(id) {
            let s = &mut self.slots[i];
            if s.count >= MAX_STACK {
                return false;
            }
            s.count = s.count.wrapping_add(amount).min(MAX_STACK);
        } else {
            if self.held().len() >= CAPACITY {
                return false;
            }
            self.slots[self.size as usize] = Slot::new(id, amount);
            self.size += 1;
        }
        true
    }

    fn take(&mut self, id: i16) -> bool {
        let Some(i) = self.find(id) else {
            return false;
        };
        if self.spend(i) && self.selected >= self.size as i8 {
            // Compare after shifting. The previous last slot still contains
            // the old value, even though it is now outside the bag.
            let old = self.selected as usize;
            if old == 0 || self.slots[old - 1].item != self.slots[old].item {
                self.deselect();
            } else {
                self.previous = 127;
                self.selected -= 1;
                self.last_cursor = self.selected;
            }
        }
        true
    }

    fn deselect(&mut self) {
        self.previous = self.selected;
        self.selected = -1;
    }

    fn consume(&mut self, id: i16) -> bool {
        let Some(index) = self.find(id) else {
            return false;
        };
        if flags(id) & REUSABLE == 0 && self.spend(index) {
            self.deselect();
        }
        true
    }

    fn restore(&mut self, id: i16) {
        if let Some(index) = self.find(id) {
            if flags(id) & REUSABLE == 0 {
                self.slots[index].count = self.slots[index].count.wrapping_add(1);
            }
            return;
        }
        let index = self.previous as usize;
        let end = self.held().len();
        if index > end || end == self.slots.len() {
            return;
        }
        self.slots.copy_within(index..end, index + 1);
        self.slots[index] = Slot::new(id, 1);
        self.size += 1;
        self.selected = self.previous;
        self.last_cursor = self.previous;
        self.previous = 127;
    }

    fn usable(&self, state: u32) -> Option<i16> {
        let id = self.held().get(self.selected as usize)?.item;
        // Only the first matching stance participates in this test.
        let restriction = if state & 8 != 0 {
            4
        }
        // on wall
        else if state & 0x2000_0000 != 0 {
            8
        }
        // low stance
        else if state & 0x4000_0000 != 0 {
            16
        }
        // disguise
        else if state & 0x0800_0000 != 0 {
            32
        }
        // on ceiling
        else if state & (0x800 | 0x20_0000) != 0 {
            return None;
        } else {
            0
        };
        (flags(id) & restriction == 0 && self.deferred & SHRINK == 0).then_some(id)
    }

    fn use_selected(&mut self, stage_result: i32, keep: bool) -> i32 {
        let i = self.selected as usize;
        let Some(slot) = self.held().get(i) else {
            return -1;
        };
        let id = slot.item;
        let code = i32::from(id) + BASE;
        match stage_result {
            0 => return -1,
            1 => {
                self.deferred |= 0x40 | id as u8;
                return -1;
            }
            -1 if flags(id) & STAGE_ONLY != 0 => return -1,
            -1 if flags(id) & EXCHANGE != 0 => {
                let old = (self.equipped - BASE) as i16;
                self.slots[i].item = old;
                self.equipped = code;
                if flags(old) & REUSABLE == 0 {
                    self.take(old);
                }
                return code;
            }
            _ => {}
        }
        if !keep && flags(id) & REUSABLE == 0 && self.spend(i) {
            if self.cursor >= self.size as i8 {
                self.cursor = 0;
            }
            self.deselect();
        }
        code
    }

    fn edit(&mut self, counts: &[u8; 60]) -> Result<()> {
        let selected = self.held().get(self.selected as usize).map(|s| s.item);
        let mut bag = *self;
        for i in (0..bag.held().len()).rev() {
            if counts.get(bag.slots[i].item as usize) == Some(&0) {
                bag.remove(i, false);
            }
        }
        for (index, &count) in counts.iter().enumerate() {
            if count == 0 || count == 255 {
                continue;
            }
            let id = index as i16;
            if let Some(i) = bag.find(id) {
                bag.slots[i].count = count;
            } else if !bag.add(id, count) {
                return Err("All seven slots are in use. Remove an item first.".into());
            }
        }
        if bag.size == 0 {
            return Err("The item wheel needs at least one item.".into());
        }
        bag.selected = selected.and_then(|id| bag.find(id)).unwrap_or(0) as i8;
        bag.cursor = bag.selected;
        bag.last_cursor = bag.selected;
        bag.previous = 127;
        *self = bag;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stock::{Extra, Inventory};

    fn bag() -> Bag {
        let mut bag = Bag::zeroed();
        bag.setup(&mut Extra::zeroed(), true);
        bag
    }

    #[test]
    fn depleted_slot_refund_and_cursor_rules() {
        let mut bag = bag();
        bag.add(3, 1);
        bag.add(5, 4);
        bag.selected = 1;
        bag.cursor = 2;
        let before = bag;
        assert_eq!(bag.use_selected(-1, false), BASE + 3);
        assert_eq!((bag.selected, bag.previous, bag.cursor), (-1, 1, 0));
        assert_eq!(bag.slots[1].item, 5);
        bag.restore(3);
        assert_eq!(bag.held(), before.held());
        assert_eq!((bag.selected, bag.last_cursor, bag.previous), (1, 1, 127));
        let mut consume = before;
        assert!(consume.consume(3));
        assert_eq!(
            (consume.selected, consume.previous, consume.cursor),
            (-1, 1, 2)
        );
        let mut take = before;
        take.selected = 2;
        assert!(take.take(3));
        assert_eq!(
            (take.selected, take.last_cursor, take.previous),
            (1, 1, 127)
        );
    }

    #[test]
    fn capacity_bow_pickup_and_gear_swaps() {
        let mut bag = bag();
        assert!(bag.add(BOW, 1));
        assert_eq!(bag.slots[1].count, 3);
        for _ in 0..8 {
            assert!(bag.add(BOW, 15));
        }
        assert_eq!(bag.slots[1].count, 25);
        assert!(!bag.can_carry(BOW));
        assert!(bag.add(35, 1));
        bag.equipped = BASE + 32;
        assert!(!bag.can_carry(32));
        bag.selected = 2;
        assert_eq!(bag.use_selected(-1, false), BASE + 35);
        assert_eq!(bag.size, 2);
        assert_eq!(bag.equipped, BASE + 35);
        let mut edit = [255; 60];
        edit[1..7].fill(3);
        let original = bag;
        assert!(bag.edit(&edit).is_err());
        assert_eq!(bag.held(), original.held());
    }

    #[test]
    fn stance_priority_and_key_deferral() {
        let mut bag = bag();
        bag.add(8, 2);
        bag.selected = 1;
        assert_eq!(bag.usable(0x2000_0000), None);
        assert_eq!(bag.usable(0x2000_0008), Some(8));
        assert_eq!(bag.usable(0x800), None);
        bag.add(49, 1);
        bag.selected = 2;
        assert_eq!(bag.use_selected(1, false), -1);
        assert_eq!(bag.deferred, 0x40 | 49);
        assert_eq!(bag.usable(0), None);
        assert_eq!(bag.held()[2].count, 1);
    }

    #[test]
    fn stages_and_storage_filter_nonpersistent_items() {
        let mut bag = bag();
        let mut inv = Inventory::zeroed();
        inv.reset(&mut bag);
        bag.reset(&mut Extra::zeroed());
        bag.give_starting(23);
        assert_eq!(bag.held(), &[Slot::new(0, 1), Slot::new(5, 4)]);
        bag.reward = 58;
        inv.add(5, 98);
        inv.add(49, 1);
        inv.store(&mut bag, false);
        assert_eq!(bag.reward, -1);
        assert_eq!(bag.held(), &[Slot::new(0, 1)]);
        let mut saved = crate::save::Progress::default().inventory[2];
        inv.active = 1;
        inv.save(&mut saved);
        assert_eq!(saved.funds, 1000);
        assert_eq!(
            &saved.items[..3],
            &[
                crate::save::Item { id: 5, count: 99 },
                crate::save::Item { id: 58, count: 1 },
                crate::save::Item::EMPTY
            ]
        );
    }
}
