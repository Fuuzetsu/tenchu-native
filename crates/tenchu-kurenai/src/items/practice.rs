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

    pub(super) fn collect(&mut self, item: i16, count: u8) {
        if let Some(i) = supply(item)
            && let Some(n) = &mut self.returns[i]
        {
            *n = n.saturating_add(count).min(99);
        }
    }
}

impl Inventory {
    /// Return the original supplies and subsequent pickups for the Story
    /// rack or Survival score. Slot zero is the grappling hook.
    pub(crate) fn remaining_items(&self) -> impl DoubleEndedIterator<Item = (i16, u8)> + '_ {
        let carried = self
            .active()
            .iter()
            .skip(1)
            .filter(|slot| {
                !self
                    .practice
                    .as_ref()
                    .is_some_and(|bag| bag.edited(slot.item))
            })
            .map(|slot| (slot.item, slot.count));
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
            bag.returns[i].get_or_insert(original);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Rack;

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
