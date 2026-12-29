use super::{BASE, Inventory};
use tenchu_assets::Result;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rack {
    #[serde(with = "serde_big_array::BigArray")]
    pub stock: [i16; 100],
}

fn index(item: i16) -> usize {
    if item >= BASE {
        (item - BASE) as usize
    } else {
        item as usize
    }
}

impl Rack {
    pub fn from_save(items: [i8; 100]) -> Self {
        Self {
            stock: items.map(i16::from),
        }
    }

    pub fn save(&self) -> [i8; 100] {
        self.stock.map(|count| count as i8)
    }

    pub fn get(&self, item: i16) -> Option<i16> {
        self.stock.get(index(item)).copied()
    }

    pub fn acquired(&self, item: i16) -> bool {
        self.get(item).is_some_and(|n| n >= 0)
    }

    pub fn add(&mut self, item: i16, count: i16) -> Result<()> {
        let slot = self
            .stock
            .get_mut(index(item))
            .ok_or("Invalid Kurenai rack item")?;
        if *slot == -1 {
            *slot = 0;
        }
        *slot = slot.wrapping_add(count).min(99);
        Ok(())
    }

    /// Returns the amount the rack could not supply.
    pub fn take(&mut self, item: i16, count: i32) -> Result<i32> {
        let slot = self
            .stock
            .get_mut(index(item))
            .ok_or("Invalid Kurenai rack item")?;
        if *slot <= 0 {
            return Ok(count);
        }
        let used = count.min(i32::from(*slot));
        *slot = slot.wrapping_sub(used as i16);
        Ok(count - used)
    }

    pub fn store_remaining(&mut self, inventory: &mut Inventory) -> Result<()> {
        if inventory.equipped == 10081 {
            self.add(inventory.equipped, 1)?;
        }
        if inventory.count == 0 {
            return Err("Empty Kurenai inventory on rack return".into());
        }
        inventory.count -= 1;
        while inventory.count > 0 {
            let slot = inventory.slots[inventory.count];
            if !matches!(slot.item, 10041 | 10051 | 10062)
                && !inventory
                    .practice
                    .as_ref()
                    .is_some_and(|bag| bag.edited(slot.item))
            {
                self.add(slot.item, i16::from(slot.count))?;
            }
            inventory.count -= 1;
        }
        if let Some(bag) = inventory.practice.take() {
            for (id, quantity) in crate::practice::SUPPLIES.into_iter().zip(bag.returns) {
                if let Some(count) = quantity
                    && count > 0
                {
                    self.add(BASE + i16::from(id), i16::from(count))?;
                }
            }
        }
        Ok(())
    }
}
