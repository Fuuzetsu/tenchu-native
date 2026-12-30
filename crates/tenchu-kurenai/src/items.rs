//! Carried items, distinct from the six-slot selection and home rack.
use crate::mission::GameMode;
use tenchu_assets::{
    Result,
    kurenai::items::{BASE, Items, Loadout, Stack},
};

mod manager;
pub use manager::{Anchor, Bee, Item, ItemModel, Manager, Rope, Swarm};
pub(crate) use manager::{sight_hit, sight_target};
pub mod physics;
mod practice;
pub(crate) use practice::Transfers;
mod rack;
pub use rack::Rack;

/// English inventory labels by offset from BASE in the Japanese release.
pub const NAMES: [&str; 62] = {
    let mut names = [""; 62];
    names[0] = "Grappling hook";
    names[1] = "Healing potion";
    names[2] = "Strength potion";
    names[3] = "Shuriken";
    names[4] = "Caltrops";
    names[5] = "Bomb";
    names[6] = "Blowgun";
    names[8] = "Colored rice";
    names[9] = "Poison rice";
    names[10] = "Bell";
    names[12] = "Beehive (Rin)";
    names[15] = "Claymore (Rin)";
    names[16] = "Flash bomb (Rin)";
    names[17] = "Spinning firecracker (Ayame)";
    names[18] = "Mine (Ayame)";
    names[19] = "Smoke bomb (Ayame)";
    names[20] = "Antidote";
    names[31] = "Sticky bomb";
    names[32] = "Disguise scroll";
    names[33] = "Invisibility scroll";
    names[36] = "Resurrection";
    names[38] = "Mechanical mouse";
    names[39] = "Incense";
    names[40] = "Fire scroll";
    names[50] = "Spread shuriken";
    names[52] = "Last stand potion";
    names[53] = "Fireworks";
    names[54] = "Cannon (Rin)";
    names[56] = "Rope snare (Rin)";
    names[57] = "Bamboo gun (Rin)";
    names[59] = "Bone (Ayame)";
    names[61] = "Fire arrow (Ayame)";
    names
};

pub(crate) const ROUTE_ITEM: i16 = 0x277e;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Slot {
    pub item: i16,
    pub count: u8,
    pub radius: u8,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Inventory {
    practice: Option<Box<practice::PracticeBag>>,
    count: usize,
    pub selected: i8,
    pub cursor: i8,
    pub last_cursor: i8,
    pub previous: i8,
    pub deferred: u32,
    pub selected_quick: i16,
    pub quick: [i32; 2],
    pub equipped: i16,
    pub slots: [Slot; 7],
    pub full_message_time: i16,
    pub full_message_hidden: i16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Acquired {
    pub item: i16,
    pub delay: u8,
    pub blinks: i8,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Selection {
    pub chosen: Loadout,
    pub current_costume: u8,
    pub acquired: Vec<Acquired>,
}

impl Selection {
    pub fn mark_acquired(&mut self, item: i16) {
        if self.acquired.len() >= 7 {
            return;
        }
        let entry = Acquired {
            item,
            delay: 2,
            blinks: 10,
        };
        if let Some(slot) = self.acquired.iter_mut().find(|s| s.item == item) {
            *slot = entry;
        } else {
            self.acquired.push(entry);
        }
    }

    pub fn costume(&self, mode: GameMode, saved: u8, current: u8) -> u8 {
        if matches!(mode, GameMode::Story | GameMode::AllMissions)
            && self
                .chosen
                .iter()
                .take_while(|s| s.item != 0)
                .any(|s| matches!(s.item, 10034 | 10035))
        {
            return 2;
        }
        match saved {
            0 | 1 => saved,
            2 | 3 => saved + 1,
            _ => current,
        }
    }

    pub fn initialize(&mut self, mode: GameMode, items: &Items, carry: &mut Inventory) {
        match mode {
            GameMode::Direct | GameMode::Tutorial => {
                self.chosen[0] = Stack {
                    item: BASE,
                    count: 1,
                };
                self.chosen[1].item = 0;
            }
            GameMode::Survival => self.chosen = items.survival_start,
            GameMode::BossPractice => self.chosen = items.boss_practice,
            _ => (),
        }
        carry.initialize(&self.chosen, true);
        self.acquired.clear();
    }
}

impl Inventory {
    pub fn active(&self) -> &[Slot] {
        &self.slots[..self.count]
    }
    pub fn preset(&mut self, loadout: &Loadout) {
        self.initialize(loadout, false);
    }

    fn initialize(&mut self, loadout: &Loadout, skip_armor: bool) {
        self.practice = None;
        let mut armor = false;
        let mut slot = 0;
        self.count = 0;
        for entry in loadout.iter().take_while(|s| s.item != 0) {
            self.count += 1;
            if skip_armor && matches!(entry.item, 10034 | 10035) {
                armor = true;
            } else {
                self.slots[slot] = Slot {
                    item: entry.item,
                    count: entry.count,
                    radius: 16,
                };
                slot += 1;
            }
        }
        // Two armor codes still subtract only one slot.
        self.count -= usize::from(armor);
        self.selected = 0;
        self.cursor = 0;
        self.last_cursor = 0;
        self.deferred = 0;
        self.full_message_time = 0;
        self.selected_quick = -1;
        self.quick = [10000, 10001];
    }

    fn index(&self, item: i16) -> Option<usize> {
        self.active().iter().position(|s| s.item == item)
    }

    pub fn count(&self, item: i16) -> u8 {
        self.index(item).map_or(0, |i| self.slots[i].count)
    }

    pub fn has_room(&self, item: i16) -> bool {
        if self.held(item) {
            return false;
        }
        let weapon = matches!(item, 10086 | 10087);
        if weapon && self.equipped == item {
            return false;
        }
        if let Some(index) = self.index(item) {
            !weapon && self.slots[index].count < 25
        } else {
            self.count < self.slots.len()
        }
    }

    pub fn add(&mut self, item: i16, count: u8) -> bool {
        self.acquire(item, count, false)
    }

    pub(crate) fn acquire(&mut self, item: i16, count: u8, temporary: bool) -> bool {
        if self.held(item) {
            return false;
        }
        let collected;
        let count = if item == 10085 { 3 } else { count };
        if let Some(index) = self.index(item) {
            let slot = &mut self.slots[index];
            if slot.count >= 25 {
                return false;
            }
            let before = slot.count;
            slot.count = slot.count.wrapping_add(count).min(25);
            collected = slot.count.saturating_sub(before);
        } else {
            if self.count >= self.slots.len() {
                return false;
            }
            self.slots[self.count] = Slot {
                item,
                count,
                radius: 16,
            };
            self.count += 1;
            collected = count;
        }
        if temporary && collected != 0 {
            self.practice.get_or_insert_with(Default::default);
        }
        if let Some(bag) = &mut self.practice {
            bag.collect(item, collected, temporary);
        }
        true
    }

    fn decrement(&mut self, index: usize) -> bool {
        let held = self.held(self.slots[index].item);
        let slot = &mut self.slots[index];
        if let Some(bag) = &mut self.practice {
            bag.spend(slot.item, held);
        }
        if held {
            return false;
        }
        slot.count = slot.count.wrapping_sub(1);
        if slot.count != 0 {
            return false;
        }
        self.slots.copy_within(index + 1..self.count, index);
        self.count -= 1;
        true
    }

    pub fn scatter(&mut self, item: i16) -> bool {
        let Some(i) = self.index(item) else {
            return false;
        };
        let selected = self.selected as usize;
        if self.decrement(i) && selected >= self.count && selected < self.slots.len() {
            if selected > 0 && self.slots[selected - 1].item == self.slots[selected].item {
                self.previous = -128;
                self.selected -= 1;
                self.last_cursor = self.selected;
            } else {
                self.previous = self.selected;
                self.selected = -1;
            }
        }
        true
    }

    pub fn cancel(&mut self, items: &Items, item: i16) -> Result<()> {
        if self
            .practice
            .as_mut()
            .is_some_and(|bag| bag.cancel_free_use(item))
        {
            return Ok(());
        }
        if let Some(i) = self.index(item) {
            if !reusable(items, item)? {
                self.slots[i].count = self.slots[i].count.wrapping_add(1);
            } else {
                return Ok(());
            }
        } else {
            let i = self.previous as usize;
            if i > self.count || self.count >= 7 {
                return Err("Invalid Kurenai item restore slot".into());
            }
            self.slots.copy_within(i..self.count, i + 1);
            self.count += 1;
            self.slots[i] = Slot {
                item,
                count: 1,
                radius: 16,
            };
            self.last_cursor = self.previous;
            self.selected = self.previous;
            self.previous = -128;
        }
        if let Some(bag) = &mut self.practice {
            bag.cancel(item);
        }
        Ok(())
    }

    pub fn enemy_use(&mut self, items: &Items, item: i16) -> Result<bool> {
        let Some(index) = self.index(item) else {
            // EnemyUseGameItem has no end test on a nonempty list.
            if self.count != 0 && !self.slots[self.count..].iter().any(|s| s.item == item) {
                return Err(format!(
                    "Kurenai enemy search ran beyond inventory for {item}"
                ));
            }
            return Ok(false);
        };
        if !reusable(items, item)? && self.decrement(index) {
            self.previous = self.selected;
            self.selected = -1;
        }
        Ok(true)
    }

    /// The stage callback receives an index relative to item 10000.
    pub fn player_use(
        &mut self,
        items: &Items,
        state: u64,
        stage_action: impl FnOnce(i16) -> i32,
    ) -> Result<Option<i16>> {
        let index = self.selected as usize;
        let Some(slot) = self.active().get(index) else {
            return Ok(None);
        };
        let item = slot.item;
        let flags = items
            .get(item)
            .ok_or("Unavailable Kurenai item definition")?
            .flags;
        if state & 0x100 != 0 || !movement_allowed(state, flags) || self.deferred & 0xc0000000 != 0
        {
            return Ok(None);
        }
        let code = item - BASE;
        match stage_action(code) {
            1 => {
                self.deferred |= 0x40000000 | code as i8 as u32;
                return Ok(None);
            }
            0 => return Ok(None),
            -1 if flags & 0x100 != 0 => return Ok(None),
            -1 if flags & 0x80 != 0 => {
                let old = self.equipped;
                let remove = !reusable(items, old)?;
                self.slots[index].item = old;
                self.equipped = item;
                if remove {
                    self.scatter(old);
                }
                return Ok(Some(item));
            }
            _ => (),
        }
        if flags & 1 == 0 && self.decrement(index) {
            if i32::from(self.cursor) >= self.count as i32 {
                self.cursor = 0;
            }
            self.previous = self.selected;
            self.selected = -1;
        }
        Ok(Some(item))
    }
}

fn reusable(items: &Items, item: i16) -> Result<bool> {
    Ok(items
        .get(item)
        .ok_or("Unavailable Kurenai item definition")?
        .flags
        & 1
        != 0)
}

fn movement_allowed(state: u64, flags: u16) -> bool {
    for (mask, required) in [
        (8, 4),
        (0x40000, 8),
        (0x80000000, 0x20),
        (0x20000000, 0x200),
    ] {
        if state & mask != 0 {
            return flags & required != 0;
        }
    }
    state & 0x80000 == 0 || flags & 0x10 == 0
}

impl crate::mission::Mission {
    pub fn equip_loadout(
        &mut self,
        items: &Items,
        actor: &mut crate::character::Character,
        costume: u8,
    ) {
        self.selection.current_costume = costume;
        self.selection
            .initialize(self.mode, items, &mut actor.inventory);
        for (code, mask) in [(0x2743, 0x40), (0x2760, 0x100)] {
            if actor.inventory.count(code) > 0 {
                actor.status |= mask;
                self.score.no_items = false;
            }
        }
        if costume == 2 {
            actor.status |= 1;
            self.score.no_items = false;
        }
    }
}

#[cfg(test)]
mod tests;
