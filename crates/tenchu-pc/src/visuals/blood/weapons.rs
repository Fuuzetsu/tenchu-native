use super::*;
use std::collections::BTreeSet;
use tenchu_core::{actor::State, effects::RumbleAction};

const COATING_LIMIT: usize = 128;

fn holstered_for_kill(
    game: &Game,
    models: &Models,
    id: usize,
) -> Option<tenchu_assets::weapon::Draw> {
    use crate::visuals::appearance::stowed;
    (id == game.player_id
        && models.stow_unarmed_kills
        && models.equipment.is_none()
        && stowed::unarmed_kill(game))
    .then(|| stowed::draw(game))
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Coating {
    vertices: Vec<Vertex>,
    tip: Vec3,
    film: WeaponFilm,
}

/// Per-weapon state independent of the renderer and the source mesh.
/// Mounted Kurenai weapons already have world-space endpoints.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct WeaponFilm {
    previous: Vec3,
    flow: Vec3,
    previous_flow: Vec3,
    amount: f32,
    wet: f32,
    hit: u64,
}

impl WeaponFilm {
    pub(crate) fn new(position: Vec3) -> Self {
        Self {
            previous: position,
            flow: Vec3::ZERO,
            previous_flow: Vec3::ZERO,
            amount: 0.,
            wet: 0.,
            hit: 0,
        }
    }

    pub(crate) fn stain(&mut self, tick: u64) {
        self.amount = (self.amount + 0.7).min(1.);
        self.wet = 1.;
        self.hit = tick;
    }

    fn advance(
        &mut self,
        tick: u64,
        attacking: bool,
        (r, position): (glam::Mat3, Vec3),
        drops: &mut Vec<Drop>,
        settings: &settings::Blood,
        lowest: impl FnOnce() -> Vec3,
    ) {
        let velocity = position - self.previous;
        self.previous = position;
        self.wet = (self.wet - 1.0 / 1800.0).max(0.0);
        self.previous_flow = self.flow;
        let flow = f32::from(settings.weapon_flow.min(200)) / 100.0;
        if flow > 0.0 && self.wet > 0.0 && r.determinant().abs() >= 0.0001 {
            self.flow += r.inverse() * Vec3::Y * (8.0 * flow * self.wet);
        }
        if self.amount <= 0.08 || self.wet == 0.0 || drops.len() >= drop_limit(settings) {
            return;
        }
        let swing = attacking && velocity.length() > 75.0 && velocity.length() < 1500.0;
        let drip_interval = (60.0 / (1.0 + flow)).round() as u64;
        if swing && tick.is_multiple_of(2) || tick.is_multiple_of(drip_interval) {
            let position = if flow > 0.0 && !swing {
                lowest()
            } else {
                position
            };
            let speed = if swing {
                velocity.clamp_length_max(160.0) * 0.6
            } else {
                Vec3::Y * 8.0
            };
            drops.push(Drop {
                previous: position,
                position,
                velocity: speed,
                life: 90,
                kind: DropKind::Weapon,
            });
            self.amount = (self.amount - if swing { 0.055 } else { 0.008 } * self.wet).max(0.08);
        }
    }

    pub(crate) fn sample(&self, settings: &settings::Blood, alpha: f32) -> (f32, f32, Vec3) {
        let flow = self.previous_flow.lerp(self.flow, alpha.clamp(0., 1.));
        let wet = if settings.weapon_flow == 0 {
            0.
        } else {
            self.wet
        };
        let amount = (self.amount * f32::from(settings.weapon_coverage) / 100.).min(1.);
        (amount, wet, flow)
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Weapons {
    coatings: BTreeMap<Part, Coating>,
}

pub(super) fn contacts(game: &Game, blood: &[Contact]) -> BTreeSet<usize> {
    use tenchu_core::ids::{
        MOT_ATTACK_IMPORTED_FRONT, MOT_ATTACK_IMPORTED_LEFT, MOT_ATTACK_STEALTH_BACK,
        MOT_ATTACK_STEALTH_SIDE_AYAME,
    };
    let mut hits: BTreeSet<_> = game
        .effects
        .rumble
        .iter()
        .filter(|r| matches!(r.action, RumbleAction::Hit | RumbleAction::TargetHit))
        .map(|r| r.actor)
        .collect();
    let player = game.player();
    if ((MOT_ATTACK_STEALTH_BACK..=MOT_ATTACK_STEALTH_SIDE_AYAME).contains(&player.motion.action)
        || (MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LEFT).contains(&player.motion.action))
        && let Some(victim) = game
            .roster
            .actors
            .iter()
            .flatten()
            .find(|actor| Some(actor.root_model) == player.target)
        && blood.iter().any(|contact| {
            contact
                .source
                .is_some_and(|part| victim.parts.contains(&part))
        })
    {
        hits.insert(player.id);
    }
    hits
}

impl Weapons {
    pub fn parts(&self) -> impl Iterator<Item = Part> + '_ {
        self.coatings.keys().copied()
    }

    pub fn clear(&mut self) {
        self.coatings.clear();
    }

    pub fn tick(
        &mut self,
        game: &Game,
        models: &Models,
        transforms: &BTreeMap<Part, Matrix>,
        hits: &BTreeSet<usize>,
        drops: &mut Vec<Drop>,
        settings: &settings::Blood,
    ) {
        let mut live = BTreeMap::new();
        let mut stowed = BTreeSet::new();
        for &id in &game.roster.order {
            let actor = game.roster.get(id);
            let mut slots = actor.weapons.each_ref().map(Option::as_ref);
            if let Some(draw) = holstered_for_kill(game, models, id) {
                draw.swap(&mut slots);
            }
            for (slot, weapon) in slots[..4].iter().enumerate() {
                let Some(weapon) = weapon else { continue };
                if !weapon.imported_contact.unwrap_or_else(|| {
                    actor
                        .weapon_hitbox
                        .iter()
                        .flatten()
                        .any(|&index| game.mission.weapons.hitboxes[index].kind == weapon.kind)
                }) {
                    continue;
                }
                let key = Part::Actor {
                    root: actor.root_model,
                    model: weapon.model,
                    kind: weapon.kind,
                    inspection: false,
                };
                if slot >= 2 {
                    stowed.insert(key);
                    continue;
                }
                live.insert(key, actor.status == State::Attack);
                if !hits.contains(&id) {
                    continue;
                }
                let Some(&matrix) = transforms.get(&key) else {
                    continue;
                };
                self.contact(key, matrix, game.tick, settings, || {
                    let mut vertices = Vec::new();
                    render_mesh::append_geometry(
                        &mut vertices,
                        &game.mission.weapons.models[&weapon.kind],
                        Matrix::default(),
                        Some(models),
                    );
                    (vertices, 1.2)
                });
            }
        }
        self.advance(game.tick, &live, &stowed, transforms, drops, settings);
    }

    fn contact(
        &mut self,
        key: Part,
        matrix: impl Into<PartPose>,
        tick: u64,
        settings: &settings::Blood,
        geometry: impl FnOnce() -> (Vec<Vertex>, f32),
    ) {
        if let std::collections::btree_map::Entry::Vacant(entry) = self.coatings.entry(key) {
            let (vertices, lift) = geometry();
            let Some((vertices, tip)) = Self::surface(vertices, lift, settings) else {
                return;
            };
            let pose = matrix.into();
            entry.insert(Coating {
                vertices,
                tip,
                film: WeaponFilm::new(pose.rotation * tip + pose.translation),
            });
        }
        self.coatings.get_mut(&key).unwrap().film.stain(tick);
    }

    fn surface(
        vertices: Vec<Vertex>,
        lift: f32,
        settings: &settings::Blood,
    ) -> Option<(Vec<Vertex>, Vec3)> {
        let has_metal = vertices
            .iter()
            .any(|v| v.flags & render_mesh::WEAPON_METAL != 0);
        let mut vertices: Vec<_> = vertices
            .chunks_exact(3)
            .filter(|t| {
                t[0].flags & render_mesh::TRANSLUCENT == 0
                    && (!settings.weapon_metal_only
                        || !has_metal
                        || t[0].flags & render_mesh::WEAPON_METAL != 0)
            })
            .flat_map(|t| t.iter().copied())
            .collect();
        if vertices.is_empty() {
            return None;
        }
        let tip = Vec3::from(
            vertices
                .iter()
                .max_by(|a, b| {
                    Vec3::from(a.position)
                        .length_squared()
                        .total_cmp(&Vec3::from(b.position).length_squared())
                })
                .unwrap()
                .position,
        );
        for triangle in vertices.chunks_exact_mut(3) {
            let [a, b, c] = std::array::from_fn(|i| Vec3::from(triangle[i].position));
            // Lighting normals may face inward; offset toward the clockwise front face.
            let normal = (c - a).cross(b - a).normalize_or_zero();
            for v in triangle {
                let supplied = Vec3::from(v.normal);
                v.normal = if supplied.length_squared() < 0.001 {
                    normal
                } else if supplied.dot(normal) < 0.0 {
                    -supplied
                } else {
                    supplied
                }
                .to_array();
            }
        }
        let backs: Vec<_> = vertices
            .chunks_exact(3)
            .filter(|t| t[0].flags & render_mesh::DOUBLE_SIDED != 0)
            .flat_map(|t| {
                [t[0], t[2], t[1]].map(|mut v| {
                    v.normal = v.normal.map(|n| -n);
                    v
                })
            })
            .collect();
        vertices.extend(backs);
        for v in &mut vertices {
            let p = Vec3::from(v.position);
            v.position = (p + Vec3::from(v.normal).normalize_or_zero() * lift).to_array();
            v.color = [p.x * 0.008 + p.z * 0.003, p.y * 0.006 + p.z * 0.007, 0.0];
            v.flags = (v.flags & (render_mesh::WEAPON_METAL | render_mesh::TEXTURED))
                | render_mesh::WEAPON_COAT
                | render_mesh::FOG
                | render_mesh::STAIN
                | render_mesh::ALPHA
                | render_mesh::DOUBLE_SIDED;
        }
        Some((vertices, tip))
    }

    fn advance(
        &mut self,
        tick: u64,
        live: &BTreeMap<Part, bool>,
        stowed: &BTreeSet<Part>,
        transforms: &BTreeMap<Part, impl Copy + Into<PartPose>>,
        drops: &mut Vec<Drop>,
        settings: &settings::Blood,
    ) {
        self.coatings.retain(|key, c| {
            if stowed.contains(key) {
                c.film.wet = (c.film.wet - 1.0 / 1800.0).max(0.0);
                return true;
            }
            let Some(&attacking) = live.get(key) else {
                return false;
            };
            let Some(&matrix) = transforms.get(key) else {
                return true;
            };
            let PartPose {
                rotation: r,
                translation: offset,
            } = matrix.into();
            let position = r * c.tip + offset;
            c.film
                .advance(tick, attacking, (r, position), drops, settings, || {
                    c.vertices
                        .iter()
                        .map(|v| r * Vec3::from(v.position) + offset)
                        .max_by(|a, b| a.y.total_cmp(&b.y))
                        .unwrap_or(position)
                });
            true
        });
        while self.coatings.len() > COATING_LIMIT {
            let oldest = *self
                .coatings
                .iter()
                .min_by_key(|(_, c)| c.film.hit)
                .unwrap()
                .0;
            self.coatings.remove(&oldest);
        }
    }

    // Visible holsters use different geometry. Keep the film on the original
    // hand model and project it only onto the part submitted for this pose.
    pub(super) fn visible<'a>(
        &'a self,
        game: &Game,
        models: &Models,
        settings: &settings::Blood,
    ) -> BTreeMap<Part, std::borrow::Cow<'a, Coating>> {
        use std::borrow::Cow;
        use tenchu_assets::weapon::kind::{EN, JYUTE};
        let mut visible: BTreeMap<_, _> = self
            .coatings
            .iter()
            .map(|(&key, c)| (key, Cow::Borrowed(c)))
            .collect();
        if visible.is_empty() {
            return visible;
        }
        for &id in &game.roster.order {
            let actor = game.roster.get(id);
            let key = |model, kind| Part::Actor {
                root: actor.root_model,
                model,
                kind,
                inspection: false,
            };
            let mut slots = actor.weapons.each_ref().map(Option::as_ref);
            let holstered = holstered_for_kill(game, models, id);
            if let Some(draw) = holstered {
                draw.swap(&mut slots);
            }
            for (slot, blade) in slots.iter().enumerate().take(4).skip(2) {
                let Some(blade) = blade else {
                    continue;
                };
                let Some(coating) = visible.remove(&key(blade.model, blade.kind)) else {
                    continue;
                };
                let (target, geometry) = if matches!(blade.kind, JYUTE | EN) {
                    // The guard carries both blades as one model on the hip.
                    let Some(pair) = slots[0].filter(|w| w.kind == blade.kind + 1) else {
                        continue;
                    };
                    (
                        key(pair.model, pair.kind),
                        &game.mission.weapons.models[&pair.kind],
                    )
                } else if (holstered.is_some() && actor.imported_weapon_draw.is_none())
                    || crate::sheathing::stowed_mount(actor, slot).is_some()
                {
                    let Some(grip) = game.mission.weapons.grips.get(&blade.kind) else {
                        continue;
                    };
                    (key(blade.model, blade.kind), grip)
                } else {
                    continue;
                };
                if visible.contains_key(&target) {
                    continue;
                }
                let mut vertices = Vec::new();
                render_mesh::append_geometry(
                    &mut vertices,
                    geometry,
                    Matrix::default(),
                    Some(models),
                );
                if let Some((vertices, tip)) = Self::surface(vertices, 1.2, settings) {
                    visible.insert(
                        target,
                        Cow::Owned(Coating {
                            vertices,
                            tip,
                            film: coating.film.clone(),
                        }),
                    );
                }
            }
        }
        visible
    }

    #[cfg(any(not(target_arch = "wasm32"), test))]
    pub fn append(
        &self,
        out: &mut Vec<Vertex>,
        transforms: &BTreeMap<Part, impl Copy + Into<PartPose>>,
        settings: &settings::Blood,
        alpha: f32,
    ) {
        Self::append_visible(self.coatings.iter(), out, transforms, settings, alpha);
    }

    pub(super) fn append_visible<'a>(
        coatings: impl IntoIterator<Item = (&'a Part, &'a Coating)>,
        out: &mut Vec<Vertex>,
        transforms: &BTreeMap<Part, impl Copy + Into<PartPose>>,
        settings: &settings::Blood,
        alpha: f32,
    ) {
        for (key, coating) in coatings {
            let Some(&matrix) = transforms.get(key) else {
                continue;
            };
            let PartPose {
                rotation: r,
                translation: offset,
            } = matrix.into();
            let (amount, wet, flow) = coating.film.sample(settings, alpha);
            out.extend(coating.vertices.iter().map(|v| {
                let normal = Vec3::from(v.normal).normalize_or_zero();
                let tangent = flow - normal * flow.dot(normal);
                let flow = [
                    tangent.x * 0.008 + tangent.z * 0.003,
                    tangent.y * 0.006 + tangent.z * 0.007,
                ];
                Vertex {
                    position: (r * Vec3::from(v.position) + offset).to_array(),
                    normal: (r * normal).normalize_or_zero().to_array(),
                    opacity: amount,
                    color: [v.color[0] - flow[0] * wet, v.color[1] - flow[1] * wet, wet],
                    ..*v
                }
            }));
        }
    }

    pub fn is_empty(&self) -> bool {
        self.coatings.is_empty()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Blood {
    pub(crate) fn step_mounted_weapon(
        &mut self,
        film: &mut WeaponFilm,
        tick: u64,
        attacking: bool,
        rotation: glam::Mat3,
        [base, tip]: [Vec3; 2],
    ) {
        film.advance(
            tick,
            attacking,
            (rotation, tip),
            &mut self.drops,
            &self.settings,
            || {
                if base.y > tip.y { base } else { tip }
            },
        );
    }

    pub(crate) fn weapon_coating(&self, key: Part, alpha: f32) -> Option<(f32, f32, Vec3)> {
        self.weapons
            .coatings
            .get(&key)
            .map(|c| c.film.sample(&self.settings, alpha))
    }

    pub(crate) fn weapon_parts(&self) -> impl Iterator<Item = Part> + '_ {
        self.weapons.parts()
    }

    pub(crate) fn coat_weapon(
        &mut self,
        key: Part,
        matrix: impl Into<PartPose>,
        tick: u64,
        geometry: impl FnOnce() -> Vec<Vertex>,
    ) {
        self.weapons
            .contact(key, matrix, tick, &self.settings, || (geometry(), 0.));
    }

    pub(crate) fn advance_weapons(
        &mut self,
        tick: u64,
        live: &BTreeMap<Part, bool>,
        transforms: &BTreeMap<Part, impl Copy + Into<PartPose>>,
    ) {
        self.weapons.advance(
            tick,
            live,
            &BTreeSet::new(),
            transforms,
            &mut self.drops,
            &self.settings,
        );
    }

    pub(crate) fn append_weapon_blood(
        &self,
        vertices: &mut Vec<Vertex>,
        transforms: &BTreeMap<Part, impl Copy + Into<PartPose>>,
        alpha: f32,
    ) {
        self.weapons
            .append(vertices, transforms, &self.settings, alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coating_preserves_the_original_postcard_field_order() {
        let vertices = Vec::<Vertex>::new();
        let legacy = (
            &vertices,
            Vec3::X,
            Vec3::Y,
            Vec3::Z,
            Vec3::ZERO,
            0.7f32,
            1f32,
            17u64,
        );
        let bytes = postcard::to_allocvec(&legacy).unwrap();
        let coating: Coating = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(coating.tip, Vec3::X);
        assert_eq!(coating.film.previous, Vec3::Y);
        assert_eq!(coating.film.flow, Vec3::Z);
        assert_eq!(coating.film.hit, 17);
        assert_eq!(postcard::to_allocvec(&coating).unwrap(), bytes);
    }

    #[test]
    #[ignore = "requires TENCHU_DISC and TENCHU2_DISC; imported blades accept coatings without staining sheaths or unarmed accessories"]
    fn imported_weapon_contacts_select_blades_for_blood() {
        let assets =
            crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
        let disc =
            crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
        let edition = tenchu_assets::tenchu2::Edition::detect(&disc).unwrap();
        let mut library = appearance::library::Library::load(&assets).unwrap();
        library.load_tenchu2(&disc).unwrap();
        for (name, blades) in [("rikimaru", 1), ("ayame", 2), ("tatumaru", 0)] {
            let mut game = crate::session::Options::default().load(&assets).unwrap();
            for _ in 0..30 {
                game.step(0).unwrap();
            }
            library
                .get(&format!("{}{name}", edition.model_prefix()))
                .unwrap()
                .apply_moveset(&mut game, Default::default())
                .unwrap();
            game.step(tenchu_core::input::SQUARE).unwrap();
            for _ in 0..150 {
                game.step(0).unwrap();
            }
            let graphics = settings::Graphics {
                blood: settings::Blood::modern(),
                ..Default::default()
            };
            let models = Models::build(
                &game.mission,
                &crate::visuals::pack::Pack::default(),
                &graphics,
            )
            .unwrap();
            let player = game.player();
            let parts = player
                .weapons
                .iter()
                .flatten()
                .map(|w| Part::Actor {
                    root: player.root_model,
                    model: w.model,
                    kind: w.kind,
                    inspection: false,
                })
                .collect();
            let transforms = transforms(&game, &models, None, true, &parts);
            let mut weapons = Weapons::default();
            weapons.tick(
                &game,
                &models,
                &transforms,
                &BTreeSet::from([player.id]),
                &mut Vec::new(),
                &graphics.blood,
            );
            assert_eq!(weapons.coatings.len(), blades, "{name}");
            for part in weapons.parts() {
                let Part::Actor { model, .. } = part else {
                    unreachable!()
                };
                assert!(
                    player.weapons[..2]
                        .iter()
                        .flatten()
                        .any(|w| w.model == model && w.imported_contact == Some(true))
                );
            }
        }
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; successful Kunoichi melee hits must coat both weapons with original and replacement artwork"]
    fn kunoichi_hits_stain_both_weapons() {
        use tenchu_assets::weapon::kind::{EN, JYUTE};
        let disc = std::env::var_os("TENCHU_DISC").unwrap();
        let assets =
            tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
                .unwrap();
        for (mission, kind) in [(2, JYUTE), (9, EN)] {
            for artwork in [false, true] {
                let mut game = crate::session::Options {
                    mission,
                    ..Default::default()
                }
                .load(&assets)
                .unwrap();
                game.events = Default::default();
                let guard = *game
                    .roster
                    .order
                    .iter()
                    .find(|&&id| {
                        game.mission.characters[game.roster.get(id).definition].weapon == kind
                    })
                    .unwrap();
                for id in game.roster.order.clone() {
                    if id != guard && id != game.player_id {
                        let _ = game.remove_actor(id);
                    }
                }
                let enemy = game.roster.get(guard);
                let offset = game
                    .math
                    .velocity(enemy.rotation[1], 1300, 0)
                    .map(i32::from);
                game.teleport_player(enemy.position.wrapping_add(offset.into()), true)
                    .unwrap();
                crate::demo::sparring(&mut game, guard).unwrap();
                let hero = game.roster.get_mut(game.player_id);
                hero.invulnerable = false;
                hero.health = 30000;
                let graphics = settings::Graphics {
                    asset_pack: artwork,
                    blood: settings::Blood::modern(),
                    ..Default::default()
                };
                let pack = crate::visuals::pack::Pack::from_env(&game.mission).unwrap();
                let models = Models::build(&game.mission, &pack, &graphics).unwrap();
                let surfaces = Surfaces::new(&render_mesh::stage(
                    &game.mission,
                    &game.math,
                    Some(&models),
                ));
                let mut blood = Blood::default();
                blood.tick(&game, &models, &surfaces, &graphics.blood, None);
                let mut hit = false;
                for _ in 0..900 {
                    game.step(0).unwrap();
                    blood.tick(&game, &models, &surfaces, &graphics.blood, None);
                    if game.player().health < 30000
                        && game
                            .effects
                            .rumble
                            .iter()
                            .any(|r| r.actor == guard && r.action == RumbleAction::Hit)
                    {
                        hit = true;
                        break;
                    }
                }
                assert!(hit, "M{mission}: no successful melee hit");
                let actor = game.roster.get(guard);
                if let Some(path) = std::env::var_os("TENCHU_WEAPON_REVIEW") {
                    let output = std::path::Path::new(&path);
                    std::fs::create_dir_all(output).unwrap();
                    let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
                    let mut captured_models =
                        Models::build(&game.mission, &pack, &graphics).unwrap();
                    review.renderer.bind_models(&mut captured_models);
                    let stage = review.renderer.upload(&render_mesh::stage(
                        &game.mission,
                        &game.math,
                        Some(&captured_models),
                    ));
                    let actors = review.renderer.upload(&render_mesh::characters_presented(
                        &game,
                        Some(&captured_models),
                        true,
                        None,
                    ));
                    let focus =
                        Vec3::from(actor.position.map(|n| n as f32).to_array()) - Vec3::Y * 800.0;
                    for side in [-1, 1] {
                        let camera = Mat4::perspective_rh(0.65, 1280.0 / 720.0, 10.0, 100000.0)
                            * Mat4::look_at_rh(
                                focus + Vec3::new(side as f32 * 2000.0, -600.0, -2400.0),
                                focus,
                                Vec3::NEG_Y,
                            );
                        let effects = review.renderer.upload_effects(blood.geometry(
                            &game,
                            &captured_models,
                            None,
                            None,
                            1.0,
                        ));
                        review
                            .capture(
                                camera,
                                &[&stage, &actors],
                                Some(&effects),
                                artwork,
                                &output.join(format!("m{mission}-{artwork}-{side}.png")),
                            )
                            .unwrap();
                    }
                }
                let coated = blood
                    .weapons
                    .parts()
                    .filter(|part| matches!(part, Part::Actor { root, .. } if *root == actor.root_model))
                    .count();
                assert_eq!(coated, 2, "M{mission}, replacement artwork: {artwork}");
                let root = actor.root_model;
                let guard = game.roster.get_mut(guard);
                guard.weapons.swap(0, 2);
                guard.weapons.swap(1, 3);
                let mut drops = Vec::new();
                blood.weapons.tick(
                    &game,
                    &models,
                    &Default::default(),
                    &Default::default(),
                    &mut drops,
                    &graphics.blood,
                );
                let stowed = blood.weapons.visible(&game, &models, &graphics.blood);
                assert!(
                    stowed.keys().any(
                        |k| matches!(k,Part::Actor{root:r,kind:k,..} if *r==root && *k==kind+1)
                    )
                );
                assert!(drops.is_empty());
            }
        }
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; stow and redraw both heroes' bloodied weapons"]
    fn sheathing_keeps_coating_without_drawing_a_full_sword_on_the_grip() {
        use tenchu_core::{game::sheathing::Settings, ids::ATTR_WEAPON_DRAWN};
        let path = std::env::var_os("TENCHU_DISC").unwrap();
        let assets = crate::startup::open(path.as_ref()).unwrap();
        for character in 0..2 {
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
            crate::sheathing::configure(
                &mut game,
                &assets,
                Settings {
                    enabled: true,
                    ..Default::default()
                },
            )
            .unwrap();
            let graphics = settings::Graphics {
                blood: settings::Blood::modern(),
                ..Default::default()
            };
            let models = Models::build(&game.mission, &Default::default(), &graphics).unwrap();
            let mut weapons = Weapons::default();
            let parts = game.player().weapons[..2]
                .iter()
                .flatten()
                .map(|w| Part::Actor {
                    root: game.player().root_model,
                    model: w.model,
                    kind: w.kind,
                    inspection: false,
                })
                .collect();
            let poses = transforms(&game, &models, None, true, &parts);
            weapons.tick(
                &game,
                &models,
                &poses,
                &BTreeSet::from([game.player_id]),
                &mut Vec::new(),
                &graphics.blood,
            );
            assert_eq!(weapons.coatings.len(), character as usize + 1);
            let drawn: usize = weapons.coatings.values().map(|c| c.vertices.len()).sum();
            for draw in [false, true] {
                for tick in 0..100 {
                    game.roster
                        .get_mut(game.player_id)
                        .sheathing
                        .as_mut()
                        .unwrap()
                        .input(tick == 0);
                    game.step(0).unwrap();
                    let poses = transforms(&game, &models, None, true, &parts);
                    weapons.tick(
                        &game,
                        &models,
                        &poses,
                        &BTreeSet::new(),
                        &mut Vec::new(),
                        &graphics.blood,
                    );
                }
                assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN != 0, draw);
                let shown = weapons.visible(&game, &models, &graphics.blood);
                assert_eq!(shown.len(), character as usize + 1);
                let count: usize = shown.values().map(|c| c.vertices.len()).sum();
                if draw {
                    assert_eq!(count, drawn);
                } else {
                    assert!(count > 0 && count < drawn, "{character}: {count}/{drawn}");
                }
            }
        }
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; six paired kills synchronize blade/body blood, including after rewind; the neck break stays bloodless"]
    fn stealth_blades_and_wounds_wait_for_the_victims_blood() {
        use tenchu_core::{ids::*, input};
        let disc = std::env::var_os("TENCHU_DISC").unwrap();
        let assets =
            tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
                .unwrap();
        for character in 0..2 {
            for direction in 0..3 {
                let mut game = crate::session::Options {
                    character,
                    ..Default::default()
                }
                .load(&assets)
                .unwrap();
                game.events = Default::default();
                let player = game.player_id;
                let victim = *game
                    .roster
                    .order
                    .iter()
                    .find(|&&id| (0x10..0x80).contains(&game.roster.get(id).kind))
                    .unwrap();
                for id in game.roster.order.clone() {
                    if id != player && id != victim {
                        let _ = game.remove_actor(id);
                    }
                }
                let hero = game.roster.get_mut(player);
                hero.rotation = [0; 3];
                hero.status = State::Engage;
                hero.motion.change(
                    MOT_ENGAGE_STANCE,
                    &game.mission.characters[hero.definition].motions,
                    &game.mission.common_motions,
                    &game.mission.clips,
                );
                game.scene.update(hero.root_model, hero.root(&game.math));
                let mut position = game.player().position;
                if direction == 2 {
                    position.x += 700;
                } else {
                    position.z -= 700;
                }
                game.move_actor(
                    victim,
                    position,
                    if direction == 1 { 2048 } else { 0 },
                    false,
                )
                .unwrap();
                let actor = game.roster.get_mut(victim);
                actor.attribute = 0;
                actor.health = actor.max_health;
                actor.inventory.fill(0);
                actor.status = State::Normal;
                actor.motion.change(
                    MOT_NORMAL,
                    &game.mission.characters[actor.definition].motions,
                    &game.mission.common_motions,
                    &game.mission.clips,
                );
                let variant = direction + character * 3;
                let expects_blood = game.mission.death_events[variant as usize]
                    .iter()
                    .any(|event| matches!(event.action, 3 | 4) && event.payload[0] != -1);
                let settings = settings::Blood::modern();
                let graphics = settings::Graphics {
                    blood: settings,
                    ..Default::default()
                };
                let models = Models::build(&game.mission, &Default::default(), &graphics).unwrap();
                let surfaces = Surfaces::new(&render_mesh::stage(
                    &game.mission,
                    &game.math,
                    Some(&models),
                ));
                let mut blood = Blood::default();
                blood.tick(&game, &models, &surfaces, &settings, None);
                let mut bled = false;
                let mut coated = false;
                let mut wounded = false;
                let mut stained = false;
                let mut dripped = false;
                let mut restored: Option<Blood> = None;
                for tick in 0..220 {
                    game.step(if tick == 0 { input::SQUARE } else { 0 })
                        .unwrap();
                    if tick == 0 {
                        assert_eq!(
                            game.roster.get(victim).motion.action,
                            MOT_DEAD_STEALTH_BACK + variant
                        );
                    }
                    bled |= game
                        .effects
                        .active_slots()
                        .iter()
                        .enumerate()
                        .any(|(i, effect)| {
                            matches!(effect, Some(Effect::Blood(b)) if b.gore)
                                && game.effects.gore_sources[i].is_some_and(|source| {
                                    game.roster.get(victim).parts.contains(&source)
                                })
                        });
                    let before = postcard::to_allocvec(&game).unwrap();
                    blood.tick(&game, &models, &surfaces, &settings, None);
                    if tick == 10 {
                        let mut recorder = crate::rewind::Recorder::default();
                        recorder.begin();
                        blood.capture(&mut recorder).unwrap();
                        restored = Some(recorder.finish().unwrap().decode().unwrap());
                    } else if let Some(restored) = &mut restored {
                        restored.tick(&game, &models, &surfaces, &settings, None);
                        assert_eq!(
                            postcard::to_allocvec(&blood).unwrap(),
                            postcard::to_allocvec(restored).unwrap()
                        );
                    }
                    assert_eq!(before, postcard::to_allocvec(&game).unwrap());
                    coated |= !blood.weapons.is_empty();
                    wounded |= !blood.wounds.is_empty();
                    stained |= blood
                        .marks
                        .attached
                        .iter()
                        .any(|(_, mark)| mark.1 == Kind::Body);
                    dripped |= blood.drops.iter().any(|drop| drop.kind != DropKind::Weapon);
                    assert!(
                        bled || blood.weapons.is_empty(),
                        "variant {variant}: blades bloodied before contact on tick {}",
                        game.tick
                    );
                    assert!(
                        bled || blood.drops.iter().all(|drop| drop.kind != DropKind::Weapon),
                        "variant {variant}: early weapon droplets"
                    );
                    assert!(
                        bled || !(wounded || stained || dripped),
                        "variant {variant}: early body blood"
                    );
                }
                assert_eq!(bled, expects_blood);
                assert_eq!(coated, expects_blood, "variant {variant}");
                assert_eq!(wounded, expects_blood, "variant {variant}: wound");
                assert_eq!(stained, expects_blood, "variant {variant}: body stain");
                assert_eq!(dripped, expects_blood, "variant {variant}: dripping");
                assert!(
                    blood.wounds.is_empty(),
                    "wounds must stop dripping after their configured duration"
                );
                assert!(blood.pending_wounds.is_empty());
            }
        }
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; ordinary sword combat coats both heroes and guards, swing shedding exceeds idle drips, and state restoration preserves coating"]
    fn combat_stains_blades_and_swinging_sheds_more_than_idle() {
        use tenchu_core::input;
        let disc = std::env::var_os("TENCHU_DISC").unwrap();
        let assets =
            tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
                .unwrap();
        for character in 0..2 {
            let mut game = crate::session::Options {
                mission: 2,
                character,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            game.events = Default::default();
            for _ in 0..30 {
                game.step(0).unwrap();
            }
            let guard = game
                .roster
                .order
                .iter()
                .copied()
                .find(|&id| {
                    let a = game.roster.get(id);
                    id != game.player_id
                        && a.patrol.is_some()
                        && a.weapons.iter().any(Option::is_some)
                        && a.attribute & tenchu_core::ids::ATTR_CUSTOMAI != 0
                })
                .unwrap();
            let enemy = game.roster.get(guard);
            let offset = game
                .math
                .velocity(enemy.rotation[1], 1300, 0)
                .map(i32::from);
            game.teleport_player(enemy.position.wrapping_add(offset.into()), true)
                .unwrap();
            let delta = game
                .roster
                .get(guard)
                .position
                .wrapping_sub(game.player().position);
            game.roster.get_mut(game.player_id).rotation[1] =
                game.math.atan2(-delta.x, -delta.z).unwrap();
            crate::demo::sparring(&mut game, guard).unwrap();
            game.intelligence.difficulty = tenchu_core::ai::Difficulty::Easy;
            let graphics = settings::Graphics {
                blood: settings::Blood::modern(),
                ..Default::default()
            };
            let pack = crate::visuals::pack::Pack::from_env(&game.mission).unwrap();
            let models = Models::build(&game.mission, &pack, &graphics).unwrap();
            let surfaces = Surfaces::new(&render_mesh::stage(
                &game.mission,
                &game.math,
                Some(&models),
            ));
            let mut blood = Blood::default();
            let mut hits = std::collections::BTreeSet::new();
            for tick in 0u32..900 {
                game.step(if tick.is_multiple_of(45u32) {
                    input::SQUARE
                } else {
                    0
                })
                .unwrap();
                blood.tick(&game, &models, &surfaces, &graphics.blood, None);
                for key in blood.weapons.coatings.keys() {
                    if let Part::Actor { root, .. } = key {
                        hits.insert(*root);
                    }
                }
                if hits.contains(&game.player().root_model)
                    && hits.contains(&game.roster.get(guard).root_model)
                {
                    break;
                }
            }
            assert!(
                hits.contains(&game.player().root_model),
                "hero {character} never stained a blade"
            );
            assert!(
                hits.contains(&game.roster.get(guard).root_model),
                "guard never stained a weapon: {hits:?}"
            );
            for key in blood.weapons.parts() {
                let Part::Actor { root, model, .. } = key else {
                    unreachable!()
                };
                let actor = game
                    .roster
                    .actors
                    .iter()
                    .flatten()
                    .find(|a| a.root_model == root)
                    .unwrap();
                let weapon = actor
                    .weapons
                    .iter()
                    .flatten()
                    .find(|w| w.model == model)
                    .unwrap();
                assert!(
                    !matches!(weapon.kind, 0 | 1),
                    "Blood coated a stowed grip/scabbard"
                );
            }
            let bytes = postcard::to_allocvec(&blood.weapons).unwrap();
            let mut idle: Weapons = postcard::from_bytes(&bytes).unwrap();
            let mut moving = idle.clone();
            let mut restored: Weapons = postcard::from_bytes(&bytes).unwrap();
            let transforms =
                transforms(&game, &models, None, true, &blood.weapons.parts().collect());
            game.effects.rumble.clear();
            for actor in game.roster.actors.iter_mut().flatten() {
                actor.status = State::Attack;
            }
            let (mut idle_drops, mut moving_drops, mut restored_drops) =
                (Vec::new(), Vec::new(), Vec::new());
            for tick in 0..120 {
                game.tick += 1;
                idle.tick(
                    &game,
                    &models,
                    &transforms,
                    &BTreeSet::new(),
                    &mut idle_drops,
                    &graphics.blood,
                );
                let mut swung = transforms.clone();
                for matrix in swung.values_mut() {
                    matrix.translation.x += if tick % 2 == 0 { 140 } else { -140 };
                }
                moving.tick(
                    &game,
                    &models,
                    &swung,
                    &BTreeSet::new(),
                    &mut moving_drops,
                    &graphics.blood,
                );
                restored.tick(
                    &game,
                    &models,
                    &swung,
                    &BTreeSet::new(),
                    &mut restored_drops,
                    &graphics.blood,
                );
            }
            let amount = |w: &Weapons| w.coatings.values().map(|c| c.film.amount).sum::<f32>();
            assert!(amount(&moving) < amount(&idle) * 0.5);
            assert!(moving_drops.len() > idle_drops.len() * 3);
            assert_eq!(
                postcard::to_allocvec(&moving).unwrap(),
                postcard::to_allocvec(&restored).unwrap()
            );
            assert!(moving_drops.len() <= drop_limit(&graphics.blood));
            let mut flowing = idle.clone();
            let flow_settings = settings::Blood {
                weapon_flow: 100,
                weapon_coverage: 140,
                ..graphics.blood
            };
            let mut flow_drops = Vec::new();
            for _ in 0..120 {
                game.tick += 1;
                flowing.tick(
                    &game,
                    &models,
                    &transforms,
                    &BTreeSet::new(),
                    &mut flow_drops,
                    &flow_settings,
                );
            }
            assert!(!flow_drops.is_empty());
            for (part, coating) in &flowing.coatings {
                let matrix = transforms[part];
                let world_flow =
                    rotation(matrix) * (coating.film.flow - idle.coatings[part].film.flow);
                assert!(world_flow.y > 0.0 && world_flow.x.abs() < 0.1 && world_flow.z.abs() < 0.1);
                let bottom = coating
                    .vertices
                    .iter()
                    .map(|v| rotation(matrix) * Vec3::from(v.position) + translation(matrix))
                    .max_by(|a, b| a.y.total_cmp(&b.y))
                    .unwrap();
                if idle.coatings[part].film.amount > 0.08 && idle.coatings[part].film.wet > 0.0 {
                    assert!(
                        flow_drops
                            .iter()
                            .any(|d| d.position.distance(bottom) < 0.01),
                        "wet coating must drip at the lowest edge"
                    );
                }
            }
            let mut wet_vertices = Vec::new();
            flowing.append(&mut wet_vertices, &transforms, &flow_settings, 0.5);
            assert!(wet_vertices.iter().any(|v| v.color[2] > 0.0));
            assert!(
                wet_vertices
                    .iter()
                    .all(|v| v.color.iter().all(|n| n.is_finite()))
            );
            for coating in flowing.coatings.values_mut() {
                coating.film.wet = 0.0;
            }
            let dry = flowing
                .coatings
                .iter()
                .map(|(&key, c)| (key, c.film.flow))
                .collect::<BTreeMap<_, _>>();
            flow_drops.clear();
            game.tick += 60;
            flowing.tick(
                &game,
                &models,
                &transforms,
                &BTreeSet::new(),
                &mut flow_drops,
                &flow_settings,
            );
            assert!(flow_drops.is_empty());
            assert!(
                flowing
                    .coatings
                    .iter()
                    .all(|(key, c)| dry[key] == c.film.flow)
            );
            let mut vertices = Vec::new();
            moving.append(&mut vertices, &transforms, &graphics.blood, 0.5);
            assert!(!vertices.is_empty());
            assert!(
                vertices
                    .iter()
                    .all(|v| v.position.iter().chain(&v.normal).all(|n| n.is_finite()))
            );
        }
    }
}
