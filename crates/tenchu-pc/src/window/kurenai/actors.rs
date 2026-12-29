use super::{geometry::Mesh, gpu::Gpu, materials::Materials};
use glam::{Mat4, Vec3};
use std::collections::{HashMap, hash_map::Entry};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        scenery::{Environment, Light, ModelLighting},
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
    skin,
    world::{SkinActor, World},
};

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
enum Key {
    Weapon(u16),
    Knuckle,
    Item(u16, u16),
    Prop(u32, bool),
}

struct Part {
    base: usize,
    skin: Skin,
}

#[derive(Default)]
pub(super) struct Actors {
    pub shadows: Mesh,
    pub camouflage: Vec<std::ops::Range<usize>>,
    objects: HashMap<Key, Option<Part>>,
    characters: HashMap<u16, usize>,
    cloth: Vec<usize>,
}

struct Drawing<'a, S> {
    actors: &'a mut Actors,
    gpu: &'a mut Gpu,
    assets: &'a Assets<S>,
    world: &'a World,
    environment: &'a Environment,
    lights: &'a [Light],
    view: Projection,
    mesh: &'a mut Mesh,
    materials: &'a mut Materials,
}

impl<S: ReadAt> Drawing<'_, S> {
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

    fn rigid(
        &mut self,
        key: Key,
        matrix: Mat4,
        light: &ModelLighting,
        tint: [f32; 4],
    ) -> Result<()> {
        self.part(key)?;
        if let Some(part) = &self.actors.objects[&key] {
            let blade = (part.skin.texture_slots > 1
                && matches!(key,Key::Weapon(kind) if kind!=13))
            .then(|| {
                self.materials.weapon(
                    self.gpu,
                    part.base + 1,
                    self.world.mission.random.weapon_x(),
                    self.world.display.highlight,
                )
            });
            skin::draw_weapon(&part.skin, matrix, |mut mat, mut tri| {
                mat.blend |= tint[3] < 1.;
                if tint != [1.; 4] {
                    for vertex in &mut tri {
                        for (channel, factor) in vertex.color.iter_mut().zip(tint) {
                            *channel *= factor;
                        }
                    }
                }
                let mut base = part.base;
                if let Some(image) = blade
                    && mat.texture == Some(1)
                {
                    base = image;
                    mat.texture = Some(0);
                }
                self.mesh.triangle(base, light, mat, tri)
            });
        }
        Ok(())
    }

    fn model(
        &mut self,
        id: u16,
        model: &Model,
        position: Vec3,
        weapons: Option<&Weapons>,
        track: Option<&Track>,
    ) -> Result<()> {
        let light = if let Some((track, story)) = track.zip(self.world.story.as_ref()) {
            let point = model.position.into();
            story
                .director
                .playback
                .screen
                .material(track, self.environment)
                .model_lighting(point, point, self.lights)
        } else {
            self.environment
                .model_lighting(position.into(), model.position.into(), self.lights)
        };
        if let Some(track) = track {
            for prop in track
                .props
                .fixed
                .iter()
                .chain(&track.props.attached)
                .flatten()
            {
                let def = prop.definition;
                if let Some(matrix) = skin::prop_matrix(prop, model) {
                    self.rigid(Key::Prop(def.model, def.stage), matrix, &light, [1.; 4])?;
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
        if !skin::visible(skin, model, self.view.eye, track.is_some()) {
            return Ok(());
        }
        let base = *self
            .actors
            .characters
            .entry(id)
            .or_insert_with(|| self.gpu.upload_world(&skin.textures, &[]));
        let mut actor_light = light;
        actor_light.ambient = model.ambient_color;
        let start = (model.render_flags & 0x20000 != 0).then(|| self.mesh.screen_boundary());
        skin::draw(
            skin,
            model,
            self.view.eye,
            self.view.focal_length,
            |mat, tri| {
                self.mesh.triangle(base, &actor_light, mat, tri);
            },
        );
        if let Some(start) = start {
            let end = self.mesh.screen_boundary();
            if start != end {
                self.actors.camouflage.push(start..end);
            }
        }
        if let Some(weapons) = weapons {
            for mount in std::iter::once(&weapons.primary).chain(&weapons.secondary) {
                if mount.visible {
                    self.rigid(Key::Weapon(mount.kind), mount.matrix, &light, [1.; 4])?;
                }
            }
            if let Some(pair) = weapons.knuckles(model, self.world.mission.game.cutscene_status) {
                for matrix in pair {
                    self.rigid(Key::Knuckle, matrix, &light, [1.; 4])?;
                }
            }
        }
        Ok(())
    }

    fn player(&mut self, p: &Player, track: Option<&Track>) -> Result<()> {
        self.model(
            self.world.display.archive(p.actor.model_resource),
            &p.model,
            p.actor.stage_position,
            Some(&p.weapons),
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
        (mesh, materials): (&mut Mesh, &mut Materials),
        (view, viewer): (Projection, Vec3),
        options: &super::Options,
    ) -> Result<()> {
        let environment = &world.display.environment;
        let mut lights = super::model_lights(world);
        if let Some(light) = options.debug_light {
            lights.to_mut().push(light);
        }
        let lights = lights.as_ref();
        self.shadows.clear();
        if options.shadows {
            world.draw_shadows(view, |operation, triangle| {
                self.shadows.shadow(operation, triangle)
            });
        }
        self.camouflage.clear();
        if self.cloth.is_empty() {
            self.cloth.extend(
                environment
                    .cloth
                    .iter()
                    .map(|entry| gpu.upload(std::slice::from_ref(&entry.texture))),
            );
        }
        if !self.cloth.is_empty() {
            let eye = view.eye.to_array();
            // _modelDataDisplayCloth uses lights 0, 0, 1 at the eye.
            let light = environment.material(false).model_lighting(eye, eye, &[]);
            world.objects.cloth.draw(&environment.cloth, |i, mat, tri| {
                mesh.triangle(self.cloth[i], &light, mat, tri)
            });
        }
        let mut drawing = Drawing {
            actors: self,
            gpu,
            assets,
            world,
            environment,
            lights,
            view,
            mesh,
            materials,
        };
        for instance in &world.objects.models {
            let origin = instance.matrix.w_axis.truncate().to_array();
            let light = environment.model_lighting(origin, origin, lights);
            drawing.rigid(
                Key::Prop(instance.model, true),
                instance.matrix,
                &light,
                [1., 1., 1., instance.alpha],
            )?;
        }
        for item in world.item_models(view.eye, viewer) {
            let origin = item.matrix.w_axis.truncate().to_array();
            let light = environment.model_lighting(origin, origin, lights);
            drawing.rigid(
                Key::Item(item.slot, item.index),
                item.matrix,
                &light,
                item.color,
            )?;
        }
        let cast = world.story.as_ref().map(|s| &s.cast);
        for actor in world.skin_order() {
            match actor {
                SkinActor::Player => {
                    drawing.player(&world.player, cast.map(|c| &c.player).filter(|t| t.active))?;
                }
                SkinActor::Member(index) => {
                    let actor = &cast.unwrap().members[index];
                    drawing.model(
                        actor.archive,
                        &actor.model,
                        actor.model.translation,
                        actor.weapons.as_ref(),
                        Some(&actor.track),
                    )?;
                }
                SkinActor::Spy => {
                    let model = &world.objects.spy.as_deref().unwrap().model;
                    drawing.model(
                        tenchu_kurenai::objects::Spy::RESOURCE,
                        model,
                        model.translation,
                        None,
                        None,
                    )?;
                }
                SkinActor::Animal(index) => {
                    let (slot, model) = world.animals.model(index).unwrap();
                    drawing.model(slot, model, model.translation, None, None)?;
                }
                SkinActor::Partner => {
                    let p = world.partner.as_deref().unwrap();
                    drawing.model(
                        p.archive(),
                        &p.player.model,
                        p.player.actor.stage_position,
                        Some(&p.player.weapons),
                        None,
                    )?;
                }
                SkinActor::Enemy(slot) => {
                    drawing.player(&world.roster.get(slot).unwrap().unit, None)?
                }
                SkinActor::Semimaru => {
                    drawing.player(&world.roster.semimaru.as_deref().unwrap().unit, None)?
                }
            }
        }
        Ok(())
    }
}
