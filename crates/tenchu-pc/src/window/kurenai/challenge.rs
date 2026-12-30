//! Each seeded attempt enters the regular All Missions process with a fresh
//! in-memory card. A retry also resets the audio state and game seed.
use super::{Arc, Campaign, Result, Storage};
use crate::randomizer::{
    Catalog, Enemies, Entry, Group, Plan, Run, Source,
    kurenai::{OUTFITS, allows, costume},
};
use sha2::{Digest, Sha256};
use tenchu_assets::kurenai::items::{BASE, Stack};
use tenchu_assets::kurenai::player::Hero;
use tenchu_kurenai::{
    menu::Request,
    menu::stage_label,
    mission::GameMode,
    world::{
        World,
        challenge::{GUARDS, Patrol},
    },
};

pub(super) fn profile(id: u8) -> String {
    format!("kurenai:guard:{id}")
}

impl Campaign {
    pub(in crate::window::kurenai) fn randomizer_catalog(&self) -> Result<Catalog> {
        let assets = &self.assets;
        let source = Source::Kurenai;
        let mut actors: Vec<_> = source
            .heroes()
            .iter()
            .enumerate()
            .map(|(hero, name)| Entry {
                id: source.hero_model(hero as i16),
                name: (*name).into(),
                group: Group::Players,
                player: true,
                enemy: false,
            })
            .collect();
        for (i, name) in OUTFITS.into_iter().enumerate() {
            actors.push(Entry {
                id: costume(i as u8),
                name: name.into(),
                group: Group::Players,
                player: false,
                enemy: false,
            });
        }
        for id in GUARDS {
            let d = assets.character(u16::from(id))?;
            actors.push(Entry {
                id: profile(id),
                name: format!(
                    "Guard {id} · model {} · weapon {} · {} HP",
                    d.model, d.weapon, d.life
                ),
                group: Group::Guards,
                player: false,
                enemy: true,
            });
        }
        let stages = (0..18)
            .map(|ep| (usize::from(ep), stage_label(ep)))
            .collect();
        Ok(Catalog {
            source,
            actors,
            stages,
        })
    }

    fn challenge_loadout(
        &mut self,
        hero: Hero,
        costume: u8,
        supplies: &[u8],
    ) -> Result<super::Loadout> {
        self.save.game.characters[hero as usize].selected_costume = i32::from(costume);
        let mut loadout = self.save.loadout(hero);
        // Slot zero holds the permanent hook. The game's extra slot remains
        // available for ordinary pickups, just as after item selection.
        let mut slots = loadout.chosen[1..].iter_mut();
        for (id, &count) in supplies.iter().enumerate().skip(1) {
            if count != 0 {
                let slot = slots.next().ok_or("Too many Kurenai challenge items.")?;
                *slot = Stack {
                    item: BASE + id as i16,
                    count,
                };
            }
        }
        Ok(loadout)
    }

    pub(in crate::window::kurenai) fn for_challenge(&self, seed: Challenge) -> Result<Self> {
        self.challenge_with_players(seed, self.coop)
    }

    pub(in crate::window::kurenai) fn challenge_with_players(
        &self,
        seed: Challenge,
        coop: bool,
    ) -> Result<Self> {
        let mut game = Self::with_disc(Arc::clone(&self.assets), Storage::volatile(), None, coop)?;
        let request = seed.request;
        let mut loadout =
            game.challenge_loadout(request.hero, seed.costume, &seed.plan.inventory)?;
        if coop {
            let hero = request.hero.other();
            let supplies = seed
                .run
                .starting_items(Source::Kurenai, seed.plan.mission, hero as i16);
            let other =
                game.challenge_loadout(hero, seed.run.kurenai_costume(hero as i16), &supplies)?;
            loadout.add_partner(&other);
        }
        game.random.add_seed(seed.plan.seed as i32);
        game.challenge = Some(Box::new(seed));
        game.generation = self.generation;
        game.start(request, loadout)?;
        Ok(game)
    }
}

#[derive(Clone)]
pub(in crate::window::kurenai) struct Challenge {
    pub run: Run,
    pub seed_digest: String,
    pub plan: Plan,
    pub request: Request,
    pub costume: u8,
    guards: Vec<u8>,
    pickups: Vec<u8>,
}

impl Run {
    pub(in crate::window::kurenai) fn kurenai(&self, catalog: &Catalog) -> Result<Challenge> {
        if catalog.source != Source::Kurenai {
            return Err("Open Kurenai to play this seed.".into());
        }
        let plan = self.plan(catalog)?;
        let request = Request {
            mode: GameMode::AllMissions,
            episode: plan.mission as u8,
            hero: [Hero::Rin, Hero::Ayame][plan.character as usize],
            layout: (plan.layout - 1) as u8,
            difficulty: i16::from(plan.difficulty),
        };
        let costume = self.kurenai_costume(plan.character);
        let guards = if self.document.rules.enemies == Enemies::Original {
            Vec::new()
        } else {
            let pool = self.document.enemies(catalog);
            GUARDS
                .into_iter()
                .filter(|&id| pool.iter().any(|e| e.id == profile(id)))
                .collect()
        };
        let pickups = if self.document.rules.pickups {
            self.document
                .items(catalog.source)
                .filter(|&id| allows(plan.character, id) && catalog.source.consumable(id))
                .map(|id| id as u8)
                .collect()
        } else {
            Vec::new()
        };
        Ok(Challenge {
            run: self.clone(),
            seed_digest: format!("{:x}", Sha256::digest(self.export().as_bytes())),
            plan,
            request,
            costume,
            guards,
            pickups,
        })
    }
}

impl Challenge {
    pub(super) fn apply(&self, world: &mut World) -> Result<()> {
        let doc = &self.run.document;
        let rules = &doc.rules;
        let random = |key, index: usize| doc.random(self.run.round, key, index as u32);
        world.configure_challenge(
            self.plan.health,
            &self.guards,
            |slot, choices| {
                let index = if rules.enemies == Enemies::Uniform {
                    0
                } else {
                    slot
                };
                Patrol {
                    selector: (!choices.is_empty())
                        .then(|| choices[random("enemy", index).index(choices.len())]),
                    health_percent: rules.enemy_health.sample(&mut random("enemy-health", slot)),
                    facing: rules
                        .random_facing
                        .then(|| random("facing", slot).index(360) as i16),
                }
            },
            |index| {
                (!self.pickups.is_empty())
                    .then(|| self.pickups[random("pickup", index).index(self.pickups.len())])
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Disc, Pads};
    use super::*;
    use crate::randomizer::{Document, Range};

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_randomizer_layouts() -> Result<()> {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let base = Campaign::open(disc, Storage::volatile(), None, false)?;
        let catalog = base.randomizer_catalog()?;
        for (episode, name) in [
            (0, "Episode 00 · Mission 1"),
            (3, "Episode 03 · Mission 3A"),
            (4, "Episode 04 · Mission 3B"),
            (17, "Episode 17 · Mission 12B"),
        ] {
            assert_eq!(catalog.stages[episode].0, episode);
            assert_eq!(catalog.stages[episode].1, name);
        }
        let mut run = Run::new(Document::for_source(Source::Kurenai));
        let mut changed = 0;
        let mut scaled = 0;
        let mut protected = 0;
        let mut costumes = std::collections::BTreeSet::new();
        for episode in 0..18 {
            for layout in 0..3 {
                let r = &mut run.document.rules;
                r.mission = episode;
                r.layout = layout + 1;
                r.difficulty = Some(layout as u8);
                r.random_facing = true;
                r.enemy_health = Range::new(175, 175);
                r.item_types = Range::new(5, 5);
                r.item_count = Range::new(25, 25);
                let seed = run.kurenai(&catalog)?;
                let request = seed.request;
                let expected = base.assets.enemy_layout(request.episode, request.layout)?;
                let mut game = base.for_challenge(seed.clone())?;
                let world = game.world().unwrap();
                let hero = request.hero as usize;
                let player = &world.player.actor;
                assert_eq!(world.stage.episode as usize, episode);
                assert_eq!(world.mission.difficulty, layout as i16);
                assert_eq!(world.mission.costumes[hero], seed.costume);
                costumes.insert((hero, seed.costume));
                assert_eq!(player.life, seed.plan.health.unwrap() as f32);
                assert_eq!(player.maximum_life, player.life);
                assert_eq!(player.inventory.count(BASE), 1);
                assert_eq!(player.inventory.active().len(), 6);
                for (item, count) in seed.plan.inventory.iter().enumerate().skip(1) {
                    assert_eq!(player.inventory.count(BASE + item as i16), *count);
                }
                let actual = &world.roster.layout;
                assert_eq!(expected.placements.len(), actual.placements.len());
                let mut replacements = Vec::new();
                for (slot, (a, b)) in expected
                    .placements
                    .iter()
                    .zip(&actual.placements)
                    .enumerate()
                {
                    assert_eq!(
                        (a.position, a.items, a.options),
                        (b.position, b.items, b.options)
                    );
                    assert!(
                        a.routes
                            .iter()
                            .map(|r| r.address)
                            .eq(b.routes.iter().map(|r| r.address))
                    );
                    let original = (a.selector, a.guard_mode, a.yaw_degrees);
                    let after = (b.selector, b.guard_mode, b.yaw_degrees);
                    if !a.enabled(layout as u8)
                        || a.items != [0; 4]
                        || a.group != 0
                        || a.noise_group != 0
                        || a.routes.len() != 1
                        || matches!(a.selector,0..=14|32..=34|38..)
                        || (episode == 12 && matches!(a.selector, 29..=31))
                        || slot >= expected.initial
                    {
                        assert_eq!(original, after);
                        protected += 1;
                    }
                    if original != after {
                        assert_eq!(b.guard_mode, b.selector + 2);
                        assert!(
                            expected
                                .placements
                                .iter()
                                .any(|r| r.enabled(layout as u8) && r.selector == b.selector)
                        );
                        replacements.push(slot);
                        changed += usize::from(a.selector != b.selector);
                    }
                }
                let mut pads = Pads::default();
                for _ in 0..12 {
                    game.tick(&mut pads.ports, &mut || 7)?;
                }
                let roster = &game.world().unwrap().roster;
                for i in 0..roster.slot_count() {
                    if let Some(enemy) = roster.get(i)
                        && replacements.contains(&enemy.state.placement)
                    {
                        let actor = &enemy.unit.actor;
                        let original = base.assets.character(u16::from(actor.selector.unwrap()))?;
                        assert_eq!(actor.maximum_life, (original.life * 1.75).round().max(1.));
                        scaled += 1;
                    }
                }
                run = run.next()?;
            }
        }
        assert!(changed > 0 && scaled > 0 && protected > 0);
        assert_eq!(costumes.len(), 6);
        Ok(())
    }
}
