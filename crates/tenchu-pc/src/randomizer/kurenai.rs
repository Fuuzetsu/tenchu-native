//! Japanese Kurenai has its own hero, patrol and inventory IDs. Keep the
//! generic seed format's existing binary rules intact by using the player
//! exclusion list for selectable costumes as well as protagonists.
use super::{Document, Player, Range, Rules, Run, Source};
use tenchu_assets::Result;

pub(super) const ITEMS: [&str; 62] = {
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

pub(crate) fn allows(hero: i16, item: usize) -> bool {
    use tenchu_assets::kurenai::player::Hero;
    let hero = match hero {
        0 => Hero::Rin,
        1 => Hero::Ayame,
        _ => return false,
    };
    u8::try_from(item).is_ok_and(|id| tenchu_kurenai::practice::allows(hero, id))
}

pub(crate) fn costume(id: u8) -> String {
    format!("kurenai:costume:{id}")
}

pub(crate) const OUTFITS: [&str; 4] = [
    "Original",
    "Costume 2",
    "Costume 3 (Ayame)",
    "Costume 4 (Ayame)",
];

impl Rules {
    pub(super) fn kurenai_defaults(&mut self) {
        self.mission = 0;
        self.blocked_stages.clear();
        self.language = super::Language::Japanese;
        self.item_types = Range::new(3, 5);
        self.player_movement = false;
        self.model_moveset = false;
        self.no_idle_taunts = false;
    }

    pub(super) fn costumes(&self, hero: i16) -> impl Iterator<Item = u8> + '_ {
        (0..if hero == 0 { 2 } else { 4 })
            .filter(|&id| !self.player_pool.blocked.contains(&costume(id)))
    }
}

impl Document {
    pub(super) fn validate_kurenai(&self) -> Result<()> {
        let r = &self.rules;
        if !self.sources.original()
            || r.player == Player::Models
            || r.language != super::Language::Japanese
            || r.model_moveset
            || r.player_movement
            || r.no_idle_taunts
            || r.replace_civilians
            || !r.protect_story
            || !r.keep_grapple
            || r.infinite_items
            || r.keep_active
            || r.sight != Range::new(100, 100)
        {
            return Err(
                "Use Kurenai's native heroes, items, guard settings and protected story roles."
                    .into(),
            );
        }
        if !r
            .heroes(Source::Kurenai, 0)
            .any(|hero| r.player != Player::Chosen || r.character == hero)
        {
            return Err("Allow a protagonist and at least one of their costumes.".into());
        }
        Ok(())
    }
}

impl Run {
    pub(crate) fn kurenai_costume(&self, hero: i16) -> u8 {
        let pool: Vec<_> = self.document.rules.costumes(hero).collect();
        // The partner is fixed even when the roll allows only one lead.
        if pool.is_empty() {
            return 0;
        }
        pool[self
            .document
            .random(self.round, "costume", 0)
            .index(pool.len())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::randomizer::{Catalog, Enemies, Entry, Group, Stages};
    use std::collections::BTreeSet;

    #[test]
    fn kurenai_tour_respects_costumes_and_gives_each_hero_compatible_items() -> Result<()> {
        let catalog = Catalog {
            source: Source::Kurenai,
            actors: (0..4)
                .map(|id| Entry {
                    id: costume(id),
                    name: OUTFITS[id as usize].into(),
                    group: Group::Players,
                    enemy: false,
                    player: false,
                })
                .collect(),
            stages: (0..18).map(|ep| (ep, ep.to_string())).collect(),
        };
        let mut run = Run::new(Document::for_source(Source::Kurenai));
        run.document.seed = "Kurenai – 紅".into();
        let rules = &mut run.document.rules;
        rules.stages = Stages::Tour;
        rules.enemies = Enemies::Original;
        rules.blocked_stages = [4, 9].into();
        rules.player_pool.blocked = [costume(0), costume(1), costume(3)].into();
        rules.item_types = Range::new(1, 1);
        rules.item_count = Range::new(7, 7);
        rules.blocked_items = Source::Kurenai
            .items()
            .map(|(id, _)| id)
            .filter(|id| !matches!(id, 0 | 16 | 19))
            .collect();
        let mut seen = BTreeSet::new();
        for _ in 0..16 {
            let plan = run.plan(&catalog)?;
            assert_eq!(plan, Run::import(&run.export())?.plan(&catalog)?);
            assert!(seen.insert(plan.mission));
            assert_eq!(
                (plan.character, run.kurenai_costume(plan.character)),
                (1, 2)
            );
            assert_eq!((plan.inventory[16], plan.inventory[19]), (0, 7));
            let mut rin = run.clone();
            rin.document.rules.player = Player::Chosen;
            rin.document.rules.character = 0;
            assert!(rin.plan(&catalog).is_err());
            rin.document.rules.player_pool.blocked.remove(&costume(1));
            let other = rin.plan(&catalog)?;
            assert_eq!((other.inventory[16], other.inventory[19]), (7, 0));
            assert_eq!(
                (other.mission, other.layout, other.seed),
                (plan.mission, plan.layout, plan.seed)
            );
            run = run.next()?;
        }
        assert!(!seen.contains(&4) && !seen.contains(&9));
        run.document.rules.protect_story = false;
        assert!(run.plan(&catalog).is_err());
        Ok(())
    }
}
