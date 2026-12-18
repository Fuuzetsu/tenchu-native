use super::*;
use crate::{
    effects::{Frame, joint},
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use tenchu_assets::{Result, darkness::rain::Rain};

#[derive(Default)]
pub(crate) struct Storms {
    tasks: HashMap<u32, Task>,
    stop: bool,
}

enum Task {
    Stage(Box<Storm>),
    Model {
        source: u32,
        buffer: u32,
        drops: Vec<model::Drop>,
    },
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    frame: Frame,
    stage: i32,
    layout: i32,
    mode: i32,
    event: i32,
    rendering: u32,
    mission: u32,
}

impl Storms {
    pub fn stop(&mut self) {
        self.stop = true;
    }

    pub fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [callback, alternate, source, amount]: [u32; 4],
    ) -> Result<u32> {
        let (label, size) = if source == 0 {
            (*b"Rain", 2768)
        } else {
            (*b"rain", 240)
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate,
                label,
                size,
                priority: 23000,
                group: 17,
            },
        )?;
        let task = if source == 0 {
            self.stop = false;
            Task::Stage(Box::default())
        } else {
            let amount = if amount as i32 <= 3 { 2 } else { amount - 3 };
            let buffer = pool.buffer(ram, amount * 64)?;
            Task::Model {
                source,
                buffer,
                drops: vec![model::Drop::default(); amount as usize],
            }
        };
        self.tasks.insert(id, task);
        Ok(id)
    }

    pub fn run(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        terrain: &Terrain,
        tables: &Rain,
        rng: &mut Random,
        [id, state, flags, _]: [u32; 4],
    ) -> Result<u32> {
        let Some(task) = self.tasks.get_mut(&id) else {
            return Ok(1);
        };
        let advance = flags & 1 != 0;
        let end = flags & 2 != 0;
        let Scene {
            frame,
            stage,
            layout,
            mode,
            event,
            rendering,
            mission,
        } = ram.read(state)?;
        let area = Area { stage, layout };
        let mut view = frame.view(ram, 0)?;
        match task {
            Task::Stage(storm) => {
                if advance {
                    if end || self.stop {
                        self.tasks.remove(&id);
                        return Ok(1);
                    }
                    let camera = frame.camera(ram, 0)?;
                    storm.follow(camera.eye, camera.target);
                }
                if layout == 2 && mission & 1 != 0 && event == 4 {
                    return Ok(0);
                }
                let frames = if advance {
                    let wind = if frame.wind != 0 {
                        Some(Vec3::from_array(ram.read(frame.wind)?))
                    } else {
                        None
                    };
                    storm.tick(wind, |p| terrain.height(p, false).0, rng)
                } else {
                    [0; 2]
                };
                storm.draw(&mut view, area, frames, terrain, tables);
            }
            Task::Model {
                source,
                buffer,
                drops,
            } => {
                let source = *source;
                let render_flags = ram.read::<u32>(source + 212)?;
                if advance && (end || render_flags & 0x400 != 0) {
                    pool.release(*buffer);
                    self.tasks.remove(&id);
                    return Ok(1);
                }
                if ram.read::<u8>(source + 380)? > 1
                    || mode == 1
                    || render_flags & 0x200 != 0
                    || ram.read::<u32>(source + 376)? != rendering
                {
                    return Ok(0);
                }
                let p = Vec3::from_array(ram.read(source + 112)?);
                if stage == 0 && covered(p) {
                    return Ok(0);
                }
                let count = area.limit(p, drops.len());
                model::draw(
                    &mut drops[..count],
                    &mut view,
                    tables,
                    stage == 4,
                    advance,
                    rng,
                    |index| joint(ram, source, index),
                )?;
            }
        }
        frame.append(ram, &view)?;
        Ok(0)
    }
}
