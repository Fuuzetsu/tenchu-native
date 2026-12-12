use super::*;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Star {
    previous: Vec3,
    position: Vec3,
    radius: f32,
    phase: u16,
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
    pub(super) fn emit_severed(
        &mut self,
        game: &Game,
        models: &Models,
        settings: &settings::Blood,
        frame: Option<&Frame>,
    ) {
        if !settings.severed_bleeding() {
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
        self.emit_severed_sources(&sources, &matrices, settings);
    }

    pub(crate) fn emit_severed_sources(
        &mut self,
        sources: &[Source],
        matrices: &BTreeMap<Part, Matrix>,
        settings: &settings::Blood,
    ) {
        if !settings.severed_bleeding() {
            self.stars.clear();
            return;
        }
        let previous = std::mem::take(&mut self.stars);
        self.severed
            .retain(|root, _| sources.iter().any(|s| s.root == *root));
        let duration = settings.severed_seconds * 30;
        let strength = f32::from(settings.severed) / 100.0;
        let amount = f32::from(settings.amount) / 100.0;
        let mut emitters = Vec::new();
        for source in sources {
            let age = self.severed.entry(source.root).or_default();
            if *age >= duration {
                continue;
            }
            let pressure = (1.0 - f32::from(*age) / f32::from(duration)).sqrt();
            if let Some((parent, local)) = source.parent
                && let Some(&matrix) = matrices.get(&parent)
            {
                let position = translation(matrix.compose(&local));
                self.stars.insert(
                    source.root,
                    Star {
                        previous: previous
                            .get(&source.root)
                            .map_or(position, |star| star.position),
                        position,
                        radius: 105.0 * (strength * amount).sqrt() * pressure,
                        phase: *age,
                    },
                );
            }
            if age.is_multiple_of(5) {
                emitters.push((source.part, Vec3::ZERO, -source.direction, pressure, false));
            }
            if *age % 12 < 3
                && let Some((parent, local)) = source.parent
            {
                emitters.push((
                    parent,
                    translation(local),
                    rotation(local) * source.direction,
                    pressure,
                    true,
                ));
            }
            *age += 1;
        }
        let mut remaining = emitters.len();
        for (part, local, normal, pressure, body) in emitters {
            let budget = drop_limit(settings)
                .saturating_sub(self.drops.len())
                .div_ceil(remaining);
            remaining -= 1;
            let Some(&matrix) = matrices.get(&part) else {
                continue;
            };
            let normal = (rotation(matrix) * normal).normalize_or_zero();
            let position =
                translation(matrix) + rotation(matrix) * local + normal * 12.0 - Vec3::Y * 12.0;
            let count =
                ((if body { 3.0 } else { 1.0 }) * strength * amount * pressure).ceil() as usize;
            for _ in 0..count.min(budget) {
                let spread =
                    Vec3::new(self.random(), self.random(), self.random()) - Vec3::splat(0.5);
                let velocity = if body {
                    (normal * 55.0 - Vec3::Y * (90.0 + self.random() * 45.0) + spread * 45.0)
                        * pressure
                        * strength.sqrt()
                } else {
                    normal * 8.0 + Vec3::Y * 8.0 + spread * 12.0
                };
                self.drops.push(Drop {
                    kind: DropKind::Severed,
                    previous: position,
                    position,
                    velocity,
                    life: 90,
                });
            }
        }
    }

    pub(crate) fn append_stars(
        &self,
        camera: Matrix,
        alpha: f32,
        image: tenchu_assets::texture::Image,
        blend: u8,
        geometry: &mut Geometry,
    ) {
        let style = self.settings.severed_style;
        if style == BloodStyle::Off || self.stars.is_empty() {
            return;
        }
        let camera = rotation(camera).transpose();
        let start = geometry.vertices.len() as u32;
        for star in self.stars.values() {
            let pulse = 1.0 - f32::from(star.phase % 12) / 12.0;
            let radius = star.radius * (0.35 + 0.65 * pulse);
            let center = star.previous.lerp(star.position, alpha.clamp(0.0, 1.0));
            let angle = f32::from(star.phase / 3) * 0.37;
            let (sin, cos) = angle.sin_cos();
            let right = (camera.x_axis * cos + camera.y_axis * sin) * radius;
            let up = (camera.y_axis * cos - camera.x_axis * sin) * radius;
            let points = [
                center - right - up,
                center + right - up,
                center - right + up,
                center + right + up,
            ];
            let mut sprite = crate::render_effects::quad(
                points.map(|p| p.to_array()),
                [[1.0; 3]; 4],
                Some(image),
                blend,
            );
            for vertex in &mut sprite {
                vertex.flags = (vertex.flags & !render_mesh::SCREEN)
                    | render_mesh::UNLIT
                    | render_mesh::DOUBLE_SIDED
                    | render_mesh::STAIN;
                if style != BloodStyle::Original {
                    vertex.flags |= render_mesh::BLOOD_HD;
                }
            }
            geometry.vertices.extend(sprite);
        }
        geometry.batches.push(Batch {
            blend,
            range: start..geometry.vertices.len() as u32,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_core::{actor::State, ids::MOT_DEAD};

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
                    death: BloodStyle::Off,
                    drips: BloodStyle::Off,
                    hit: BloodStyle::Off,
                    model_stains: false,
                    weapons: false,
                    runoff: false,
                    ..settings::Blood::modern()
                };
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
                for tick in 0..210 {
                    game.step(0).unwrap();
                    deaths.tick(&game, 100).unwrap();
                    let before = crate::session::tests::state(&game);
                    blood.tick(&game, &models, &surfaces, &settings, deaths.frame.as_ref());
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
                        for drop in blood
                            .drops
                            .iter()
                            .filter(|d| d.kind == DropKind::Severed && d.life == 89)
                        {
                            if drop.velocity.length() > 35.0 {
                                jets += 1;
                            }
                            if drop.previous.distance(translation(actual)) < 60.0 {
                                detached_drops += 1;
                            }
                        }
                    }
                    if tick == 35 {
                        let saved = postcard::to_allocvec(&blood).unwrap();
                        let restored: Blood = postcard::from_bytes(&saved).unwrap();
                        assert_eq!(restored.severed, blood.severed);
                        assert_eq!(
                            postcard::to_allocvec(&restored.stars).unwrap(),
                            postcard::to_allocvec(&blood.stars).unwrap()
                        );
                        assert_eq!(restored.sounds(game.tick).count(), 0);
                    }
                    if tick == 20 {
                        assert!(!blood.stars.is_empty());
                        let image = game.mission.images[12];
                        for style in BloodStyle::ALL {
                            let mut styled = blood.clone();
                            styled.configure(&settings::Blood {
                                severed_style: style,
                                ..settings
                            });
                            let mut geometry = Geometry {
                                vertices: Vec::new(),
                                batches: Vec::new(),
                            };
                            styled.append_stars(Matrix::default(), 1.0, image, 2, &mut geometry);
                            let vertices = geometry.vertices;
                            assert_eq!(vertices.is_empty(), style == BloodStyle::Off);
                            for vertex in &vertices {
                                assert_eq!(
                                    vertex.color, [1.0; 3],
                                    "source blood texture must retain its shade"
                                );
                                assert_ne!(vertex.flags & render_mesh::TRANSLUCENT, 0);
                                assert_eq!(
                                    vertex.flags & (render_mesh::ALPHA | render_mesh::FOG),
                                    0
                                );
                                assert_eq!(vertex.page, u32::from(image.page));
                                assert_eq!(vertex.palette, u32::from(image.palette));
                                assert_eq!(
                                    vertex.flags & render_mesh::BLOOD_HD != 0,
                                    style != BloodStyle::Original
                                );
                            }
                            if style != BloodStyle::Off
                                && character == 0
                                && head
                                && let Some(path) = std::env::var_os("TENCHU_SEVERED_REVIEW")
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
                    if [20, 140].contains(&tick)
                        && let Some(path) = std::env::var_os("TENCHU_SEVERED_REVIEW")
                    {
                        let path = std::path::PathBuf::from(path);
                        std::fs::create_dir_all(&path).unwrap();
                        if tick == 20 {
                            let mut before = blood.clone();
                            before.stars.clear();
                            crate::visuals::death::tests::capture(
                                &game,
                                &models,
                                &before,
                                deaths.frame.as_ref(),
                                None,
                                &path
                                    .join(format!("hero-{character}-head-{head}-without-star.png")),
                            );
                            crate::visuals::death::tests::capture(
                                &game,
                                &models,
                                &blood,
                                deaths.frame.as_ref(),
                                None,
                                &path.join(format!("hero-{character}-head-{head}-with-star.png")),
                            );
                        }
                        crate::visuals::death::tests::capture(
                            &game,
                            &models,
                            &blood,
                            deaths.frame.as_ref(),
                            game.player().severed.as_ref().map(|part| {
                                translation(
                                    game.scene.models[game.player().parts[part.index]].local,
                                )
                            }),
                            &path.join(format!("hero-{character}-head-{head}-tick-{tick}.png")),
                        );
                    }
                }
                assert!(game.player().severed.is_some());
                assert!(jets > 0 && detached_drops > 0);
                assert!(splashes > 0);
                assert!(!blood.marks.is_empty());
                assert!(blood.drops.iter().all(|d| d.kind != DropKind::Severed));
                assert!(blood.stars.is_empty());
                blood.clear();
                for _ in 0..30 {
                    game.step(0).unwrap();
                    blood.tick(&game, &models, &surfaces, &settings, deaths.frame.as_ref());
                    assert!(
                        blood.drops.is_empty(),
                        "clearing blood restarted severed bleeding"
                    );
                }
            }
        }
    }
}
