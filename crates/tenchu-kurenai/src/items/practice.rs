//! A practice stack replaces what the player carries. Remember the displaced
//! count for the results rack, including ordinary pickups made after the edit.
use super::{BASE, Inventory, Slot};
use crate::practice::{Counts, SUPPLIES, allows};
use tenchu_assets::{Result, kurenai::player::Hero};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct PracticeBag {
    pub(super) returns: Counts,
    #[serde(skip)]
    held: u64,
    #[serde(skip)]
    transfers: Transfers,
}

// A stack picked up from another actor can contain both ordinary loot and
// practice supplies. Spend borrowed units first. The item task is allocated
// after the action has already removed a unit, sometimes the whole stack.
// A temporary issue against an edited stack means no unit was deducted.
// A temporary issue against an ordinary stack spent one borrowed unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Transfers {
    counts: [u8; SUPPLIES.len()],
    issued: Option<i16>,
}

fn supply(item: i16) -> Option<usize> {
    SUPPLIES
        .binary_search(&u8::try_from(item.checked_sub(BASE)?).ok()?)
        .ok()
}

impl PracticeBag {
    pub(super) fn edited(&self, item: i16) -> bool {
        supply(item).is_some_and(|i| self.returns[i].is_some())
    }

    pub(super) fn collect(&mut self, item: i16, count: u8, temporary: bool) {
        let Some(i) = supply(item) else { return };
        match (&mut self.returns[i], temporary) {
            (Some(n), false) => *n = n.saturating_add(count).min(99),
            (None, true) => self.transfers.counts[i] += count,
            _ => (),
        }
    }

    pub(super) fn spend(&mut self, item: i16, held: bool) {
        self.transfers.issued = held.then_some(item);
        if let Some(i) = supply(item)
            && self.transfers.counts[i] > 0
        {
            self.transfers.counts[i] -= 1;
            self.transfers.issued = Some(item);
        }
    }

    pub(super) fn cancel_free_use(&mut self, item: i16) -> bool {
        if self.edited(item) && self.transfers.issued == Some(item) {
            self.transfers.issued = None;
            return true;
        }
        false
    }

    pub(super) fn cancel(&mut self, item: i16) {
        if self.transfers.issued.take() == Some(item) {
            self.collect(item, 1, true);
        }
    }
}

impl Inventory {
    pub(crate) fn practice_source(&self, item: i16) -> bool {
        self.practice
            .as_ref()
            .is_some_and(|bag| bag.edited(item) || bag.transfers.issued == Some(item))
    }

    pub(crate) fn transfers(&self) -> Option<Transfers> {
        let t = self.practice.as_ref()?.transfers;
        (t != Transfers::default()).then_some(t)
    }

    pub(crate) fn restore_transfers(&mut self, t: Transfers) -> Result<()> {
        if t.issued.is_some_and(|item| supply(item).is_none())
            || t.counts.into_iter().zip(SUPPLIES).any(|(n, id)| {
                let item = BASE + i16::from(id);
                n != 0 && (n > self.count(item) || self.practice_source(item))
            })
        {
            return Err("Invalid Kurenai practice supply counts".into());
        }
        self.practice
            .as_mut()
            .ok_or("Missing Kurenai practice bag")?
            .transfers = t;
        Ok(())
    }

    /// Return the original supplies and subsequent pickups for the Story
    /// rack or Survival score. Slot zero is the grappling hook.
    pub(crate) fn remaining_items(&self) -> impl DoubleEndedIterator<Item = (i16, u8)> + '_ {
        let carried = self.active().iter().skip(1).filter_map(|slot| {
            if let Some(bag) = &self.practice
                && let Some(i) = supply(slot.item)
            {
                let borrowed = bag.transfers.counts[i];
                if bag.returns[i].is_some() || borrowed != 0 && borrowed >= slot.count {
                    return None;
                }
                return Some((slot.item, slot.count - borrowed));
            }
            Some((slot.item, slot.count))
        });
        let displaced = self.practice.iter().flat_map(|bag| {
            SUPPLIES
                .into_iter()
                .zip(&bag.returns)
                .filter_map(|(id, &count)| {
                    count.filter(|&n| n != 0).map(|n| (BASE + i16::from(id), n))
                })
        });
        displaced.chain(carried)
    }

    pub(crate) fn held(&self, item: i16) -> bool {
        self.practice.as_ref().is_some_and(|bag| {
            bag.held != 0 && supply(item).is_some_and(|i| bag.held & (1 << i) != 0)
        })
    }

    pub fn hold_supplies(&mut self, counts: Option<&Counts>) {
        let Some(bag) = self.practice.as_deref_mut() else {
            return;
        };
        bag.held = 0;
        if let Some(counts) = counts {
            for (i, count) in counts.iter().enumerate() {
                if count.is_some() && bag.returns[i].is_some() {
                    bag.held |= 1 << i;
                }
            }
        }
    }

    pub fn edit_supplies(&mut self, hero: Hero, counts: &Counts) -> Result<()> {
        let entries = || {
            SUPPLIES
                .into_iter()
                .zip(counts)
                .enumerate()
                .filter_map(|(i, (id, &count))| {
                    count
                        .filter(|_| allows(hero, id))
                        .map(|n| (i, BASE + i16::from(id), n.min(25)))
                })
        };
        let mut size = self.count;
        for (_, item, count) in entries() {
            size += usize::from(count > 0);
            size -= usize::from(self.index(item).is_some());
        }
        if size > self.slots.len() {
            return Err(
                "The Kurenai bag holds seven types including the hook. Clear a supply stack first."
                    .into(),
            );
        }
        if self.deferred & 0xc0000000 != 0 {
            return Err("Wait for the current item action to finish.".into());
        }
        // Remove before packing so exchanging a full bag remains atomic.
        for (i, item, count) in entries() {
            let original = self.count(item);
            let bag = self.practice.get_or_insert_with(Default::default);
            bag.returns[i].get_or_insert(original.saturating_sub(bag.transfers.counts[i]));
            bag.transfers.counts[i] = 0;
            if count == 0
                && let Some(slot) = self.index(item)
            {
                self.slots.copy_within(slot + 1..self.count, slot);
                self.count -= 1;
                self.slots[self.count] = Slot::default();
                for cursor in [
                    &mut self.selected,
                    &mut self.cursor,
                    &mut self.last_cursor,
                    &mut self.previous,
                ] {
                    if *cursor == slot as i8 {
                        *cursor = 0;
                    } else if *cursor > slot as i8 {
                        *cursor -= 1;
                    }
                }
            }
        }
        for (_, item, count) in entries().filter(|&(_, _, n)| n > 0) {
            if let Some(slot) = self.index(item) {
                self.slots[slot].count = count;
            } else {
                self.slots[self.count] = Slot {
                    item,
                    count,
                    radius: 16,
                };
                self.count += 1;
            }
        }
        Ok(())
    }
}

impl crate::player::Player {
    pub fn restore_supplies(&mut self, hero: Hero, counts: &Counts) -> Result<()> {
        let bag = &mut self.actor.inventory;
        bag.edit_supplies(hero, counts)?;
        // F1 can refill the bag during aim. Cancelling that throw must
        // not add another unit to a stack that has just been replaced.
        let item = self.item.code;
        if self.actor.action == 0x61
            && supply(item).is_some_and(|i| counts[i].is_some() && allows(hero, SUPPLIES[i]))
            && let Some(bag) = &mut bag.practice
        {
            bag.transfers.issued = Some(item);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Rack;

    #[test]
    fn borrowed_rice_is_used_before_ordinary_loot() -> Result<()> {
        let mut bag = Inventory::default();
        assert!(bag.add(10000, 1));
        assert!(bag.add(10008, 2));
        assert!(bag.acquire(10008, 1, true));
        assert!(bag.add(10008, 1));
        assert_eq!(bag.count(10008), 4);
        assert_eq!(bag.remaining_items().collect::<Vec<_>>(), [(10008, 3)]);
        assert!(bag.scatter(10008));
        assert!(bag.practice_source(10008));
        assert_eq!(bag.remaining_items().collect::<Vec<_>>(), [(10008, 3)]);
        assert!(bag.scatter(10008));
        assert!(!bag.practice_source(10008));
        assert_eq!(bag.remaining_items().collect::<Vec<_>>(), [(10008, 2)]);

        // Editing this mixed stack must save only its two ordinary units.
        assert!(bag.acquire(10008, 1, true));
        let mut counts = Counts::default();
        counts[supply(10008).unwrap()] = Some(8);
        bag.edit_supplies(Hero::Rin, &counts)?;
        assert!(bag.acquire(10008, 1, true));
        assert!(bag.add(10008, 1));
        assert_eq!(bag.count(10008), 10);
        let mut rack = Rack::from_save([-1; 100]);
        rack.store_remaining(&mut bag, &mut [])?;
        assert_eq!(rack.get(8), Some(3));
        Ok(())
    }

    #[test]
    fn edited_supplies_preserve_the_hook_specials_and_loot_on_return() -> Result<()> {
        let mut bag = Inventory::default();
        for item in [10000, 10001, 10003, 10063] {
            assert!(bag.add(item, 1));
        }
        bag.selected = 3;
        let mut counts = Counts::default();
        counts[supply(10001).unwrap()] = Some(0);
        counts[supply(10003).unwrap()] = Some(10);
        counts[supply(10016).unwrap()] = Some(20);
        counts[supply(10019).unwrap()] = Some(20);
        bag.edit_supplies(Hero::Rin, &counts)?;
        assert_eq!(bag.active()[bag.selected as usize].item, 10063);
        assert_eq!(bag.count(10016), 20);
        assert_eq!(bag.count(10019), 0);
        bag.hold_supplies(Some(&counts));
        assert!(bag.scatter(10003));
        assert_eq!(bag.count(10003), 10);
        assert!(!bag.has_room(10001));
        bag.hold_supplies(None);
        assert!(bag.scatter(10003));
        assert_eq!(bag.count(10003), 9);
        assert!(bag.add(10003, 3));
        let before = bag.active().to_vec();
        assert!(
            bag.edit_supplies(Hero::Ayame, &[Some(1); SUPPLIES.len()])
                .is_err()
        );
        assert_eq!(before, bag.active());
        let mut rack = Rack::from_save([-1; 100]);
        rack.store_remaining(&mut bag, &mut [])?;
        assert_eq!(
            [0, 1, 3, 16, 19, 63].map(|id| rack.get(id).unwrap()),
            [-1, 1, 4, -1, -1, 1]
        );
        Ok(())
    }
}
