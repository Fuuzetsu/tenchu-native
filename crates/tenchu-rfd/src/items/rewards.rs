//! Prize draws, including the signed quantity check and the transposed
//! pool lookup used to value Tesshu's leftover equipment.
use super::{Bag, UNLOCKED, stock::Inventory, tables::LIMITS};
use crate::{campaign::Hero, host::Memory, random::Random};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const RANKS: [[u8; 8]; 5] = [
    [0, 3, 0, 0, 0, 0, 0, 0],
    [0, 3, 2, 0, 0, 0, 0, 0],
    [0, 3, 3, 2, 0, 0, 0, 0],
    [1, 4, 3, 3, 0, 1, 0, 4],
    [2, 4, 4, 4, 1, 0, 2, 0],
];
const NINJA: [&[i16]; 3] = [&[5, 3, 8, 13, 11], &[14, 12, 4, 7], &[30, 9, 10, 2]];
const TESSHU: [&[i16]; 3] = [&[6, 3], &[11, 4, 7], &[14, 9, 2]];
const SPECIAL: [i16; 2] = [22, 41];
const MASTER: [[i16; 3]; 12] = [
    [23, 18, 27],
    [18, 17, 1],
    [20, 23, 58],
    [59, 20, 59],
    [24, 58, 25],
    [17, 59, 18],
    [15, 15, 29],
    [58, 21, 26],
    [21, 42, 0],
    [42, 24, 0],
    [44, 44, 0],
    [43, 43, 0],
];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub(crate) struct Reward {
    pub item: i16,
    pub count: u8,
    reserved: u8,
}

const SUPPLIES: usize = 0;
const EXTRAS: usize = 13;
const BONUSES: usize = 26;
const CARRIED: usize = 39;

struct Awards<'a> {
    inventory: &'a mut Inventory,
    rows: [Reward; 45],
}

impl Awards<'_> {
    fn unlocked(&self, item: i16) -> bool {
        self.inventory.entries[item as usize].flags & UNLOCKED != 0
    }

    fn grant(&mut self, group: usize, item: i16, count: u8) {
        // A full group spills into the first slot of the next group.
        let i = self.rows[group..group + 13]
            .iter()
            .position(|r| r.item == item || r.item == 0)
            .unwrap_or(13);
        let slot = &mut self.rows[group + i];
        let limit = LIMITS[item as usize].stock;
        let have = self.inventory.entries[item as usize].count;
        let space = (i32::from(limit) - i32::from(have) - i32::from(slot.count)) as i8;
        let quantity = space.min(count as i8);
        if quantity != 0 {
            slot.item = item;
            slot.count = slot.count.wrapping_add_signed(quantity);
        }
    }

    fn carry(&mut self, bag: &Bag) {
        // The game scans five pools of three instead of three pools of
        // five. The last two overlap the special and master item tables.
        let overlap = [
            SPECIAL[1],
            MASTER[0][0],
            MASTER[0][1],
            MASTER[1][2],
            MASTER[2][0],
            MASTER[2][1],
        ];
        let mut out = CARRIED;
        for slot in bag.held().iter().skip(1) {
            if TESSHU.iter().any(|pool| pool.contains(&slot.item))
                || overlap.contains(&slot.item)
                || MASTER.iter().any(|r| r[2] == slot.item)
            {
                self.rows[out].item = slot.item;
                self.rows[out].count = slot.count;
                out += 1;
            }
        }
    }

    fn distribute(
        &mut self,
        bag: &mut Bag,
        hero: Hero,
        mission: usize,
        rank: usize,
        rng: &mut Random,
    ) -> i16 {
        if hero == Hero::Tesshu {
            self.carry(bag);
        }
        self.inventory.store(bag, false);
        let pools = if hero == Hero::Tesshu { TESSHU } else { NINJA };
        let [
            refill,
            low,
            mid,
            high,
            special,
            random_special,
            master,
            random_master,
        ] = RANKS[rank - 1];
        if refill != 0 {
            for &id in pools.into_iter().flatten() {
                if self.unlocked(id) {
                    self.grant(SUPPLIES, id, refill);
                }
            }
        }
        for (pool, draws) in pools.into_iter().zip([low, mid, high]) {
            for _ in 0..draws {
                let item = pool[rng.below(pool.len() as i32) as usize];
                self.grant(
                    if self.unlocked(item) {
                        SUPPLIES
                    } else {
                        EXTRAS
                    },
                    item,
                    1,
                );
            }
        }
        if special != 0 {
            for id in SPECIAL {
                self.grant(BONUSES, id, special);
            }
        }
        for _ in 0..random_special {
            let index = usize::from(rng.below(10) >= 6);
            self.grant(BONUSES, SPECIAL[index], 1);
        }
        let mut candidates = [0; 12];
        let mut n = 0;
        for item in MASTER.map(|row| row[hero as usize]) {
            if item != 0 && self.unlocked(item) {
                if master != 0 {
                    self.grant(BONUSES, item, master);
                }
                candidates[n] = item;
                n += 1;
            }
        }
        if n > 0 {
            for _ in 0..random_master {
                let item = candidates[rng.below(n as i32) as usize];
                self.grant(BONUSES, item, 1);
            }
        }
        let mut new_master = 0;
        if rank == 5 {
            // Rikimaru's bonus mission reads the zero padding after the
            // twelfth entry (XBE 0x4ecea0).
            let item = MASTER.get(mission).map_or(0, |row| row[hero as usize]);
            if item != 0 {
                if self.unlocked(item) {
                    self.grant(BONUSES, item, 1);
                } else {
                    new_master = item;
                }
            }
        }
        for i in 0..13 {
            for start in [SUPPLIES, EXTRAS, BONUSES] {
                let reward = self.rows[start + i];
                if reward.count != 0 {
                    self.inventory.add(reward.item, reward.count.into());
                }
            }
        }
        if new_master != 0 {
            self.inventory.add(new_master, 1);
        }
        new_master
    }
}

pub(crate) fn award(
    rng: &mut Random,
    ram: &mut Memory<'_>,
    bag: u32,
    stock: u32,
    hero: Hero,
    mission: usize,
    rank: usize,
) -> Result<(i16, [Reward; 45])> {
    let mut loadout: Bag = ram.read(bag)?;
    let mut inventory: Inventory = ram.read(stock)?;
    let mut awards = Awards {
        inventory: &mut inventory,
        rows: [Reward::zeroed(); 45],
    };
    let master = awards.distribute(&mut loadout, hero, mission, rank, rng);
    let rows = awards.rows;
    ram.write(stock, bytes_of(&inventory))?;
    ram.write(bag, bytes_of(&loadout))?;
    Ok((master, rows))
}

impl Reward {
    pub(crate) fn value(self) -> i32 {
        i32::from(LIMITS[self.item as usize].price) * i32::from(self.count)
    }
    pub(crate) fn icon(item: i16) -> [i8; 2] {
        super::tables::ICONS[item as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{DEFAULTS, Slot};

    #[test]
    fn tesshu_carry_over_and_prize_order() {
        // Captured from the original carry.inl / award.inl in a rank-four
        // case with stock for every third item and a pending stock reward.
        let mut bag = Bag::zeroed();
        bag.size = 7;
        bag.reward = 58;
        bag.slots[0] = Slot::new(0, 1);
        for i in 1..=6 {
            bag.slots[i] = Slot::new(12 + i as i16, i as u8 + 1);
        }
        let mut inventory = Inventory::zeroed();
        for (i, slot) in inventory.entries.iter_mut().enumerate().take(60) {
            slot.flags = DEFAULTS[i].flags;
            if i % 3 == 2 {
                slot.flags |= UNLOCKED;
                slot.count = LIMITS[i].stock as u16 / 2;
            }
        }
        let mut awards = Awards {
            inventory: &mut inventory,
            rows: Zeroable::zeroed(),
        };
        let mut rng = Random(0xabcde342 + 2 * 1381 + 2 * 500 + 4);
        assert_eq!(awards.distribute(&mut bag, Hero::Tesshu, 4, 4, &mut rng), 0);
        let items = |base, count| {
            awards.rows[base..base + count]
                .iter()
                .filter(|r| r.count != 0)
                .map(|r| (r.item, r.count))
                .collect::<Vec<_>>()
        };
        assert_eq!(items(SUPPLIES, 13), [(11, 2), (14, 2), (2, 3)]);
        assert_eq!(items(EXTRAS, 13), [(6, 2), (3, 2), (4, 2)]);
        assert_eq!(items(BONUSES, 13), [(41, 1), (59, 2), (58, 1), (26, 1)]);
        assert_eq!(items(CARRIED, 6), [(14, 3), (18, 7)]);
        assert_eq!(rng.0, 0xf5582d69);
    }
}
