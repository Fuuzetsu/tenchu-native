use super::*;

use tenchu_core::{
    effects::{Effects, Environment},
    random::Random,
    scene::Scene,
    terrain::Cursor,
};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Spray {
    pub(super) effects: Effects,
    pub(super) samples: Vec<Option<Sample>>,
    scene: Scene,
    random: Random,
    cursor: Cursor,
}

pub(crate) struct Burst {
    pub root: usize,
    pub age: u16,
    rate: u32,
    pub ends: [Option<(Matrix, Vec3)>; 2],
}

impl Burst {
    // Scale the particle count, keeping the source size and speed.
    pub fn count(&self, index: u16) -> u32 {
        let n = u32::from(index);
        ((n + 1) * self.rate).div_ceil(10_000) - (n * self.rate).div_ceil(10_000)
    }

    fn gaisen_count(&self) -> u32 {
        // MOTION.C emits on four consecutive ticks out of eight.
        let phase = self.age % 8;
        if phase < 4 {
            self.count(self.age / 8 * 4 + phase)
        } else {
            0
        }
    }
}

impl Spray {
    fn new(game: &Game, root: usize) -> Self {
        let mut scene = Scene::default();
        scene.add(None, Matrix::default());
        Self {
            effects: Effects::default(),
            samples: Vec::new(),
            scene,
            random: Random::new(game.tick as u32 ^ root as u32),
            cursor: Cursor::new(&game.mission.terrain),
        }
    }

    fn tick(&mut self, game: &Game, burst: Option<&Burst>) -> tenchu_assets::Result<()> {
        self.effects.begin_tick();
        if let Some(burst) = burst {
            for (index, end) in burst.ends.iter().enumerate() {
                let Some((matrix, direction)) = *end else {
                    continue;
                };
                self.scene.update(index, matrix);
                for i in 0..burst.gaisen_count() {
                    let mut velocity = direction * 100.0;
                    if i != 0 {
                        velocity += Vec3::from(std::array::from_fn(|_| {
                            (self.random.next15() % 61 - 30) as f32
                        }));
                    }
                    // A death burst has one rotating impact per four emission ticks.
                    self.effects.gore_world(
                        index,
                        velocity.to_array().map(|n| n.round() as i16),
                        if i == 0 { i32::from(burst.age) } else { 1 },
                        &mut self.random,
                        &mut self.scene,
                    )?;
                }
            }
        }
        self.effects.step(
            &mut self.random,
            tenchu_core::effects::View {
                position: game.camera.position,
                matrix: game.camera.view,
            },
            &mut self.scene,
            &mut Environment {
                terrain: &game.mission.terrain,
                cursor: &mut self.cursor,
                clock: game.clock,
                owner_position: game.player().position,
                reference: game.camera.reference,
            },
        )?;
        self.scene.finish_tick();
        Ok(())
    }
}

pub(crate) struct Source {
    pub root: usize,
    pub part: Part,
    pub direction: Vec3,
    pub parent: Option<(Part, Matrix)>,
}

impl Source {
    pub fn parts(&self) -> impl Iterator<Item = Part> + '_ {
        std::iter::once(self.part).chain(self.parent.map(|(part, _)| part))
    }
}

impl Blood {
    pub(super) fn emit_severed<'a>(
        &mut self,
        game: &Game,
        models: &Models,
        frame: Option<&Frame>,
        receivers: &impl std::ops::Deref<Target = Receivers<'a>>,
    ) {
        if !self.settings.severed_bleeding() {
            return;
        }
        let mut sources = Vec::new();
        for actor in game.roster.actors.iter().flatten() {
            let Some(severed) = &actor.severed else {
                continue;
            };
            let key = |model| Part::Actor {
                root: actor.root_model,
                model,
                kind: actor.mesh_kind,
                inspection: false,
            };
            let part = &game.mission.models[&actor.mesh_kind][severed.index];
            let mut center = Vec3::ZERO;
            let mut count = 0;
            for vertex in part.geometry.iter().flat_map(|g| &g.vertices) {
                center += Vec3::from(vertex.map(f32::from));
                count += 1;
            }
            if count != 0 {
                center /= count as f32;
            }
            sources.push(Source {
                root: actor.root_model,
                part: key(actor.parts[severed.index]),
                direction: center.try_normalize().unwrap_or(-Vec3::Y),
                parent: severed.parent.map(|parent| {
                    (
                        key(parent),
                        Matrix {
                            translation: actor.motion.pose.translation[severed.index],
                            rotation: game
                                .math
                                .rotate_yxz(actor.motion.pose.rotation[severed.index]),
                        },
                    )
                }),
            });
        }
        let needed = sources.iter().flat_map(Source::parts).collect();
        let matrices = transforms(game, models, frame, true, &needed);
        let bursts = self.severed_bursts(&sources, &matrices);
        let mut sprays = std::mem::take(&mut self.sprays);
        for burst in &bursts {
            if burst.gaisen_count() != 0 {
                sprays
                    .entry(burst.root)
                    .or_insert_with(|| Spray::new(game, burst.root));
            }
        }
        sprays.retain(|root, spray| {
            let burst = bursts.iter().find(|b| b.root == *root);
            if spray.tick(game, burst).is_err() {
                return false;
            }
            self.track_blood(
                game,
                receivers,
                spray.effects.active_slots().iter().map(Option::as_ref),
                &mut spray.samples,
                |_, _| {},
            );
            if self.sounds.is_empty()
                && game.tick.is_multiple_of(4)
                && let Some(sound) = spray.effects.sounds.first()
            {
                self.sounds.push((sound.0, sound.1));
            }
            spray.effects.active_slots().iter().any(Option::is_some)
                || !spray.effects.billboards.is_empty()
        });
        self.sprays = sprays;
    }

    pub(crate) fn severed_bursts(
        &mut self,
        sources: &[Source],
        matrices: &BTreeMap<Part, Matrix>,
    ) -> Vec<Burst> {
        let settings = self.settings;
        if !settings.severed_bleeding() {
            return Vec::new();
        }
        self.severed
            .retain(|root, _| sources.iter().any(|s| s.root == *root));
        let duration = settings.severed_seconds * 30;
        let rate = u32::from(settings.severed) * u32::from(settings.amount);
        let mut bursts = Vec::new();
        for source in sources {
            let age = self.severed.entry(source.root).or_default();
            if *age >= duration {
                continue;
            }
            let body = source.parent.and_then(|(part, local)| {
                let matrix = matrices.get(&part)?.compose(&local);
                Some((
                    matrix,
                    (rotation(matrix) * source.direction).normalize_or_zero(),
                ))
            });
            let detached = matrices.get(&source.part).map(|&matrix| {
                (
                    matrix,
                    (rotation(matrix) * -source.direction).normalize_or_zero(),
                )
            });
            bursts.push(Burst {
                root: source.root,
                age: *age,
                rate,
                ends: [body, detached],
            });
            *age += 1;
        }
        bursts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_core::{actor::State, effects::Graphic, ids::MOT_DEAD};

    #[test]
    #[ignore = "requires TENCHU_DISC; detached parts, alternate deaths, finite bleeding, stains and serialized continuation"]
    fn severed_wounds_follow_both_ends_without_replaying_or_changing_gameplay() {
        let disc = std::env::var_os("TENCHU_DISC").unwrap();
        let assets =
            tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
                .unwrap();
        for character in 0..2 {
            for head in [false, true] {
                let mut game = crate::session::Options {
                    character,
                    ..Default::default()
                }
                .load(&assets)
                .unwrap();
                game.events = Default::default();
                for _ in 0..30 {
                    game.step(0).unwrap();
                }
                let models =
                    Models::build(&game.mission, &Default::default(), &Default::default()).unwrap();
                let surfaces = Surfaces::new(&render_mesh::stage(
                    &game.mission,
                    &game.math,
                    Some(&models),
                ));
                let settings = settings::Blood {
                    severed_style: BloodStyle::OriginalHd,
                    ground: if character == 0 {
                        BloodStyle::OriginalHd
                    } else {
                        BloodStyle::Modern
                    },
                    retain_original: true,
                    conform_retained: !head,
                    death: BloodStyle::Off,
                    drips: BloodStyle::Off,
                    hit: BloodStyle::Off,
                    model_stains: false,
                    weapons: false,
                    runoff: false,
                    ..settings::Blood::modern()
                };
                let mut baseline = Blood::default();
                let disabled = settings::Blood {
                    severed: 0,
                    ..settings
                };
                baseline.tick(&game, &models, &surfaces, &disabled, None);
                let mut blood = Blood::default();
                blood.tick(&game, &models, &surfaces, &settings, None);
                let mut deaths = crate::visuals::death::Deaths::load(&assets).unwrap();
                game.combat.dismemberment = tenchu_core::game::dismemberment::Settings {
                    player: true,
                    player_head: if head { 100 } else { 0 },
                    player_arms: 100,
                    ..Default::default()
                };
                let player = game.roster.get_mut(game.player_id);
                player.health = 0;
                player.status = State::Dead;
                player.motion.change(
                    MOT_DEAD,
                    &game.mission.characters[player.definition].motions,
                    &game.mission.common_motions,
                    &game.mission.clips,
                );
                let mut detached_drops = 0;
                let mut jets = 0;
                let mut splashes = 0;
                let mut rotations = BTreeSet::new();
                let mut checked_styles = false;
                for tick in 0..250 {
                    game.step(0).unwrap();
                    deaths.tick(&game, 100).unwrap();
                    let before = crate::session::tests::state(&game);
                    blood.tick(&game, &models, &surfaces, &settings, deaths.frame.as_ref());
                    baseline.tick(&game, &models, &surfaces, &disabled, deaths.frame.as_ref());
                    let sounds: Vec<_> = blood.sounds(game.tick).collect();
                    assert!(sounds.len() <= 1);
                    assert!(sounds.is_empty() || game.tick.is_multiple_of(4));
                    assert!(sounds.iter().all(|sound| sound.1 == 0x37));
                    assert_eq!(blood.sounds(game.tick + 1).count(), 0);
                    splashes += sounds.len();
                    assert_eq!(before, crate::session::tests::state(&game));
                    if let Some(severed) = &game.player().severed {
                        let actor = game.player();
                        let model = actor.parts[severed.index];
                        let actual = game.scene.models[model].local;
                        if let Some(frame) = &deaths.frame {
                            assert_eq!(
                                Frame::transform(
                                    Some(frame),
                                    Part::Actor {
                                        root: actor.root_model,
                                        model,
                                        kind: actor.mesh_kind,
                                        inspection: true,
                                    },
                                    Matrix::default()
                                ),
                                actual,
                                "alternate death reattached a severed part"
                            );
                        }
                        if let Some(spray) = blood.sprays.get(&actor.root_model) {
                            for sprite in &spray.effects.billboards {
                                match sprite.graphic {
                                    Graphic::Impact(2) => {
                                        rotations.insert(sprite.rotation / 4096);
                                        assert_eq!(sprite.scale, [8192; 2]);
                                        // DrawImpact truncates each half of the color mix.
                                        let shade = if matches!(sprite.rotation / 4096, 80 | 160) {
                                            127
                                        } else {
                                            128
                                        };
                                        assert_eq!(sprite.color, [shade; 3]);
                                        if sprite.gore_source == Some(1) {
                                            assert_eq!(sprite.position, actual.translation);
                                            detached_drops += 1;
                                        }
                                    }
                                    Graphic::Blood { airborne: true, .. } => {
                                        assert_eq!(sprite.color, [128; 3]);
                                        assert_eq!(sprite.scale, [8192; 2]);
                                        jets += 1;
                                    }
                                    _ => {}
                                }
                            }
                            if !checked_styles && !rotations.is_empty() {
                                checked_styles = true;
                                for style in BloodStyle::ALL {
                                    let mut styled = blood.clone();
                                    styled.configure(&settings::Blood {
                                        severed_style: style,
                                        ..settings
                                    });
                                    assert_eq!(styled.sprays.is_empty(), style == BloodStyle::Off);
                                    if style != BloodStyle::Off
                                        && character == 0
                                        && head
                                        && let Some(path) =
                                            std::env::var_os("TENCHU_SEVERED_REVIEW")
                                    {
                                        let path = std::path::PathBuf::from(path);
                                        std::fs::create_dir_all(&path).unwrap();
                                        crate::visuals::death::tests::capture(
                                            &game,
                                            &models,
                                            &styled,
                                            deaths.frame.as_ref(),
                                            None,
                                            &path.join(format!("style-{style:?}.png")),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    if character == 0
                        && head
                        && [9, 13, 20, 24, 26, 27, 28, 35, 60, 90, 140, 200].contains(&tick)
                        && let Some(path) = std::env::var_os("TENCHU_SPURT_REVIEW")
                    {
                        let path = std::path::PathBuf::from(path);
                        std::fs::create_dir_all(&path).unwrap();
                        crate::visuals::death::tests::capture(
                            &game,
                            &models,
                            &blood,
                            deaths.frame.as_ref(),
                            None,
                            &path.join(format!("tick-{tick}.png")),
                        );
                    }
                    if tick == 35 {
                        let saved = postcard::to_allocvec(&blood).unwrap();
                        let restored: Blood = postcard::from_bytes(&saved).unwrap();
                        assert_eq!(postcard::to_allocvec(&restored).unwrap(), saved);
                        assert_eq!(restored.sounds(game.tick).count(), 0);
                        blood = restored;
                    }
                }
                assert!(game.player().severed.is_some());
                assert!(jets > 0 && detached_drops > 0);
                assert_eq!(rotations, BTreeSet::from([0, 80, 160, 240]));
                assert!(splashes > 0);
                if settings.ground.uses_original() && !settings.conform_retained {
                    assert!(blood.original.len() > baseline.original.len());
                    assert_eq!(blood.marks.len(), baseline.marks.len());
                    assert!(blood.original.iter().all(|sprite| sprite.color == [128; 3]));
                } else {
                    assert!(blood.marks.len() > baseline.marks.len());
                    assert!(blood.original.is_empty());
                }
                assert!(blood.sprays.is_empty());
                blood.clear();
                for _ in 0..30 {
                    game.step(0).unwrap();
                    blood.tick(&game, &models, &surfaces, &settings, deaths.frame.as_ref());
                    assert!(
                        blood.sprays.is_empty(),
                        "clearing blood restarted severed bleeding"
                    );
                }
            }
        }
    }
}
