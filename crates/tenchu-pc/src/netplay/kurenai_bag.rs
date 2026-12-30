//! Both room peers can plan a loadout before a disc is opened. The
//! campaign applies every choice again through the JP item menu.
use super::{Configuration, GAISEN_INVENTORY};
use tenchu_assets::{Result, kurenai::player::Hero};
use tenchu_kurenai::practice;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KurenaiEquipment {
    /// Indexed by hero so swapping the lead keeps exclusive items legal.
    pub bags: [KurenaiBag; 2],
    pub outfits: [u8; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KurenaiBag([u8; 7]);

impl KurenaiBag {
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
        if id == 0 || !practice::allows(hero, id) || self.0.last() != Some(&0) {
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
}

// The original room layout stored counts by player in two ten-byte
// halves. Offset zero (the fixed hook) was always zero. Use it to mark
// explicit item IDs. Slot 9 in each half still selects the hero outfit.
const PACKED: u8 = 0x80;

impl Configuration {
    pub(crate) fn kurenai_equipment(&self) -> Result<KurenaiEquipment> {
        let mut equipment = KurenaiEquipment::default();
        if self.inventory == GAISEN_INVENTORY {
            return Ok(equipment);
        }
        let packed = self.inventory[0] == PACKED;
        let first = if packed {
            Hero::Rin
        } else {
            self.kurenai_request()?.hero
        };
        for (i, hero) in [first, first.other()].into_iter().enumerate() {
            let slot = &self.inventory[i * 10..][..10];
            equipment.outfits[i] = slot[9];
            let bag = &mut equipment.bags[hero as usize];
            if packed {
                if slot[0] != PACKED || slot[8] != 0 {
                    return Err("Invalid Kurenai starting bag.".into());
                }
                for &id in &slot[1..8] {
                    if id != 0 {
                        bag.add(hero, id)?;
                    }
                }
                if bag.0 != slot[1..8] {
                    return Err("Invalid Kurenai starting stacks.".into());
                }
            } else {
                for (id, &count) in slot[..9].iter().enumerate() {
                    let max = match id {
                        1 => 2,
                        3 | 4 | 8 => 5,
                        _ => 0,
                    };
                    if count > max {
                        return Err("Unavailable Kurenai starting item or quantity.".into());
                    }
                    for _ in 0..count {
                        bag.add(hero, id as u8)?;
                    }
                }
            }
        }
        if !matches!(equipment.outfits, [0..=2, 0..=4]) {
            return Err("Invalid Kurenai outfit for this hero.".into());
        }
        if self.randomizer.is_some() && equipment != KurenaiEquipment::default() {
            return Err("Kurenai randomizer rooms use the roll’s outfits and supplies.".into());
        }
        Ok(equipment)
    }

    pub(crate) fn set_kurenai_equipment(&mut self, equipment: KurenaiEquipment) {
        self.inventory.fill(0);
        let packed = equipment.bags.iter().any(|bag| !bag.items().is_empty());
        for (i, slot) in self.inventory.chunks_exact_mut(10).enumerate() {
            if packed {
                slot[0] = PACKED;
                slot[1..8].copy_from_slice(&equipment.bags[i].0);
            }
            slot[9] = equipment.outfits[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Title, decode, encode};
    use super::*;

    #[test]
    fn kurenai_switch_lead_and_restore_bags() -> Result<()> {
        let mut c = Configuration {
            players: 2,
            ..Default::default()
        };
        c.options.character = 2;
        c.inventory.fill(0);
        c.inventory[3] = 2;
        c.inventory[14] = 1;
        let mut gear = c.kurenai_equipment()?;
        assert_eq!(gear.bags[1].items(), &[3, 3]);
        assert_eq!(gear.bags[0].items(), &[4]);
        for id in [54, 1, 32, 16, 1, 54] {
            gear.bags[0].add(Hero::Rin, id)?;
        }
        gear.bags[1].add(Hero::Ayame, 61)?;
        assert!(!gear.bags[0].can_add(Hero::Rin, 1));
        gear.bags[0].remove(1);
        assert!(!gear.bags[0].can_add(Hero::Rin, 5));
        assert!(!gear.bags[0].can_add(Hero::Rin, 54));
        gear.bags[0].remove(1);
        gear.bags[0].add(Hero::Rin, 5)?;
        c.set_kurenai_equipment(gear);
        c.options.character = 1;
        let copy = decode::<Configuration>(&encode(&c)?)?;
        Title::Kurenai.validate(&copy)?;
        assert_eq!(copy.kurenai_equipment()?, gear);
        assert_eq!(gear.bags[0].items(), &[4, 54, 54, 32, 16, 5]);
        for (at, id) in [
            (1, 0),
            (1, 61),
            (1, 255),
            (1, 54),
            (8, 1),
            (10, 0),
            (11, 56),
            (11, 0),
        ] {
            let mut bad = copy.clone();
            bad.inventory[at] = id;
            assert!(Title::Kurenai.validate(&bad).is_err(), "{at} {id}");
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_network_supply_limits() -> Result<()> {
        use tenchu_assets::kurenai::items::BASE;
        use tenchu_kurenai::{Assets, save::Save};
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let menu = assets.save_tables()?.item_menu;
        for hero in [Hero::Rin, Hero::Ayame] {
            for id in practice::SUPPLIES {
                let mut bag = KurenaiBag::default();
                let mut loadout = Save::default().loadout(hero);
                let item = BASE + i16::from(id);
                loadout.rack.add(item, 8)?;
                for n in 0..8 {
                    let actual = bag.add(hero, id).is_ok();
                    let game = loadout.take(&menu, item).is_ok();
                    assert_eq!(actual, game, "{hero:?} supply {id}, count {}", n + 1);
                }
            }
        }
        Ok(())
    }
}
