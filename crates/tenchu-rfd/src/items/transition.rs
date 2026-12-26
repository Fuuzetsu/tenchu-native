//! Equipment carried between areas of one optional mission.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Carried {
    slots: Vec<Slot>,
    selected: Option<i16>,
    equipped: i32,
    quick: i32,
}

impl Carried {
    pub fn read(ram: &Memory<'_>, actor: u32) -> Result<Self> {
        let bag = read_bag(ram, actor + BAG)?;
        Ok(Self {
            slots: bag
                .held()
                .iter()
                .copied()
                .filter(|s| s.count != 0)
                .collect(),
            selected: bag.held().get(bag.selected as usize).map(|s| s.item),
            equipped: bag.equipped,
            quick: bag.quick_item,
        })
    }

    /// Return a changed equipped item so the native attachment/motion handler
    /// can restore it too. Transient wheel and pickup state belongs to the new area.
    pub fn restore(&self, ram: &mut Memory<'_>, actor: u32) -> Result<Option<i32>> {
        if self.slots.len() > CAPACITY {
            return Err("Carried native loadout exceeds the item wheel".into());
        }
        let mut bag = read_bag(ram, actor + BAG)?;
        let changed = (bag.equipped != self.equipped).then_some(self.equipped);
        bag.clear();
        bag.size = self.slots.len() as u8;
        bag.slots.fill(Slot::zeroed());
        bag.slots[..self.slots.len()].copy_from_slice(&self.slots);
        bag.selected = self
            .selected
            .and_then(|id| bag.find(id))
            .map_or(-1, |i| i as i8);
        bag.cursor = bag.selected.max(0);
        bag.last_cursor = bag.cursor;
        bag.previous = 127;
        bag.deferred = 0;
        bag.equipped = self.equipped;
        bag.quick_item = self.quick;
        ram.write(actor + BAG, bytes_of(&bag))?;
        Ok(changed)
    }
}
