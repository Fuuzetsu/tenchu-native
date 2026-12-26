use super::{
    spray::{Emitter, Spray},
    step::Step,
};
use crate::{
    cascade::TrailKind,
    effects::story::Scene,
    host::{Host, Memory, op},
    model::joint,
    tasks::{Spec, Tasks, callback},
};
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Trails {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    tasks: HashMap<u32, Trail>,
    point: Option<[f32; 4]>,
    previous: [f32; 4],
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Trail {
    Emitter(Emitter),
    Spray(Spray),
    Step(Step),
}

impl Trails {
    // The recovered draw leaves its local point uninitialized. The reference
    // build reuses the beetle's preceding model translation on update and the
    // origin on redraw, then carries the transformed point through each ring.
    pub(crate) fn begin(&mut self, beetle: Option<Vec3>) {
        self.point = None;
        let p = beetle.unwrap_or_default();
        self.previous = [p.x, -p.y, p.z, 1.];
    }
}
impl<S> Host<S> {
    pub(crate) fn attach_water(&mut self, ram: &mut Memory<'_>, kind: TrailKind) -> Result<()> {
        let model = ram.read::<u32>(self.layout.players)? + 160;
        let alternate = callback(op::DrawWaterTrail);
        let (effect, label, size, priority, alternate) = match kind {
            TrailKind::Footsteps => (
                Trail::Emitter(Emitter {
                    model,
                    delay: [4; 2],
                }),
                *b"Sbk2",
                72,
                23000,
                0,
            ),
            TrailKind::Spray(cut) => (
                Trail::Spray(Spray::new(model, cut, false)),
                *b"Sbk2",
                932,
                23001,
                alternate,
            ),
            TrailKind::Fall(cut) => (
                Trail::Spray(Spray::new(model, cut, true)),
                *b"fai2",
                1416,
                23000,
                alternate,
            ),
        };
        let id = self.tasks.schedule(
            ram,
            &mut self.pool,
            Spec {
                callback: callback(op::StepWaterTrail),
                alternate,
                priority,
                label,
                size,
                group: 17,
            },
        )?;
        self.trails.tasks.insert(id, effect);
        Ok(())
    }
    pub(crate) fn trail_task(
        &mut self,
        ram: &mut Memory<'_>,
        id: u32,
        scene: &Scene,
        advance: bool,
    ) -> Result<()> {
        let rng = &mut self.rng;
        let trails = &mut self.trails;
        let frame = scene.frame;
        let cut = scene.cut;
        let Some(trail) = trails.tasks.get_mut(&id) else {
            return Tasks::destroy(ram, id);
        };
        let ending = scene.end;
        let hidden =
            |model: u32| -> Result<bool> { Ok(ram.read::<u32>(model + 212)? & 0x400 != 0) };
        let finished = match trail {
            Trail::Emitter(e) => ending || hidden(e.model)?,
            Trail::Spray(s) => advance && (ending || s.expired(cut) || hidden(s.model)?),
            Trail::Step(step) => {
                if advance {
                    step.tick();
                }
                ending || step.finished()
            }
        };
        if finished {
            trails.tasks.remove(&id);
            return Tasks::destroy(ram, id);
        }
        if let Trail::Emitter(e) = trail {
            if !scene.running && advance {
                let model = e.model;
                let contacts = e.tick(|i| joint(ram, model, i))?;
                for p in contacts.into_iter().flatten() {
                    let task = self.tasks.schedule(
                        ram,
                        &mut self.pool,
                        Spec {
                            callback: callback(op::StepWaterTrail),
                            alternate: callback(op::DrawWaterTrail),
                            priority: 23000,
                            label: *b"St26",
                            size: 92,
                            group: 17,
                        },
                    )?;
                    trails.tasks.insert(task, Trail::Step(Step::new(p, rng)));
                }
            }
            return Ok(());
        }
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
                let point = trails.point.get_or_insert(if advance {
                    trails.previous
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
        Ok(())
    }
}
