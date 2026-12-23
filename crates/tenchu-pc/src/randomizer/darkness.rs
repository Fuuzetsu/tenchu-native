//! RFD uses the disc's stage numbers and a seven-slot item wheel. Build
//! the optional rules here so the game does not depend on the seed editor.
use super::{Catalog, Enemies, Entry, Group, Plan, Run, Source};
use tenchu_assets::Result;
use tenchu_rfd::{
    EQUIPMENT,
    campaign::{Hero, Mission, stage_name},
    challenge::{Challenge, GUARDS, Patrol},
};

pub(super) const ITEMS: [&str; 60] = {
    let mut items = [""; 60];
    items[0] = "Grappling hook";
    let mut i = 0;
    while i < EQUIPMENT.len() {
        let (id, name) = EQUIPMENT[i];
        items[id] = name;
        i += 1;
    }
    items
};

fn profile(kind: u8) -> String {
    format!("rfd:guard:{kind}")
}

impl Catalog {
    pub fn darkness_bodies(&mut self, library: &crate::visuals::appearance::library::Library) {
        self.actors.retain(|entry| entry.id.starts_with("rfd:"));
        let native = self.actors.len();
        for body in &library.bodies {
            let Some(character) = &body.character else {
                continue;
            };
            let group = Group::of(character.kind);
            if !matches!(group, Group::Guards | Group::Bosses)
                || body.parts.len() != 15
                || !body
                    .parts
                    .iter()
                    .flat_map(|part| &part.geometry)
                    .any(|g| !g.faces.is_empty())
            {
                continue;
            }
            self.actors.push(Entry {
                id: body.id.clone(),
                name: body.name.clone(),
                group,
                player: false,
                enemy: true,
            });
        }
        self.actors[native..].sort_by(|a, b| a.id.cmp(&b.id));
    }

    pub fn darkness() -> Self {
        let source = Source::Darkness;
        let heroes = Hero::ALL.into_iter().map(|hero| Entry {
            id: source.hero_model(hero as i16),
            name: hero.name().into(),
            group: Group::Players,
            player: true,
            enemy: false,
        });
        let guards = GUARDS.iter().map(|&(kind, model, ai)| Entry {
            id: profile(kind),
            name: format!("Model {model} · AI {ai}"),
            group: Group::Guards,
            player: false,
            enemy: true,
        });
        let stages = Hero::Rikimaru
            .story()
            .iter()
            .copied()
            .chain([17, 26, 28])
            .map(|stage| (stage as usize, stage_name(stage).into()))
            .collect();
        Self {
            source,
            actors: heroes.chain(guards).collect(),
            stages,
        }
    }
}

impl Run {
    pub fn darkness_bodies(&self, catalog: &Catalog) -> [Option<String>; 128] {
        let pool = self.document.enemies(catalog);
        std::array::from_fn(|index| {
            if self.document.rules.enemies == Enemies::Original || pool.is_empty() {
                return None;
            }
            let index = if self.document.rules.enemies == Enemies::Uniform {
                0
            } else {
                index
            };
            let entry = pool[self
                .document
                .random(self.round, "enemy", index as u32)
                .index(pool.len())];
            (!entry.id.starts_with("rfd:guard:")).then(|| entry.id.clone())
        })
    }

    pub fn darkness(&self, catalog: &Catalog) -> Result<(Plan, Mission, Challenge)> {
        if catalog.source != Source::Darkness {
            return Err("Open the RFD randomizer first.".into());
        }
        let plan = self.plan(catalog)?;
        let mission = Mission {
            hero: Hero::ALL[plan.character as usize],
            stage: plan.mission as u8,
            layout: (plan.layout - 1) as u8,
            difficulty: plan.difficulty,
        };
        let rules = &self.document.rules;
        let random = |domain, index: usize| self.document.random(self.round, domain, index as u32);
        let enemies = self.document.enemies(catalog);
        let profiles = if rules.enemies == Enemies::Original {
            Vec::new()
        } else {
            GUARDS
                .iter()
                .map(|&(kind, _, _)| kind)
                .filter(|&kind| enemies.iter().any(|entry| entry.id == profile(kind)))
                .collect()
        };
        let pool: Vec<_> = self
            .document
            .items(catalog.source)
            .filter(|&id| catalog.source.consumable(id))
            .collect();
        let replacements: Vec<_> = pool
            .iter()
            .copied()
            .filter(|&id| mission.hero.allows_extra(id))
            .collect();
        let challenge = Challenge {
            seed: plan.seed,
            health: plan.health,
            items: EQUIPMENT.map(|(id, _)| plan.inventory[id]),
            profiles,
            pickups: std::array::from_fn(|i| {
                if rules.pickups {
                    let item = pool[random("pickup", i).index(pool.len())];
                    if mission.hero.allows_extra(item) {
                        item as u8
                    } else {
                        replacements[random("pickup-replacement", i).index(replacements.len())]
                            as u8
                    }
                } else {
                    0
                }
            }),
            patrols: std::array::from_fn(|i| Patrol {
                choice: random(
                    "enemy",
                    if rules.enemies == Enemies::Uniform {
                        0
                    } else {
                        i
                    },
                )
                .next() as u32,
                health_percent: rules.enemy_health.sample(&mut random("enemy-health", i)),
                facing: rules
                    .random_facing
                    .then(|| random("facing", i).index(360) as u16),
            }),
        };
        Ok((plan, mission, challenge))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::randomizer::{Document, Player, Range, Stages};
    use std::collections::BTreeSet;

    #[test]
    fn connected_enemy_pools_preserve_old_seeds_and_roundtrip_mixed_bodies() -> Result<()> {
        use crate::randomizer::sources::Game;
        let mut catalog = Catalog::darkness();
        let mut run = Run::new(Document::for_source(Source::Darkness));
        let original = run.darkness(&catalog)?;
        for id in ["disc:32", "tenchu2-jp:yoriki"] {
            catalog.actors.push(Entry {
                id: id.into(),
                name: id.into(),
                group: Group::Guards,
                player: false,
                enemy: true,
            });
        }
        assert_eq!(run.darkness(&catalog)?, original);
        assert!(run.darkness_bodies(&catalog).iter().all(Option::is_none));
        run.document.sources.enemies = Some([Game::T1, Game::T2].into());
        run.document.rules.enemies = Enemies::Mixed;
        let bodies = run.darkness_bodies(&catalog);
        assert_eq!(bodies.iter().flatten().collect::<BTreeSet<_>>().len(), 2);
        assert_eq!(
            Run::import(&run.export())?.darkness_bodies(&catalog),
            bodies
        );
        assert!(run.darkness(&catalog)?.2.profiles.is_empty());
        run.document.rules.pickups = !run.document.rules.pickups;
        assert_eq!(run.darkness_bodies(&catalog), bodies);
        run.document.rules.enemies = Enemies::Uniform;
        assert!(
            run.darkness_bodies(&catalog)
                .iter()
                .all(|body| body == &bodies[0])
        );
        run.document.rules.enemies = Enemies::Original;
        assert!(run.darkness_bodies(&catalog).iter().all(Option::is_none));
        Ok(())
    }

    #[test]
    fn only_tesshu_rolls_the_bamboo_gun() -> Result<()> {
        let catalog = Catalog::darkness();
        let mut run = Run::new(Document::for_source(catalog.source));
        let r = &mut run.document.rules;
        r.stages = Stages::Chosen;
        r.mission = 3;
        r.player = Player::Chosen;
        r.character = 2;
        r.blocked_stages.clear();
        r.blocked_items = catalog
            .source
            .items()
            .filter(|(id, _)| !matches!(id, 0 | 26))
            .map(|(id, _)| id)
            .collect();
        r.item_types = Range::new(1, 1);
        let (plan, _, challenge) = run.darkness(&catalog)?;
        assert!(plan.inventory[26] > 0);
        assert!(challenge.pickups.iter().all(|&id| id == 26));
        for hero in 0..=1 {
            run.document.rules.character = hero;
            run.document.rules.blocked_items.insert(5);
            assert!(run.darkness(&catalog).is_err());
            run.document.rules.blocked_items.remove(&5);
            let (plan, _, challenge) = run.darkness(&catalog)?;
            assert!(plan.inventory[5] > 0);
            assert_eq!(plan.inventory[26], 0);
            assert!(challenge.pickups.iter().all(|&id| id == 5));
        }
        Ok(())
    }

    #[test]
    fn tour_respects_hero_availability_blacklists_and_single_layouts() -> Result<()> {
        let catalog = Catalog::darkness();
        let mut run = Run::new(Document::for_source(Source::Darkness));
        let r = &mut run.document.rules;
        r.stages = Stages::Tour;
        r.layout = 3;
        r.blocked_stages.clear();
        r.player_pool.blocked.insert(Source::Darkness.hero_model(0));
        r.player_pool.blocked.insert(Source::Darkness.hero_model(1));
        let mut stages = BTreeSet::new();
        for _ in Hero::Tesshu.story() {
            let (_, m, _) = run.darkness(&catalog)?;
            assert_eq!(m.hero, Hero::Tesshu);
            assert!(stages.insert(m.stage));
            assert_eq!(m.layout, 2);
            run = run.next()?;
        }
        assert_eq!(stages, Hero::Tesshu.story().iter().copied().collect());
        let r = &mut run.document.rules;
        r.stages = Stages::Chosen;
        r.mission = 17;
        assert!(run.plan(&catalog).is_err());
        run.document.rules.player_pool.blocked.clear();
        let (_, m, _) = run.darkness(&catalog)?;
        assert_eq!((m.hero, m.stage, m.layout), (Hero::Rikimaru, 17, 0));
        run.document.rules.player = Player::Chosen;
        run.document.rules.character = 1;
        assert!(run.plan(&catalog).is_err());
        Ok(())
    }

    #[test]
    fn sparse_item_ids_seed_roundtrip_and_roll_independence() -> Result<()> {
        let catalog = Catalog::darkness();
        let mut run = Run::new(Document::for_source(Source::Darkness));
        let r = &mut run.document.rules;
        r.blocked_items = catalog
            .source
            .items()
            .filter(|(id, _)| !matches!(id, 0 | 1 | 8 | 9 | 41 | 58 | 59))
            .map(|(id, _)| id)
            .collect();
        r.item_types = Range::new(6, 6);
        r.item_count = Range::new(25, 25);
        r.enemies = Enemies::Uniform;
        r.random_facing = true;
        let (plan, mission, rules) = run.darkness(&catalog)?;
        assert_eq!(rules.items.iter().filter(|&&n| n == 25).count(), 6);
        assert_eq!(plan.inventory[59], 25);
        assert!(rules.pickups.iter().all(|n| matches!(n, 9 | 58 | 59)));
        assert!(
            rules
                .patrols
                .iter()
                .all(|p| p.choice == rules.patrols[0].choice)
        );
        let mut imported = Run::import(&run.export())?;
        assert_eq!(imported.darkness(&catalog)?, (plan, mission, rules.clone()));
        imported.document.rules.pickups = false;
        let other = imported.darkness(&catalog)?.2;
        assert_eq!(other.patrols, rules.patrols);
        assert_eq!(other.items, rules.items);
        assert_eq!(other.pickups, [0; 64]);
        imported.document.rules.item_count.max = 26;
        assert!(imported.plan(&catalog).is_err());
        imported.document.rules.item_count.max = 25;
        imported.document.rules.item_types.max = 7;
        assert!(imported.plan(&catalog).is_err());
        assert!(
            Run::new(Document::for_source(Source::Gaisen))
                .plan(&catalog)
                .is_err()
        );
        Ok(())
    }
}
