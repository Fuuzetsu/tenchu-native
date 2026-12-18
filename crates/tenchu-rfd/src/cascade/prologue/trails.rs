use super::{
    spray::{Emitter, Spray},
    step::Step,
};
use crate::{
    effects::Frame,
    host::{Memory, op},
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks},
};
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default)]
pub(crate) struct Trails {
    tasks: HashMap<u32, Trail>,
    point: Option<[f32; 4]>,
    previous: [f32; 4],
}

enum Trail {
    Emitter(Emitter),
    Spray(Spray),
    Step(Step),
}

fn joint(ram: &Memory<'_>, model: u32, index: u32) -> Result<Vec3> {
    let poses = ram.read::<u32>(model + 40)?;
    Ok(Vec3::from_array(ram.read(poses + 208 * index + 192)?))
}

impl Trails {
    // The recovered draw leaves its local point uninitialized. The reference
    // build reuses the beetle's preceding model translation on update and the
    // origin on redraw, then carries the transformed point through each ring.
    pub(crate) fn begin(&mut self, ram: &Memory<'_>, tasks: &Tasks) -> Result<()> {
        self.point = None;
        self.previous = [0., 0., 0., 1.];
        if !self.tasks.is_empty()
            && let Some(actor) = tasks.at_priority(9350)
            && ram.read::<[u8; 4]>(actor + 27)? == *b"Ani0"
        {
            let [x, y, z] = ram.read::<[f32; 3]>(actor + 0x238)?;
            self.previous = [x, -y, z, 1.];
        }
        Ok(())
    }

    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        rng: &mut Random,
        command: u32,
        args: [u32; 4],
    ) -> Result<u32> {
        if command == op::StartWaterTrail {
            let [kind, addr, model, cut] = args;
            let callbacks = ram.read::<[u32; 2]>(addr)?;
            let [callback, alternate] = callbacks;
            let (effect, label, size, priority, alternate) = match kind {
                0 => (
                    Trail::Emitter(Emitter {
                        model,
                        callbacks,
                        delay: [4; 2],
                    }),
                    *b"Sbk2",
                    72,
                    23000,
                    0,
                ),
                1 => (
                    Trail::Spray(Spray::new(model, cut as i16, false)),
                    *b"Sbk2",
                    932,
                    23001,
                    alternate,
                ),
                2 => (
                    Trail::Spray(Spray::new(model, cut as i16, true)),
                    *b"fai2",
                    1416,
                    23000,
                    alternate,
                ),
                _ => return Err("Unknown RFD prologue spray".into()),
            };
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate,
                    priority,
                    label,
                    size,
                    group: 17,
                },
            )?;
            self.tasks.insert(id, effect);
            return Ok(id);
        }
        let [id, addr, flags, cut] = args;
        let Some(trail) = self.tasks.get_mut(&id) else {
            return Ok(1);
        };
        let advance = flags & 1 != 0;
        let ending = flags & 2 != 0;
        let hidden =
            |model: u32| -> Result<bool> { Ok(ram.read::<u32>(model + 212)? & 0x400 != 0) };
        let finished = match trail {
            Trail::Emitter(e) => ending || hidden(e.model)?,
            Trail::Spray(s) => advance && (ending || s.expired(cut as i16) || hidden(s.model)?),
            Trail::Step(step) => {
                if advance {
                    step.tick();
                }
                ending || step.finished()
            }
        };
        if finished {
            self.tasks.remove(&id);
            return Ok(1);
        }
        if let Trail::Emitter(e) = trail {
            if flags & 4 == 0 && advance {
                let [callback, alternate] = e.callbacks;
                let model = e.model;
                let contacts = e.tick(|i| joint(ram, model, i))?;
                for p in contacts.into_iter().flatten() {
                    let task = tasks.schedule(
                        ram,
                        pool,
                        Spec {
                            callback,
                            alternate,
                            priority: 23000,
                            label: *b"St26",
                            size: 92,
                            group: 17,
                        },
                    )?;
                    self.tasks.insert(task, Trail::Step(Step::new(p, rng)));
                }
            }
            return Ok(0);
        }
        let frame: Frame = ram.read(addr)?;
        let mut view = frame.view(ram, 0)?;
        match trail {
            Trail::Emitter(_) => unreachable!(),
            Trail::Spray(s) => {
                let model = s.model;
                if advance {
                    s.tick(rng, |i| joint(ram, model, i))?;
                }
                s.draw(&mut view);
            }
            Trail::Step(step) => {
                let point = self.point.get_or_insert(if advance {
                    self.previous
                } else {
                    [0., 0., 0., 1.]
                });
                step.draw(&mut view, point);
                if view.split {
                    step.draw(&mut view, point);
                }
            }
        }
        frame.append(ram, &view)?;
        Ok(0)
    }
}
