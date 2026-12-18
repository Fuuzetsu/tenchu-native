use super::{Actions, Animal, Animals, Kind, Players, Random, Vec3, wrap};
use crate::{
    collision::Stage,
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::animals::Animals as Routes};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    positions: [[f32; 4]; 2],
    states: [u32; 2],
    frame: u32,
    split: u32,
    ended: u32,
    index: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Clip {
    rotation: [f32; 4],
    index: i32,
    hold: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Output {
    clips: [Clip; 2],
    position: [f32; 4],
    rotation: [f32; 4],
    noise: [f32; 4],
    yaw: f32,
    count: u32,
}

impl Animals {
    pub(crate) fn start(
        &mut self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        routes: &Routes,
        [stage, layout, callback, _]: [u32; 4],
    ) -> Result<u32> {
        for spawn in routes.stage(stage, layout != 0) {
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate: 0,
                    priority: 9350,
                    size: 696,
                    label: *b"Ani0",
                    group: 2,
                },
            )?;
            self.tasks.insert(id, Animal::new(spawn.clone()));
        }
        Ok(0)
    }

    pub(crate) fn beetle(&self) -> Option<Vec3> {
        self.tasks
            .values()
            .find(|a| a.spawn.kind == Kind::Beetle)
            .map(|a| a.location)
    }

    pub(crate) fn release(&mut self, id: u32) {
        self.tasks.remove(&id);
    }

    fn get(&mut self, id: u32) -> Result<&mut Animal> {
        self.tasks
            .get_mut(&id)
            .ok_or_else(|| "Unknown RFD animal task".into())
    }

    pub(crate) fn model(&mut self, id: u32) -> Result<u32> {
        let a = self.get(id)?;
        if a.loading {
            return Ok(u32::from(a.spawn.model));
        }
        a.loading = true;
        Ok(0)
    }

    pub(crate) fn frame(
        &mut self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        terrain: &Terrain,
        rng: &mut Random,
        [id, mode, input, out]: [u32; 4],
    ) -> Result<u32> {
        let animal = self.get(id)?;
        let mut actions = Actions::default();
        if mode == 0 {
            animal.read_step(&mut actions);
        } else if mode == 1 {
            let scene: Scene = ram.read(input)?;
            let players = Players {
                p: scene.positions.map(|p| Vec3::from_slice(&p)),
                state: scene.states,
                split: scene.split != 0,
            };
            let mut triangle = None;
            let Some(next) = animal.tick(
                &players,
                scene.frame,
                scene.ended != 0,
                rng,
                |point, offset| {
                    let (height, index) = stage.model_floor(terrain, point, offset);
                    triangle = index.or(triangle);
                    height
                },
            ) else {
                return Ok(0);
            };
            if let Some(index) = triangle {
                ram.write(scene.index, bytes_of(&index))?;
            }
            actions = next;
        }
        let rotation = animal.rotation.extend(0.).to_array();
        if mode != 0 {
            animal.rotation.y = wrap(animal.rotation.y);
        }
        let output = Output {
            clips: actions.clips.map(|c| Clip {
                rotation: c.rotation.extend(0.).to_array(),
                index: c.index,
                hold: c.hold as u32,
            }),
            position: animal.location.extend(1.).to_array(),
            rotation,
            noise: actions
                .noise
                .map(|p| p.extend(1.).to_array())
                .unwrap_or_default(),
            yaw: animal.rotation.y,
            count: actions.count as u32,
        };
        ram.write(out, bytes_of(&output))?;
        Ok(1)
    }
}
