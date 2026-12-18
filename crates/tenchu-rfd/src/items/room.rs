//! The item room limits the bag to six slots including the hook. Tesshu
//! pays for each unit while the other two heroes have a 15-item allowance.
use super::{
    Bag, CAPACITY, Slot, Stock, UNLOCKED,
    stock::Inventory,
    tables::{LIMITS, MENU},
};
use crate::{Pad, campaign::Hero, host::Memory, menu::Keys, save};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const ENABLE: u32 = 0x400;
const RESTOCK: u32 = 0x800;
const EXTENDED: u32 = 0x1000;

#[repr(i8)]
enum Warning {
    StackFull = 1,
    AllowanceUsed,
    NoFreeSlot,
    TooExpensive,
}

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod, Default)]
struct Room {
    funds: i32,
    remaining: i16,
    message_time: i16,
    cursor: i8,
    message: i8,
    reserved: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod, Default, Debug, PartialEq)]
struct Effects {
    moves: u8,
    purchase: u8,
    refund: u8,
    leave: u8,
}

impl Room {
    fn open(&mut self, hero: Hero, bag: &mut Bag, stock: &mut Inventory, saved: &mut save::Stock) {
        stock.reset(bag);
        stock.active = 1;
        for entry in &mut saved.items {
            let Some(limit) = LIMITS.get(entry.id as usize) else {
                break;
            };
            let amount = (entry.count as i8).min(limit.stock);
            entry.count = amount as u8;
            stock.add(entry.id.into(), amount as u16);
        }
        bag.slots[..CAPACITY].fill(Slot::new(-1, 0));
        if hero == Hero::Tesshu {
            self.funds = saved.funds;
            self.remaining = -1;
            self.cursor = 19;
        } else {
            self.remaining = 15;
            self.cursor = 15;
        }
    }

    fn buy(
        &mut self,
        hero: Hero,
        bag: &mut Bag,
        item: usize,
        stock: &mut Stock,
        extended: bool,
    ) -> std::result::Result<(), Warning> {
        if self.remaining == 0 {
            return Err(Warning::AllowanceUsed);
        }
        let slot = bag.find(item as i16).unwrap_or(bag.size as usize);
        if slot >= 6 {
            return Err(Warning::NoFreeSlot);
        }
        let limit = LIMITS[item];
        let max = if extended { limit.stock } else { limit.carry };
        let carried = &mut bag.slots[slot];
        if i16::from(carried.count) >= i16::from(max) {
            return Err(Warning::StackFull);
        }
        let price = i32::from(limit.price);
        if hero == Hero::Tesshu && self.funds < price {
            return Err(Warning::TooExpensive);
        }
        carried.count += 1;
        stock.count -= 1;
        if !extended {
            self.remaining -= 1;
        }
        self.funds = self.funds.wrapping_sub(price);
        self.message_time = 0;
        self.message = 0;
        if slot == bag.size as usize {
            bag.size += 1;
            carried.item = item as i16;
        }
        Ok(())
    }

    fn refund(&mut self, bag: &mut Bag, item: usize, stock: &mut Stock, extended: bool) -> bool {
        let Some(index) = bag.find(item as i16) else {
            return false;
        };
        let slot = &mut bag.slots[index];
        slot.count = slot.count.wrapping_sub(1);
        stock.count = stock.count.wrapping_add(1);
        if !extended {
            self.remaining += 1;
        }
        self.funds = self.funds.wrapping_add(i32::from(LIMITS[item].price));
        self.message_time = 0;
        if slot.count == 0 {
            // The spare cell slides in too, but each icon keeps its radius.
            for i in index..bag.size as usize {
                bag.slots[i].item = bag.slots[i + 1].item;
                bag.slots[i].count = bag.slots[i + 1].count;
            }
            bag.size -= 1;
        }
        true
    }

    fn update(
        &mut self,
        hero: Hero,
        keys: &mut Keys,
        bag: &mut Bag,
        stock: &mut Inventory,
    ) -> Effects {
        let mut effects = Effects::default();
        let grid = &MENU[hero as usize];
        if keys.codes & ENABLE != 0 {
            for cell in grid.iter().filter(|c| c.id >= 0) {
                stock.entries[cell.id as usize].flags |= UNLOCKED;
            }
            keys.codes &= !ENABLE;
        }
        if keys.codes & RESTOCK != 0 {
            self.funds = self.funds.wrapping_add(100000).min(99999999);
            for cell in grid.iter().filter(|c| c.id >= 0) {
                let id = cell.id as usize;
                let entry = &mut stock.entries[id];
                if entry.flags & UNLOCKED != 0 {
                    entry.count = entry.count.wrapping_add(10).min(LIMITS[id].stock as u16);
                }
            }
            keys.codes &= !RESTOCK;
        }
        let extended = keys.codes & EXTENDED != 0;
        if extended && hero != Hero::Tesshu {
            self.remaining = -1;
        }
        for key in [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT] {
            if keys.directions & key == 0 {
                continue;
            }
            let cell = grid[self.cursor as usize];
            let next = match key {
                Pad::UP => cell.up,
                Pad::DOWN => cell.down,
                Pad::LEFT => cell.left,
                _ => cell.right,
            };
            if next >= 0 {
                self.cursor = next;
                self.message_time = 0;
                effects.moves += 1;
            }
        }
        let item = grid[self.cursor as usize].id as usize;
        if let Some(entry) = stock
            .entries
            .get_mut(item)
            .filter(|e| e.flags & UNLOCKED != 0)
        {
            if keys.confirm() && entry.count != 0 {
                effects.purchase = match self.buy(hero, bag, item, entry, extended) {
                    Ok(()) => 21,
                    Err(error) => {
                        self.message = error as i8;
                        self.message_time = 240;
                        20
                    }
                };
            }
            if keys.cancel() && self.remaining < 15 && self.refund(bag, item, entry, extended) {
                effects.refund = 52;
            }
        }
        if keys.pressed & Pad::START != 0 {
            effects.leave = 39
        }
        effects
    }
}

pub(super) fn request(ram: &mut Memory<'_>, open: bool, [a, b, c, d]: [u32; 4]) -> Result<u32> {
    let mut bag: Bag = ram.read(a)?;
    let mut stock: Inventory = ram.read(b)?;
    let mut room: Room = ram.read(c)?;
    let hero = *Hero::ALL
        .get(d as usize)
        .ok_or("Invalid RFD item room hero")?;
    let shared = c + size_of::<Room>() as u32;
    let effects = if open {
        let address = ram.read::<u32>(shared)?;
        let mut saved: save::Stock = ram.read(address)?;
        room.open(hero, &mut bag, &mut stock, &mut saved);
        ram.write(address, bytes_of(&saved))?;
        Effects::default()
    } else {
        if room.cursor as usize >= 32 || bag.size as usize > CAPACITY {
            return Err("Invalid RFD item room selection".into());
        }
        let mut keys: Keys = ram.read(shared)?;
        let effects = room.update(hero, &mut keys, &mut bag, &mut stock);
        ram.write(shared, bytes_of(&keys))?;
        effects
    };
    ram.write(a, bytes_of(&bag))?;
    ram.write(b, bytes_of(&stock))?;
    ram.write(c, bytes_of(&room))?;
    Ok(bytemuck::cast(effects))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::stock::Extra;

    #[test]
    fn tesshu_can_return_a_purchase_after_running_out_of_cash() {
        let mut room = Room::default();
        let mut inventory = Inventory::zeroed();
        let mut bag = Bag::zeroed();
        let mut saved = save::Progress::default().inventory[2];
        saved.funds = 300;
        room.open(Hero::Tesshu, &mut bag, &mut inventory, &mut saved);
        bag.setup(&mut Extra::zeroed(), true);
        let mut keys = Keys {
            confirm: Pad::A,
            cancel: Pad::B,
            pressed: Pad::A,
            ..Default::default()
        };
        room.update(Hero::Tesshu, &mut keys, &mut bag, &mut inventory);
        assert_eq!((room.funds, room.remaining), (0, -2));
        assert_eq!(bag.held(), &[Slot::new(0, 1), Slot::new(9, 1)]);
        room.update(Hero::Tesshu, &mut keys, &mut bag, &mut inventory);
        assert_eq!((room.message, room.message_time), (4, 240));
        keys.pressed = Pad::B | Pad::START;
        let effects = room.update(Hero::Tesshu, &mut keys, &mut bag, &mut inventory);
        assert_eq!((effects.refund, effects.leave), (52, 39));
        assert_eq!(
            (room.funds, room.remaining, room.message_time),
            (300, -1, 0)
        );
        assert_eq!(bag.held(), &[Slot::new(0, 1)]);
        assert_eq!(inventory.entries[9].count, 2);
    }
}
