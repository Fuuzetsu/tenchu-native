#[path = "actor_request.rs"]
mod actor_request;
use actor_request::{Character, with_sheath};

#[path = "hook.rs"]
mod hook;

use super::{
    geometry::Mesh,
    gpu::Gpu,
    materials::Materials,
    spray::{Blades, Marks, Paint, Sample, Spray},
};
use glam::{Mat4, Vec3};
use std::collections::{HashMap, hash_map::Entry};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        scenery::{Environment, Light, Material, ModelLighting},
        skin::Skin,
    },
};
use tenchu_kurenai::{
    Assets,
    combat::weapon::Weapons,
    cutscene::cast::Track,
    motion::Model,
    particles::render::Room,
    player::Player,
    projection::Projection,
    skin::{self, RigidGroup},
    world::{SkinActor, World},
};

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
enum Key {
    Weapon(u16),
    Knuckle,
    Item(u16, u16),
    Prop(u32, bool),
}

/// Slot 77's second page also covers gloves, a bowstring and metal
/// fittings. Only these models use it for the blade or projecting tips.
pub(super) fn blade(kind: u16, texture: Option<usize>) -> bool {
    texture == Some(1)
        && matches!(kind, 1 | 2 | 4 | 7..=11 | 14 | 15 | 17..=19 | 21..=23 | 33 | 34 | 36)
}

struct Part {
    base: usize,
    skin: Skin,
}

#[derive(Default)]
pub(super) struct Actors {
    pub shadows: Mesh,
    /// First group-4 batch. Earlier stage objects receive the shadow mask.
    pub group4: usize,
    pub camouflage: Vec<std::ops::Range<usize>>,
    objects: HashMap<Key, Option<Part>>,
    hook: Option<hook::Head>,
    bodies: super::body::Bodies,
    paint: Paint,
    characters: HashMap<u16, usize>,
    cloth: Vec<usize>,
}

enum Packet<'a> {
    Skin {
        skin: &'a Skin,
        model: &'a Model,
        drawn: Option<bool>,
        owner: Option<usize>,
        light: ModelLighting,
    },
    Rigid {
        key: Key,
        matrix: Mat4,
        light: ModelLighting,
        tint: [f32; 4],
        coating: Option<Sample>,
    },
}

struct Drawing<'a, S> {
    queue: Vec<((u8, u16), Packet<'a>)>,
    margin: f32,
    grapple: Option<Key>,
    weapon_models: [Option<u16>; 2],
    motion: &'a crate::settings::Motion,
    springs: &'a super::super::pack_motion::Frame,
    blood: &'a crate::settings::Blood,
    blades: Option<&'a Blades>,
    wounds: Option<&'a Marks>,
    actors: &'a mut Actors,
    gpu: &'a mut Gpu,
    assets: &'a Assets<S>,
    world: &'a World,
    environment: &'a Environment,
    adjusted_lights: Option<&'a [Light]>,
    sky: Option<super::sky::ActorSky<'a>>,
    view: Projection,
    model_view: skin::ModelView,
    mesh: &'a mut Mesh,
    materials: &'a mut Materials,
}

impl<'a, S: ReadAt> Drawing<'a, S> {
    fn request(
        &mut self,
        group: RigidGroup,
        key: Key,
        matrix: Mat4,
        light: ModelLighting,
        tint: [f32; 4],
        coating: Option<Sample>,
    ) -> Result<()> {
        let view = self.view;
        let margin = self.margin;
        let paused = self.world.mission.game.paused;
        if let Some(part) =
            self.actors
                .part(self.gpu, self.assets, self.world.stage.episode, key)?
            && let Some(order) = group.request(&part.skin, matrix, &view, margin, paused)
        {
            self.queue.push((
                order,
                Packet::Rigid {
                    key,
                    matrix,
                    light,
                    tint,
                    coating,
                },
            ));
        }
        Ok(())
    }

    fn display(&mut self) {
        self.queue.sort_by_key(|(order, _)| *order);
        let mut group4 = None;
        for ((group, _), packet) in std::mem::take(&mut self.queue) {
            if group4.is_none() && group >= 4 {
                group4 = Some(self.mesh.screen_boundary());
            }
            match packet {
                Packet::Skin {
                    skin,
                    model,
                    drawn,
                    owner,
                    light,
                } => self.model(skin, model, drawn, owner, light),
                Packet::Rigid {
                    key,
                    matrix,
                    light,
                    tint,
                    coating,
                } => self.rigid(key, matrix, &light, tint, coating),
            }
        }
        self.actors.group4 = group4.unwrap_or_else(|| self.mesh.screen_boundary());
    }

    fn rigid(
        &mut self,
        key: Key,
        matrix: Mat4,
        light: &ModelLighting,
        tint: [f32; 4],
        coating: Option<Sample>,
    ) {
        if let Some(part) = &self.actors.objects[&key] {
            let highlight = (part.skin.texture_slots > 1
                && matches!(key,Key::Weapon(kind) if kind!=13))
            .then(|| {
                self.materials.weapon(
                    self.gpu,
                    part.base + 1,
                    self.world.mission.random.weapon_x(),
                    self.world.display.highlight,
                )
            });
            let finish = super::gpu::coats(&mut self.mesh.coatings, matrix, coating, self.blood);
            let emit = |mut mat: skin::Material, mut tri: [skin::Vertex; 3]| {
                mat.blend |= tint[3] < 1.;
                if tint != [1.; 4] {
                    for vertex in &mut tri {
                        for (channel, factor) in vertex.color.iter_mut().zip(tint) {
                            *channel *= factor;
                        }
                    }
                }
                let metal = matches!(key, Key::Weapon(kind) if blade(kind, mat.texture));
                let mut base = part.base;
                if let Some(image) = highlight
                    && mat.texture == Some(1)
                {
                    base = image;
                    mat.texture = Some(0);
                }
                self.mesh.model_triangle(
                    &self.model_view,
                    base,
                    light,
                    mat,
                    tri,
                    finish[usize::from(metal)],
                )
            };
            if self.grapple == Some(key) {
                let head = self
                    .actors
                    .hook
                    .get_or_insert_with(|| hook::Head::new(&part.skin));
                if !head.is_empty() {
                    head.draw(matrix, emit);
                    return;
                }
            }
            self.model_view.draw_object(&part.skin, matrix, emit);
        }
    }

    fn model(
        &mut self,
        skin: &Skin,
        model: &Model,
        drawn: Option<bool>,
        owner: Option<usize>,
        light: ModelLighting,
    ) {
        let pose = with_sheath(model, drawn);
        let model = pose.as_ref();
        let id = skin.resource;
        let base = *self
            .actors
            .characters
            .entry(id)
            .or_insert_with(|| self.gpu.upload_world(&skin.textures, &[]));
        let start = (model.render_flags & 0x20000 != 0).then(|| self.mesh.screen_boundary());
        let motion = secondary(self.world, self.motion, model);
        let paint = &mut self.actors.paint;
        paint.prepare(
            self.wounds,
            owner.filter(|_| start.is_none()),
            id,
            self.blood,
        );
        self.model_view.draw_with_body(
            skin,
            model,
            motion,
            |body, emit| {
                self.actors.bodies.draw(
                    id,
                    body,
                    (owner, self.springs),
                    (paint, &self.model_view, &light),
                    emit,
                )
            },
            |mat, tri| {
                self.mesh.model_triangle(
                    &self.model_view,
                    base,
                    &light,
                    mat,
                    tri,
                    Default::default(),
                );
            },
        );
        if paint.active() {
            paint.submit(self.mesh);
        }
        if let Some(start) = start {
            let end = self.mesh.screen_boundary();
            if start != end {
                self.actors.camouflage.push(start..end);
            }
        }
    }

    fn sources(&self, slots: [u8; 2], material: Material, point: [f32; 3]) -> [Light; 3] {
        if let Some(lights) = self.adjusted_lights {
            return material.model_lights(point, lights);
        }
        let [a, b] = slots.map(|slot| self.world.light_slot(slot).unwrap_or(Light::FALLBACK));
        [a, b, material.light]
    }

    fn character(&mut self, order: (u8, u16), actor: Character<'a>) -> Result<()> {
        let Character {
            model,
            skin,
            track,
            drawn,
            owner,
            stage_position,
            ..
        } = actor;
        if let Some(track) = track {
            for prop in track.props.models() {
                let def = prop.definition;
                if let Some(matrix) = skin::prop_matrix(prop, model) {
                    self.request(
                        RigidGroup::Scene,
                        Key::Prop(def.model, def.stage),
                        matrix,
                        ModelLighting::default(),
                        [1.; 4],
                        None,
                    )?;
                }
            }
            if !track.visible {
                return Ok(());
            }
        }
        let Some(skin) = skin else {
            return Ok(());
        };
        if self.world.mission.game.fade.models_hidden() {
            return Ok(());
        }
        // The knuckles check lastRequestFrame even if the owner's bounds
        // missed the view. Equal-priority tasks run newest first.
        if let Some(pair) = actor.knuckles(self.world.mission.game.cutscene_status) {
            for matrix in pair.into_iter().rev() {
                let light = self
                    .environment
                    .material(false)
                    .item_lighting(matrix.w_axis.truncate().into(), None);
                self.request(
                    RigidGroup::Mounted,
                    Key::Knuckle,
                    matrix,
                    light,
                    [1.; 4],
                    None,
                )?;
            }
        }
        if !skin::visible(skin, model, self.view.eye, track.is_some())
            || (track.is_none()
                && !skin::intersects_view(&self.view, model.world_bounds, self.margin))
        {
            return Ok(());
        }
        let material = if let Some((track, story)) = track.zip(self.world.story.as_ref()) {
            story
                .director
                .playback
                .screen
                .material(track, self.environment)
        } else if let Some(position) = stage_position {
            self.environment.lighting(position.into())
        } else {
            self.environment.material(false)
        };
        let point = model.position.into();
        let sources = self.sources(model.nearest_lights, material, point);
        let mut light = ModelLighting::from_lights(model.ambient_color, point, sources);
        let key = self.sky.as_ref().and_then(|sky| {
            sky.key(
                self.world,
                model.world_bounds,
                material != self.environment.material(false),
            )
        });
        if let Some(key) = &key {
            key.apply(&mut light);
        }
        self.queue.push((
            order,
            Packet::Skin {
                skin,
                model,
                drawn,
                owner,
                light,
            },
        ));
        let mut sources = None;
        for (mount, kind, matrix) in actor.mounts(self.world, self.weapon_models) {
            let sources =
                *sources.get_or_insert_with(|| self.sources(model.weapon_lights, material, point));
            let origin = matrix.w_axis.truncate().into();
            let mut light = ModelLighting::points(material.ambient, origin, sources);
            if let Some(key) = &key {
                key.apply(&mut light);
            }
            self.request(
                RigidGroup::Mounted,
                Key::Weapon(kind),
                matrix,
                light,
                [1.; 4],
                owner
                    .zip(self.blades)
                    .and_then(|(owner, blades)| blades.sample(self.blood, owner, mount)),
            )?;
        }
        Ok(())
    }
}

pub(in crate::window::kurenai) fn visit_bodies(
    world: &World,
    wardrobe: &super::super::wardrobe::Wardrobe,
    mut submit: impl FnMut(usize, &Skin, &Model),
) {
    let poses = Default::default();
    world.visit_skins(|actor, _, model| {
        if !model.skipped_request && model.render_flags & 0x3000 == 0 {
            let character = Character::request(world, &poses, actor);
            if let (Some(owner), Some(skin)) = (character.owner, character.skin) {
                submit(owner, wardrobe.skin(owner).unwrap_or(skin), model);
            }
        }
    });
}

fn secondary(world: &World, s: &crate::settings::Motion, model: &Model) -> skin::SecondaryMotion {
    let mut motion = skin::SecondaryMotion {
        hair: s.hair,
        cloth: s.cloth,
        equipment: s.equipment,
        strength: f32::from(s.strength) / 100.,
        response: f32::from(s.response) / 100.,
        breeze: Vec3::ZERO,
    };
    if s.wind > 0 && s.strength > 0 && (s.hair || s.cloth || s.equipment) {
        let fields = world.mission.particles.stage.weather_fields();
        let direction =
            crate::visuals::motion::breeze(f64::from(fields) / 60., model.position * 10.);
        // As for the shared spring, the breeze can contribute a
        // quarter of the allowed travel (a quarter link length).
        motion.breeze = direction * (f32::from(s.wind) / 1600.);
    }
    motion
}

impl Actors {
    fn part(
        &mut self,
        gpu: &mut Gpu,
        assets: &Assets<impl ReadAt>,
        episode: u8,
        key: Key,
    ) -> Result<Option<&Part>> {
        Ok(match self.objects.entry(key) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => {
                let skin = match key {
                    Key::Item(slot, index) => assets.legacy_skin(slot, index)?,
                    Key::Weapon(kind) => assets.weapon_skin(kind)?,
                    Key::Knuckle => assets.weapon_skin(3)?,
                    Key::Prop(id, stage) => assets.prop_skin(episode, id, stage)?,
                };
                e.insert(skin.map(|mut skin| {
                    let base = gpu.upload_world(&skin.textures, &[]);
                    for image in &mut skin.textures {
                        image.rgba = Vec::new();
                    }
                    Part { base, skin }
                }))
            }
        }
        .as_ref())
    }

    pub fn cast(
        &mut self,
        gpu: &mut Gpu,
        assets: &Assets<impl ReadAt>,
        world: &World,
        poses: &super::super::interpolation::Poses,
        (mesh, light): (&mut Mesh, Light),
        options: &super::Options,
    ) -> Result<()> {
        if world.mission.game.fade.models_hidden() {
            return Ok(());
        }
        let eye = Vec3::from(light.position);
        let mut emit = |base, mut material: skin::Material, triangle| {
            material.lit = false;
            mesh.triangle(
                base,
                &ModelLighting::default(),
                material,
                triangle,
                Default::default(),
            );
        };
        for (_, actor) in world.skin_requests() {
            let request = Character::request(world, poses, actor);
            let model = request.model;
            let Some(skin) = request.skin else {
                continue;
            };
            if request.track.is_some_and(|t| !t.visible)
                || model.skipped_request
                || model.render_flags & 0x23000 != 0
                || model.position.distance_squared(eye) > (light.radius + 400.).powi(2)
            {
                continue;
            }
            let base = *self
                .characters
                .entry(skin.resource)
                .or_insert_with(|| gpu.upload_world(&skin.textures, &[]));
            let pose = with_sheath(model, request.drawn);
            skin::draw_with_motion(
                skin,
                &pose,
                eye,
                450.,
                secondary(world, &options.motion, model),
                |mat, tri| emit(base, mat, tri),
            );
            let knuckles = request
                .knuckles(world.mission.game.cutscene_status)
                .into_iter()
                .flatten()
                .map(|matrix| (Key::Knuckle, matrix));
            let mounts = request
                .mounts(world, options.weapon_models)
                .map(|(_, kind, matrix)| (Key::Weapon(kind), matrix));
            for (key, matrix) in knuckles.chain(mounts) {
                if let Some(part) = self.part(gpu, assets, world.stage.episode, key)? {
                    skin::draw_weapon(&part.skin, matrix, |mat, tri| emit(part.base, mat, tri));
                }
            }
        }
        Ok(())
    }

    pub fn draw(
        &mut self,
        gpu: &mut Gpu,
        assets: &Assets<impl ReadAt>,
        world: &World,
        (mesh, materials, poses, sky, spray): (
            &mut Mesh,
            &mut Materials,
            &super::super::interpolation::Poses,
            Option<super::sky::ActorSky<'_>>,
            Option<&Spray>,
        ),
        (view, viewer, depth, room): (Projection, Vec3, f32, Room),
        options: &super::Options,
    ) -> Result<()> {
        let environment = &world.display.environment;
        let model_view = skin::ModelView::new(&view, depth);
        let mut extra = options
            .debug_light
            .into_iter()
            .chain(
                (options.effects.gunfire && options.shading)
                    .then(|| super::impacts::lights(world))
                    .into_iter()
                    .flatten(),
            )
            .peekable();
        let adjusted = extra.peek().is_some().then(|| {
            let mut lights = super::room_lights(world, options.split(world))
                .0
                .into_owned();
            lights.extend(extra);
            lights
        });
        self.bodies.configure(options.detail);
        self.shadows.clear();
        let visible = |actor| room.includes(world, actor);
        if options.shadows {
            world.draw_shadows_with(
                view,
                visible,
                |actor| (poses.model(actor), poses.replacement(actor)),
                |operation, triangle| self.shadows.shadow(operation, triangle),
            );
        }
        self.camouflage.clear();
        if self.cloth.is_empty() {
            self.cloth.extend(
                environment
                    .cloth
                    .iter()
                    .map(|entry| gpu.upload_world(std::slice::from_ref(&entry.texture), &[])),
            );
        }
        if !self.cloth.is_empty() {
            let eye = view.eye.to_array();
            // _modelDataDisplayCloth uses lights 0, 0, 1 at the eye.
            let light = environment.material(false).model_lighting(eye, eye, &[]);
            world.objects.cloth.draw_in(
                &environment.cloth,
                room.stage_areas(world),
                |i, mat, tri| {
                    mesh.model_triangle(
                        &model_view,
                        self.cloth[i],
                        &light,
                        mat,
                        tri,
                        Default::default(),
                    )
                },
            );
        }
        let mut drawing = Drawing {
            queue: Vec::new(),
            margin: options.aspect(world).margin(),
            grapple: world.data.items.world[0]
                .legacy
                .filter(|_| options.grapple)
                .map(|(slot, index)| Key::Item(slot, index)),
            weapon_models: options.weapon_models,
            motion: &options.motion,
            springs: &poses.springs,
            blood: &options.blood,
            blades: spray
                .filter(|_| options.blood.weapons && options.blood.amount > 0)
                .map(|s| &s.blades),
            wounds: spray
                .filter(|_| options.blood.model_stains && options.blood.amount > 0)
                .map(|s| &s.bodies),
            actors: self,
            gpu,
            assets,
            world,
            environment,
            adjusted_lights: adjusted.as_deref(),
            sky,
            view,
            model_view,
            mesh,
            materials,
        };
        let distant = room.preview && options.distant_doors;
        for instance in world
            .objects
            .display_models(&world.stage, &world.mission, distant)
        {
            drawing.request(
                RigidGroup::Stage,
                Key::Prop(instance.model, true),
                instance.matrix,
                ModelLighting::default(),
                [1., 1., 1., instance.alpha],
                None,
            )?;
        }
        for (order, actor) in world.skin_requests() {
            if visible(actor) {
                drawing.character(order, Character::request(world, poses, actor))?;
            }
        }
        for item in world.item_models(view.eye, viewer) {
            let matrix = poses.item(item);
            let origin = matrix.w_axis.truncate().to_array();
            let light = environment
                .material(false)
                .item_lighting(origin, item.extra_light);
            drawing.request(
                if item.mounted {
                    RigidGroup::Mounted
                } else {
                    RigidGroup::Item
                },
                Key::Item(item.slot, item.index),
                matrix,
                light,
                item.color,
                None,
            )?;
        }
        drawing.display();
        Ok(())
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_actor_submission() -> Result<()> {
    use super::{Graphics, Hero, Mission, Save, Scene};
    use tenchu_kurenai::{items::Item, player::View};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut world = save
        .loadout(Hero::Rin)
        .load_world(&assets, 0, Mission::new(0, 1), &save)?;
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    for _ in 0..8 {
        world.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    world.mission.game.hidden = false;
    world.mission.game.fade.alpha = 0.;
    // Insert colored rice before a dropped sword. The shared weapon
    // resource sorts ahead of general items regardless of creation order.
    let position = world.player.actor.position;
    for code in [0x2718, 0x2764] {
        let mut item = Item::default();
        item.code = code;
        item.body.position = position;
        item.visible = true;
        world.mission.items.items.push(item);
    }
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    graphics.options.camera = Some(View {
        eye: position + Vec3::new(-300., -250., 0.),
        target: position - Vec3::Y * 80.,
        ..Default::default()
    });
    graphics.options.focal = 450.;
    let target = graphics.gpu.capture_target([323, 243]);
    let seed = world.mission.random;
    for cloaked in [false, true] {
        if cloaked {
            world.player.model.render_flags |= 0x20000;
        }
        graphics.draw(&assets, &world, &target)?;
        let Scene::Stage(stage) = &graphics.scene else {
            unreachable!()
        };
        let find = |base: usize, skin: &Skin| {
            let pages = base..base + skin.textures.len();
            graphics
                .frame
                .batches
                .iter()
                .position(|b| pages.contains(&b.image))
                .unwrap()
        };
        let actors = &stage.actors;
        let archive = world.display.archive(world.player.actor.model_resource);
        let hero = find(actors.characters[&archive], &world.display.skins[&archive]);
        let item = |code: usize| {
            let (slot, index) = world.data.items.world[code - 0x2710].legacy.unwrap();
            let part = actors.objects[&Key::Item(slot, index)].as_ref().unwrap();
            find(part.base, &part.skin)
        };
        let (sword, rice) = (item(0x2764), item(0x2718));
        assert!(sword < rice);
        assert!(if cloaked { rice < hero } else { hero < sword });
    }
    assert_eq!(world.mission.random, seed);
    Ok(())
}
