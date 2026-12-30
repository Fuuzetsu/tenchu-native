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
        id: u16,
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
    motion: &'a crate::settings::Motion,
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
    fn part(&mut self, key: Key) -> Result<Option<&Part>> {
        Ok(match self.actors.objects.entry(key) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => {
                let skin = match key {
                    Key::Item(slot, index) => self.assets.legacy_skin(slot, index)?,
                    Key::Weapon(kind) => self.assets.weapon_skin(kind)?,
                    Key::Knuckle => self.assets.weapon_skin(3)?,
                    Key::Prop(id, stage) => {
                        self.assets.prop_skin(self.world.stage.episode, id, stage)?
                    }
                };
                e.insert(skin.map(|mut skin| {
                    let base = self.gpu.upload_world(&skin.textures, &[]);
                    for image in &mut skin.textures {
                        image.rgba = Vec::new();
                    }
                    Part { base, skin }
                }))
            }
        }
        .as_ref())
    }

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
        if let Some(part) = self.part(key)?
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
                    id,
                    model,
                    drawn,
                    owner,
                    light,
                } => self.model(id, model, drawn, owner, light),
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

    fn secondary(&self, model: &Model) -> skin::SecondaryMotion {
        let s = self.motion;
        let mut motion = skin::SecondaryMotion {
            hair: s.hair,
            cloth: s.cloth,
            equipment: s.equipment,
            strength: f32::from(s.strength) / 100.,
            response: f32::from(s.response) / 100.,
            breeze: Vec3::ZERO,
        };
        if s.wind > 0 && s.strength > 0 && (s.hair || s.cloth || s.equipment) {
            let fields = self.world.mission.particles.stage.weather_fields();
            let direction =
                crate::visuals::motion::breeze(f64::from(fields) / 60., model.position * 10.);
            // As for the shared spring, the breeze can contribute a
            // quarter of the allowed travel (a quarter link length).
            motion.breeze = direction * (f32::from(s.wind) / 1600.);
        }
        motion
    }

    fn model(
        &mut self,
        id: u16,
        model: &Model,
        drawn: Option<bool>,
        owner: Option<usize>,
        light: ModelLighting,
    ) {
        // Part 7 is the stowed weapon mesh. Do not change the sequence's
        // own draw flags, which a later item or cutscene can restore.
        let mut alternate;
        let model = if let Some(drawn) = drawn
            && drawn == (model.parts & 0x80 != 0)
        {
            alternate = model.clone();
            alternate.parts ^= 0x80;
            &alternate
        } else {
            model
        };
        let skin = &self.world.display.skins[&id];
        let base = *self
            .actors
            .characters
            .entry(id)
            .or_insert_with(|| self.gpu.upload_world(&skin.textures, &[]));
        let start = (model.render_flags & 0x20000 != 0).then(|| self.mesh.screen_boundary());
        let motion = self.secondary(model);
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
                self.actors
                    .bodies
                    .draw(id, body, (paint, &self.model_view, &light), emit)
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

    fn character(
        &mut self,
        order: (u8, u16),
        id: u16,
        (current, pose): (&'a Model, Option<&'a Model>),
        stage_position: Option<Vec3>,
        weapons: Option<(&Weapons, Option<bool>, Option<usize>)>,
        track: Option<&Track>,
    ) -> Result<()> {
        let model = pose.unwrap_or(current);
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
        let Some(skin) = self.world.display.skins.get(&id) else {
            return Ok(());
        };
        if self.world.mission.game.fade.models_hidden() {
            return Ok(());
        }
        let drawn = weapons.and_then(|(_, drawn, _)| drawn);
        let owner = weapons.and_then(|(_, _, owner)| owner);
        let weapons = weapons.filter(|_| drawn != Some(false)).map(|(w, _, _)| w);
        // The knuckles check lastRequestFrame even if the owner's bounds
        // missed the view. Equal-priority tasks run newest first.
        if !model.skipped_request
            && let Some(pair) =
                weapons.and_then(|w| w.knuckles(model, self.world.mission.game.cutscene_status))
        {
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
                id,
                model,
                drawn,
                owner,
                light,
            },
        ));
        if let Some(weapons) = weapons {
            let sources = self.sources(model.weapon_lights, material, point);
            for mount in weapons
                .secondary
                .iter()
                .chain(std::iter::once(&weapons.primary))
            {
                if mount.visible || drawn == Some(true) {
                    let matrix = pose.map_or(mount.matrix, |m| mount.matrix_for(m));
                    let origin = matrix.w_axis.truncate().into();
                    let mut light = ModelLighting::points(material.ambient, origin, sources);
                    if let Some(key) = &key {
                        key.apply(&mut light);
                    }
                    self.request(
                        RigidGroup::Mounted,
                        Key::Weapon(mount.kind),
                        matrix,
                        light,
                        [1.; 4],
                        owner
                            .zip(self.blades)
                            .and_then(|(owner, blades)| blades.sample(self.blood, owner, mount)),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn player(
        &mut self,
        order: (u8, u16),
        p: &'a Player,
        track: Option<&Track>,
        pose: Option<&'a Model>,
    ) -> Result<()> {
        self.character(
            order,
            self.world.display.archive(p.actor.model_resource),
            (&p.model, pose),
            Some(p.actor.stage_position),
            Some((
                &p.weapons,
                self.world
                    .mission
                    .weapon_override(p)
                    .filter(|_| track.is_none()),
                track.is_none().then_some(p.actor.id),
            )),
            track,
        )
    }
}

impl Actors {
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
        (view, viewer, depth, preview): (Projection, Vec3, f32, bool),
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
            let mut lights = super::model_lights(world).into_owned();
            lights.extend(extra);
            lights
        });
        self.bodies.configure(options.detail);
        self.shadows.clear();
        if options.shadows {
            world.draw_shadows_with(
                view,
                |actor| poses.model(actor),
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
            world.objects.cloth.draw(&environment.cloth, |i, mat, tri| {
                mesh.model_triangle(
                    &model_view,
                    self.cloth[i],
                    &light,
                    mat,
                    tri,
                    Default::default(),
                )
            });
        }
        let mut drawing = Drawing {
            queue: Vec::new(),
            margin: options.aspect(world).margin(),
            grapple: world.data.items.world[0]
                .legacy
                .filter(|_| options.grapple)
                .map(|(slot, index)| Key::Item(slot, index)),
            motion: &options.motion,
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
        let distant = preview && options.distant_doors;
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
        let cast = world.story.as_ref().map(|s| &s.cast);
        for (order, actor) in world.skin_requests() {
            let pose = poses.model(actor);
            match actor {
                SkinActor::Player => {
                    drawing.player(
                        order,
                        &world.player,
                        cast.map(|c| &c.player).filter(|t| t.active),
                        pose,
                    )?;
                }
                SkinActor::Member(index) => {
                    let actor = &cast.unwrap().members[index];
                    drawing.character(
                        order,
                        actor.archive,
                        (&actor.model, None),
                        None,
                        actor.weapons.as_ref().map(|w| (w, None, None)),
                        Some(&actor.track),
                    )?;
                }
                SkinActor::Spy => {
                    let model = &world.objects.spy.as_deref().unwrap().model;
                    drawing.character(
                        order,
                        tenchu_kurenai::objects::Spy::RESOURCE,
                        (model, pose),
                        None,
                        None,
                        None,
                    )?;
                }
                SkinActor::Animal(index) => {
                    let (slot, model) = world.animals.model(index).unwrap();
                    drawing.character(order, slot, (model, pose), None, None, None)?;
                }
                SkinActor::Partner => {
                    let p = world.partner.as_deref().unwrap();
                    drawing.character(
                        order,
                        p.archive(),
                        (&p.player.model, pose),
                        Some(p.player.actor.stage_position),
                        Some((
                            &p.player.weapons,
                            world.mission.weapon_override(&p.player),
                            Some(p.player.actor.id),
                        )),
                        None,
                    )?;
                }
                SkinActor::Enemy(slot) => {
                    drawing.player(order, &world.roster.get(slot).unwrap().unit, None, pose)?
                }
                SkinActor::Semimaru => drawing.player(
                    order,
                    &world.roster.semimaru.as_deref().unwrap().unit,
                    None,
                    pose,
                )?,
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
