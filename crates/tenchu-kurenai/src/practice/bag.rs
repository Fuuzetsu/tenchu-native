//! Room and F6 loadouts use the normal Japanese carry limits.
//! The hook takes the sixth stack independently of these seven items.
use crate::save::Loadout;
use tenchu_assets::{
    Result,
    kurenai::{items::BASE, player::Hero, save::ItemMenu},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SupplyBag([u8; 7]);

impl SupplyBag {
    pub fn items(&self) -> &[u8] {
        let used = self
            .0
            .iter()
            .position(|&id| id == 0)
            .unwrap_or(self.0.len());
        &self.0[..used]
    }

    pub fn stacks(&self) -> impl Iterator<Item = (u8, u8)> {
        self.items()
            .chunk_by(|a, b| a == b)
            .map(|s| (s[0], s.len() as u8))
    }

    pub fn can_add(&self, hero: Hero, id: u8) -> bool {
        if id == 0 || !super::allows(hero, id) || self.0.last() != Some(&0) {
            return false;
        }
        let limit = match id {
            36 => 1,
            33 | 39 | 40 | 54 => 2,
            16 | 32 | 38 | 52 | 53 | 56 | 57 | 61 => 3,
            6 | 8 | 15 | 31 | 50 | 59 => 5,
            _ => 15,
        };
        for (item, n) in self.stacks() {
            if id == item {
                return n < limit;
            }
        }
        self.stacks().count() < 5
    }

    pub fn add(&mut self, hero: Hero, id: u8) -> Result<()> {
        if !self.can_add(hero, id) {
            return Err(format!("Cannot pack item {id} for {hero:?}."));
        }
        let at = self.0.iter().position(|&n| n == 0 || n == id).unwrap();
        self.0[at..].rotate_right(1);
        self.0[at] = id;
        Ok(())
    }

    pub fn remove(&mut self, id: u8) {
        if let Some(i) = self.items().iter().position(|&n| n == id) {
            self.0.copy_within(i + 1.., i);
            self.0[6] = 0;
        }
    }

    pub fn pack(self, loadout: &mut Loadout, menu: &ItemMenu) -> Result<()> {
        for (id, count) in self.stacks() {
            let item = BASE + i16::from(id);
            let stock = loadout.rack.get(item).unwrap_or(0).max(0);
            if stock < i16::from(count) {
                loadout.rack.add(item, i16::from(count) - stock)?;
            }
            for _ in 0..count {
                loadout.take(menu, item).map_err(|e| {
                    format!("Cannot equip {:?} with item {id} ({e:?})", loadout.hero)
                })?;
            }
        }
        Ok(())
    }
}
