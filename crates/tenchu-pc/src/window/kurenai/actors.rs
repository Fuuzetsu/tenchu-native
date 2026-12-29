use super::{geometry::Mesh, gpu::Gpu};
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
    Assets, combat::weapon::Weapons, cutscene::cast::Track, motion::Model, player::Player,
    projection::Projection, skin, world::World,
};

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
enum Key {
    Character(u16),
    Weapon(u16),
    Prop(u32, bool),
}

struct Part {
    base: usize,
    skin: Skin,
}

#[derive(Default)]
pub(super) struct Actors(HashMap<Key, Option<Part>>);

struct Drawing<'a, S> {
    actors: &'a mut Actors,
    gpu: &'a mut Gpu,
    assets: &'a Assets<S>,
    world: &'a World,
    environment: &'a Environment,
    lights: &'a [Light],
    view: Projection,
    mesh: &'a mut Mesh,
}

impl<S: ReadAt> Drawing<'_, S> {
    fn part(&mut self, key: Key) -> Result<Option<&Part>> {
        Ok(match self.actors.0.entry(key) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => {
                let skin = match key {
                    Key::Character(slot) => self.assets.skin(slot)?,
                    Key::Weapon(kind) => self.assets.weapon_skin(kind)?,
                    Key::Prop(id, stage) => {
                        self.assets.prop_skin(self.world.stage.episode, id, stage)?
                    }
                };
                e.insert(skin.map(|mut skin| {
                    let base = self.gpu.upload(&skin.textures);
                    for image in &mut skin.textures {
                        image.rgba = Vec::new();
                    }
                    Part { base, skin }
                }))
            }
        }
        .as_ref())
    }

    fn rigid(&mut self, key: Key, matrix: Mat4, light: &ModelLighting) -> Result<()> {
        self.part(key)?;
        if let Some(part) = &self.actors.0[&key] {
            skin::draw_weapon(&part.skin, matrix, |mat, tri| {
                self.mesh.triangle(part.base, light, mat, tri)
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
        let light =
            self.environment
                .model_lighting(position.into(), model.position.into(), self.lights);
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
                    self.rigid(Key::Prop(def.model, def.stage), matrix, &light)?;
                }
            }
            if !track.visible {
                return Ok(());
            }
        }
        let key = Key::Character(id);
        self.part(key)?;
        let Some(part) = &self.actors.0[&key] else {
            return Ok(());
        };
        if !skin::visible(&part.skin, model, self.view.eye, track.is_some()) {
            return Ok(());
        }
        skin::draw(
            &part.skin,
            model,
            self.view.eye,
            self.view.focal_length,
            |mat, tri| {
                self.mesh.triangle(part.base, &light, mat, tri);
            },
        );
        if let Some(weapons) = weapons {
            for mount in std::iter::once(&weapons.primary).chain(&weapons.secondary) {
                if mount.visible {
                    self.rigid(Key::Weapon(mount.kind), mount.matrix, &light)?;
                }
            }
        }
        Ok(())
    }

    fn player(&mut self, p: &Player, track: Option<&Track>) -> Result<()> {
        self.model(
            p.actor.model_resource,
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
        mesh: &mut Mesh,
        environment: &Environment,
        lights: &[Light],
    ) -> Result<()> {
        let mut drawing = Drawing {
            actors: self,
            gpu,
            assets,
            world,
            environment,
            lights,
            view: world.projection(),
            mesh,
        };
        let cast = world.story.as_ref().map(|s| &s.cast);
        drawing.player(&world.player, cast.map(|c| &c.player).filter(|t| t.active))?;
        if let Some(cast) = cast {
            for actor in cast.members.iter().rev().filter(|a| a.track.active) {
                drawing.model(
                    actor.archive,
                    &actor.model,
                    actor.model.translation,
                    actor.weapons.as_ref(),
                    Some(&actor.track),
                )?;
            }
        }
        if world.mission.game.cutscene_status & 1 == 0 {
            for enemy in world.roster.semimaru.as_deref().into_iter().chain(
                (0..world.roster.slot_count())
                    .rev()
                    .filter_map(|i| world.roster.get(i)),
            ) {
                if !enemy.state.sleep {
                    drawing.player(&enemy.unit, None)?;
                }
            }
        }
        Ok(())
    }
}
