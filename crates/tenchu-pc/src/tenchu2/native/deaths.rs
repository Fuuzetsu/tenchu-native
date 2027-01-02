use super::*;
#[cfg(any(not(target_arch = "wasm32"), test))]
use crate::visuals::death::catalog;
use crate::visuals::{
    death::Source,
    interpolation::{Frame as PoseFrame, Part},
};
use tenchu_assets::tenchu2::motions::Clip;
use tenchu_core::tenchu2::motion::Motion;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Deaths {
    t1: Vec<tenchu_assets::motion::Clip>,
    t2: Vec<tenchu_assets::motion::Clip>,
    chance: u16,
    hidden: bool,
    source: Source,
    #[serde(skip)]
    pub(super) excluded: crate::visuals::death::catalog::Exclusions,
    chosen: bool,
    selection: Option<Selection>,
    pub frame: Option<PoseFrame>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Selection {
    started: u32,
    motion: Motion,
    clips: BTreeMap<i16, Clip>,
}

impl Deaths {
    pub fn hide_source_pools(
        &self,
        player: usize,
        effects: &mut tenchu_core::tenchu2::effects::Frame,
    ) {
        if self.frame.is_none() {
            return;
        }
        let mut index = 0;
        effects.quads.retain(|_| {
            let keep = !effects
                .pool_quads
                .iter()
                .any(|(owner, range)| *owner == player && range.contains(&index));
            index += 1;
            keep
        });
        effects.pool_quads.clear();
    }

    pub fn record_player(&self, world: &World, history: &mut super::contact::History) {
        let Some(selected) = &self.selection else {
            return;
        };
        let actor = &world.actors[world.player].actor;
        if world.tick - selected.started < selected.clips[&0].duration.max(0) as u32
            || actor.velocity.y != 0
            || actor.terrain.height.abs() > 500
            || matches!(actor.terrain.material & 0xf00, 0x200 | 0x300)
        {
            history.player_corpse = None;
            return;
        }
        if history.player_corpse.is_some() {
            return;
        }
        let rig = &world.instances[world.player].rig;
        let matrix = PoseFrame::transform(
            self.frame.as_ref(),
            super::interpolation::part(rig.root, rig.joints[1], actor.definition_kind()),
            tenchu_core::math::Matrix::default(),
        );
        history.player_corpse = Some(super::contact::Corpse {
            tick: u64::from(world.tick),
            position: tenchu_core::math::Position::new(
                matrix.translation.x,
                actor.terrain.floor.unwrap_or(actor.position.y),
                matrix.translation.z,
            ),
            source_pool: false,
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn import_tenchu1(
        &mut self,
        assets: &tenchu_assets::game::GameAssets<impl ReadAt>,
    ) -> Result<()> {
        self.t1 = catalog::tenchu1(assets)?;
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn configure(
        &mut self,
        disc: &Disc<impl ReadAt>,
        settings: &crate::settings::Settings,
    ) -> Result<()> {
        self.hidden = settings.retro;
        let chance = if settings.retro {
            0
        } else {
            settings.alternate_death_chance
        };
        if chance > 0 {
            if settings.death_source.accepts(false) && self.t2.is_empty() {
                self.t2 = catalog::tenchu2(disc)?;
            }
            if settings.death_source.accepts(true) && self.t1.is_empty() {
                let saved = crate::storage::UserFile::LastDisc.path()?;
                let path = crate::startup::remembered_path(&saved)
                    .ok_or("Open the T1 disc first to use its death animations in T2")?;
                self.import_tenchu1(&crate::startup::open(&path)?)?;
            }
        }
        self.chance = chance;
        self.source = settings.death_source;
        self.excluded.clone_from(&settings.death_excluded);
        Ok(())
    }

    pub fn tick(&mut self, world: &World, assets: &Assets) -> Result<()> {
        let actor = &world.actors[world.player].actor;
        if actor.health != 0
            || self
                .selection
                .as_ref()
                .is_some_and(|s| s.started > world.tick)
        {
            self.chosen = false;
            self.selection = None;
            self.frame = None;
            return Ok(());
        }
        let ordinary = (0xb01..=0xb05).contains(&actor.motion.action);
        if ordinary && !self.chosen {
            self.chosen = true;
            let random = crate::visuals::death::roll(world.random.seed, u64::from(world.tick));
            let available = self
                .t1
                .iter()
                .filter(|c| self.source.includes(true, c.id, &self.excluded))
                .chain(self.t2.iter().filter(|c| {
                    self.source.includes(false, c.id, &self.excluded)
                        && Some(c.id) != actor.motion.clip
                }))
                .collect::<Vec<_>>();
            if random % 100 < u64::from(self.chance) && !available.is_empty() {
                let clip = Clip::from_gaisen(
                    available[(random / 100 % available.len() as u64) as usize],
                    0,
                )
                .at_gameplay_rate(assets.resources.registry.edition);
                let clips = [(0, clip)].into();
                let definition = assets
                    .resources
                    .registry
                    .actor(actor.definition_kind())
                    .ok_or("Missing player definition")?;
                let mut motion = Motion::new(&assets.models[&definition.model].parts)?;
                motion.select_clip(0xb01, 0, &clips)?;
                self.selection = Some(Selection {
                    started: world.tick,
                    motion,
                    clips,
                });
            }
        }
        self.frame = None;
        if !ordinary || self.hidden {
            return Ok(());
        }
        let Some(selected) = &mut self.selection else {
            return Ok(());
        };
        let clip = &selected.clips[&0];
        selected.motion.frame =
            (world.tick - selected.started).min(clip.duration.max(0) as u32) as i16;
        selected.motion.loops = 0;
        selected.motion.mask = actor.attached_mask();
        selected
            .motion
            .advance(&selected.clips, &assets.spline, true)?;
        let rig = &world.instances[world.player].rig;
        let mut scene = world.scene.clone();
        selected
            .motion
            .publish(&mut scene, &rig.joints, &assets.resources.math);
        let mut parts = BTreeMap::new();
        let key = |joint| Part::Actor {
            root: rig.root,
            model: joint,
            kind: actor.definition_kind(),
            inspection: false,
        };
        for &joint in &rig.joints {
            parts.insert(key(joint), scene.world(joint)?);
        }
        for (weapon, name) in
            super::interpolation::weapons(actor, &world.instances[world.player], assets)?
        {
            for index in 0..assets.weapons[name].len() {
                let joint = weapon + 1 + index;
                parts.insert(key(joint), scene.world(joint)?);
            }
        }
        self.frame = Some(PoseFrame::new(parts, world.camera.view));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_core::math::Matrix;

    #[test]
    #[ignore = "requires both discs; native source pools stay hidden until the imported visible death finishes"]
    fn native_pool_waits_for_the_selected_death() {
        let assets =
            crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
        let clip = catalog::tenchu1(&assets)
            .unwrap()
            .into_iter()
            .max_by_key(|c| c.duration)
            .unwrap();
        for hero in 0..3 {
            let (mut session, _) = super::super::dismemberment_tests::fixture(hero);
            session.deaths = Deaths {
                t1: vec![clip.clone()],
                source: Source::Tenchu1,
                chance: 100,
                ..Default::default()
            };
            let player = session.world.player;
            super::super::dismemberment_tests::death(&mut session, player, 0, 0);
            let mut source_pool = false;
            let mut visible_pool = false;
            for _ in 0..400 {
                session.step_world(0, true).unwrap();
                let selected = session
                    .deaths
                    .selection
                    .as_ref()
                    .expect("selected imported death");
                let age = session.world.tick - selected.started;
                let duration = selected.clips[&0].duration as u32;
                source_pool |= session.world.effects.entries.iter().any(|effect| matches!(effect, tenchu_core::tenchu2::effects::Effect::Pool(pool) if pool.owner == Some(player)));
                assert!(
                    session
                        .frame
                        .effects
                        .quads
                        .iter()
                        .all(|q| q.blood
                            != Some(tenchu_core::tenchu2::effects::surface::Blood::Death)),
                    "source pool leaked into the replacement"
                );
                if age < duration {
                    assert!(
                        session.contact.player_corpse.is_none(),
                        "pool appeared before the visible collapse ended"
                    );
                } else if let Some(pool) = session.contact.player_corpse {
                    visible_pool = true;
                    assert!(!pool.source_pool);
                }
            }
            assert!(
                source_pool && visible_pool,
                "hero {hero}: exercise both the source and visible pool"
            );
        }
    }

    #[test]
    #[ignore = "requires both discs; imported deaths leave native simulation unchanged and retain detached parts after restore"]
    fn native_alternate_death_catalogues_and_checkpoints() {
        let disc =
            crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
        let assets =
            crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
        let t1 = catalog::tenchu1(&assets).unwrap();
        let t2 = catalog::tenchu2(&disc).unwrap();
        for hero in 0..3 {
            let (mut session, _) = super::super::dismemberment_tests::fixture(hero);
            let player = session.world.player;
            super::super::dismemberment_tests::death(&mut session, player, 100, 100);
            for _ in 0..10 {
                session.step(0).unwrap();
            }
            let part = session.world.actors[player]
                .actor
                .severed()
                .expect("detached")
                .index;
            let joint = session.world.instances[player].rig.joints[part];
            let detached = session.world.scene.world(joint).unwrap();
            for clips in [&t1, &t2] {
                for clip in clips {
                    let mut deaths = Deaths {
                        t1: vec![clip.clone()],
                        source: Source::Tenchu1,
                        chance: 100,
                        ..Default::default()
                    };
                    let before = postcard::to_allocvec(&session.world).unwrap();
                    deaths
                        .tick(&session.world, &session.assets)
                        .unwrap_or_else(|e| {
                            panic!(
                                "hero {hero} clip {} bones {}: {e}",
                                clip.id,
                                clip.bones.len()
                            )
                        });
                    assert!(deaths.frame.is_some(), "hero {hero} clip {}", clip.id);
                    for age in [15, 60, 240] {
                        let mut world = session.world.clone();
                        world.tick += age;
                        deaths.tick(&world, &session.assets).unwrap();
                        assert_eq!(
                            PoseFrame::transform(
                                deaths.frame.as_ref(),
                                super::super::interpolation::part(
                                    session.world.instances[player].rig.root,
                                    joint,
                                    session.world.actors[player].actor.definition_kind()
                                ),
                                Matrix::default()
                            ),
                            detached
                        );
                    }
                    assert_eq!(before, postcard::to_allocvec(&session.world).unwrap());
                    let saved = postcard::to_allocvec(&deaths).unwrap();
                    let restored: Deaths = postcard::from_bytes(&saved).unwrap();
                    assert_eq!(saved, postcard::to_allocvec(&restored).unwrap());
                }
            }
        }
    }
}
