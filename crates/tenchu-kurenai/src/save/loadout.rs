use super::Save;
use crate::{
    Assets,
    items::{Rack, Selection},
    mission::{GameMode, Mission},
    player::unlocked_abilities,
    world::World,
};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        items::{BASE, Stack},
        player::Hero,
        save::ItemMenu,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarryError {
    Capacity,
    ItemLimit,
    NoSlot,
    Unavailable,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct PartnerItems {
    pub rack: Rack,
    chosen: tenchu_assets::kurenai::items::Loadout,
}

/// The rack is a working copy. Backing out of this menu or failing the
/// mission discards the withdrawals. Results store the remaining items.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Loadout {
    pub hero: Hero,
    pub rack: Rack,
    pub chosen: tenchu_assets::kurenai::items::Loadout,
    pub(crate) partner: Option<Box<PartnerItems>>,
    pub remaining: i16,
    pub unlimited: bool,
    /// Active type per hero for offline quick launches. Slot 2 is armor.
    pub practice_costumes: [Option<u8>; 2],
}

impl Save {
    pub fn loadout(&self, hero: Hero) -> Loadout {
        let mut chosen = [Stack::default(); 6];
        chosen[0] = Stack {
            item: BASE,
            count: 1,
        };
        Loadout {
            hero,
            rack: Rack::from_save(self.game.characters[hero as usize].stock),
            chosen,
            partner: None,
            remaining: 7,
            unlimited: false,
            practice_costumes: [None; 2],
        }
    }
}

impl Loadout {
    pub fn practice_bag(&self, hero: Hero) -> crate::practice::SupplyBag {
        let mut bag = crate::practice::SupplyBag::default();
        let chosen = if self.hero == hero {
            &self.chosen
        } else if let Some(partner) = &self.partner {
            &partner.chosen
        } else {
            return bag;
        };
        for stack in &chosen[1..] {
            let Some(id) = stack
                .item
                .checked_sub(BASE)
                .and_then(|n| u8::try_from(n).ok())
            else {
                continue;
            };
            for _ in 0..stack.count {
                if bag.add(hero, id).is_err() {
                    break;
                }
            }
        }
        bag
    }

    pub fn add_partner(&mut self, other: &Self) {
        debug_assert_eq!(other.hero, self.hero.other());
        self.partner = Some(Box::new(PartnerItems {
            rack: other.rack.clone(),
            chosen: other.chosen,
        }));
    }

    pub fn costume(&self, mode: GameMode, save: &Save) -> u8 {
        self.active_costume(mode, save, self.hero, self.chosen)
    }

    fn active_costume(
        &self,
        mode: GameMode,
        save: &Save,
        hero: Hero,
        chosen: tenchu_assets::kurenai::items::Loadout,
    ) -> u8 {
        if let Some(active) = self.practice_costumes[hero as usize] {
            return active;
        }
        let saved = save.game.characters[hero as usize].selected_costume;
        Selection {
            chosen,
            ..Default::default()
        }
        .costume(mode, saved as u8, 0)
    }

    pub fn load_world(
        &self,
        assets: &Assets<impl ReadAt>,
        pattern: u8,
        mut mission: Mission,
        save: &Save,
    ) -> Result<World> {
        save.apply(&mut mission);
        for (id, choice) in self.practice_costumes.into_iter().enumerate() {
            if let Some(active) = choice {
                // Supporting cast models use the gallery index, without armor.
                mission.costumes[id] = match active {
                    0 | 1 => active,
                    2 => 0,
                    3 | 4 if id == Hero::Ayame as usize => active - 1,
                    _ => return Err("Invalid Kurenai practice costume".into()),
                };
            }
        }
        mission.selection.chosen = self.chosen;
        let costume = self.costume(mission.mode, save);
        let mut world = World::load_with_cast(
            assets,
            self.hero,
            pattern,
            mission,
            costume,
            &self.rack,
            self.practice_costumes.map(|choice| choice.is_some()),
        )?;
        let c = &save.game.characters[self.hero as usize];
        world.player.actor.abilities = unlocked_abilities(self.hero, c.unlocks);
        Ok(world)
    }

    pub fn enable_partner(
        &self,
        assets: &Assets<impl ReadAt>,
        world: &mut World,
        save: &Save,
    ) -> Result<()> {
        let hero = self.hero.other();
        let chosen = self
            .partner
            .as_ref()
            .map_or_else(|| save.loadout(hero).chosen, |p| p.chosen);
        let costume = self.active_costume(world.mission.mode, save, hero, chosen);
        world.enable_coop_with_items(assets, costume, chosen)?;
        let partner = world.partner.as_deref_mut().unwrap();
        partner.player.actor.abilities =
            unlocked_abilities(hero, save.game.characters[hero as usize].unlocks);
        Ok(())
    }

    /// Item codes include the 10000 base used by carried items.
    pub fn take(&mut self, menu: &ItemMenu, item: i16) -> std::result::Result<(), CarryError> {
        let hero = self.hero as usize;
        let id = item
            .checked_sub(BASE)
            .and_then(|n| u8::try_from(n).ok())
            .ok_or(CarryError::Unavailable)?;
        if id == 0
            || !menu.cells[hero]
                .iter()
                .zip(menu.status[hero])
                .any(|(&cell, status)| cell == id && status == 1)
        {
            return Err(CarryError::Unavailable);
        }
        if self.remaining <= 0 {
            return Err(CarryError::Capacity);
        }
        let stack = self.chosen[1..]
            .iter_mut()
            .find(|s| s.item == item || s.item == 0)
            .ok_or(CarryError::NoSlot)?;
        if stack.count >= menu.limits[id as usize][self.unlimited as usize] {
            return Err(CarryError::ItemLimit);
        }
        if self.rack.take(item, 1) != Ok(0) {
            return Err(CarryError::Unavailable);
        }
        stack.item = item;
        stack.count += 1;
        if !self.unlimited {
            self.remaining -= 1;
        }
        Ok(())
    }

    pub fn put_back(&mut self, item: i16) -> bool {
        if item <= BASE || (self.remaining >= 7 && !self.unlimited) {
            return false;
        }
        let Some(slot) = self
            .chosen
            .iter()
            .position(|s| s.item == item && s.count > 0)
        else {
            return false;
        };
        if self.rack.add(item, 1).is_err() {
            return false;
        }
        if !self.unlimited {
            self.remaining += 1;
        }
        self.chosen[slot].count -= 1;
        if self.chosen[slot].count == 0 {
            self.chosen.copy_within(slot + 1.., slot);
            self.chosen[5] = Stack::default();
        }
        true
    }
}
