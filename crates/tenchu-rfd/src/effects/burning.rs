//! Six particles share each sampled joint. Only the first sufficiently
//! bright particle after a sample inherits the joint displacement.
use super::{Frame, Material, Point, Vertex, View};
use crate::{
    host::{Host, Memory, op},
    model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::bytes_of;
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Manager {
    slots: [u32; 10],
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    effects: HashMap<u32, Fire>,
}

// Hiding a model retires its drawing task early. The original manager
// keeps polling the slot in the task pool until its life drops to one,
// including when the block has since been reused.
const LIFE: u32 = 2834;

#[derive(serde::Serialize, serde::Deserialize)]
struct Fire {
    model: u32,
    warp: bool,
    started: bool,
    joints: Box<[Joint]>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Joint {
    center: Vec3,
    previous: Vec3,
    particles: [Particle; 6],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Particle {
    point: Vec3,
    velocity: Vec3,
    size: f32,
    alpha: u8,
}

impl Particle {
    fn reset(&mut self, center: Vec3, rng: &mut Random, restart: bool) {
        self.point = center;
        self.point.x += (rng.unit() - 0.5) * 20.;
        self.point.z += (rng.unit() - 0.5) * 20.;
        self.velocity = Vec3::new(0., -rng.unit() - 3., 0.);
        self.size = rng.unit() * 10. + 18.;
        self.alpha = if restart {
            100 + rng.below(16) as u8
        } else {
            rng.below(236) as u8
        };
    }

    fn draw(&self, view: &mut View, warp: bool) {
        if !warp && self.alpha == 0 {
            return;
        }
        let mut world = view.facing(self.point);
        world[3][3] = 1.;
        let (depth, outside) = view.test_point(world[3]);
        if outside {
            return;
        }
        let (row, top, tint) = if warp {
            (160., 0, 0x101060)
        } else {
            (96., 0x707070, 0x808080)
        };
        let uv = [32.5, row + 0.5, 63.5, row + 31.5].map(|u| u / 256.);
        let vertices = Vertex::square(self.size, uv);
        let bottom = (u32::from(self.alpha) << 24) | tint;
        let points = std::array::from_fn(|i| {
            let v = &vertices[i];
            Point {
                position: [v.x, v.y, 0.],
                uv: [v.u, v.v],
                color: if i < 2 { top } else { bottom },
            }
        });
        view.enqueue(depth, Material::Add(6), world, points);
    }
}

impl Joint {
    fn advance(&mut self, life: i16, warp: bool, rng: &mut Random) {
        for p in &mut self.particles {
            if life > 12 && p.alpha < 8 {
                p.reset(self.center, rng, true);
            }
            p.velocity.y += 0.05;
            p.velocity.x += (rng.unit() - 0.5) * 1.5;
            p.velocity.z += (rng.unit() - 0.5) * 1.5;
            p.point += p.velocity;
            if (49..239).contains(&p.alpha) {
                p.point += (self.center - self.previous) * 0.25;
                self.previous = self.center;
            }
            if p.alpha >= 8 {
                p.alpha -= 8;
            } else if !warp {
                p.alpha = 0;
            }
        }
    }
}

fn shade(ram: &mut Memory<'_>, model: u32, value: f32) -> Result<()> {
    ram.write(model + 160, bytes_of(&[value, value, value, 128.]))
}

impl Fire {
    fn sample(&mut self, ram: &Memory<'_>, indices: &[u16; 11]) -> Result<()> {
        if self.joints.len() == 1 {
            self.joints[0].center = model::joint(ram, self.model, 11)?;
        } else {
            for (joint, &index) in self.joints.iter_mut().zip(indices) {
                joint.center = model::joint(ram, self.model, u32::from(index))?;
                joint.center.y -= 5.;
            }
        }
        Ok(())
    }

    fn draw(&self, view: &mut View) {
        for joint in &self.joints {
            for p in &joint.particles {
                p.draw(view, self.warp);
            }
        }
    }
}

fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [callbacks, model, paper, _]: [u32; 4],
) -> Result<u32> {
    let warp = paper != 0;
    let manager = &mut host.burning;
    let slot = if warp {
        None
    } else {
        for &task in &manager.slots {
            if task != 0 && ram.read::<u32>(task + 32)? == model {
                ram.write(task + LIFE, bytes_of(&120i16))?;
                return Ok(task);
            }
        }
        let Some(slot) = manager.slots.iter_mut().find(|s| **s == 0) else {
            return Ok(0);
        };
        Some(slot)
    };
    let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            group: 17,
            priority: 23000,
            size: 2840,
            label: if warp { *b"KWar" } else { *b"Burn" },
        },
    )?;
    let count = if matches!(ram.read::<u16>(model + 216)?, 41 | 55..=57) {
        1
    } else {
        11
    };
    ram.write(task + 32, bytes_of(&model))?;
    ram.write(task + LIFE, bytes_of(&if warp { 20i16 } else { 120i16 }))?;
    manager.effects.insert(
        task,
        Fire {
            model,
            warp,
            started: false,
            joints: std::iter::repeat_with(Joint::default).take(count).collect(),
        },
    );
    if let Some(slot) = slot {
        *slot = task;
        shade(ram, model, 32.)?;
    } else {
        let point = model::joint(ram, model, 9)?;
        super::ofuda::fall(host, ram, paper, point, 0)?;
    }
    Ok(task)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [id, frame, flags, render] = args;
    match op {
        op::BurningManager => {
            host.burning.slots.fill(0);
            return host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: id,
                    alternate: 0,
                    group: 17,
                    priority: 0,
                    size: 92,
                    label: *b"Bman",
                },
            );
        }
        op::PollBurning => {
            if frame != 0 {
                Tasks::destroy(ram, id)?;
            } else {
                for slot in &mut host.burning.slots {
                    if *slot != 0 && ram.read::<i16>(*slot + LIFE)? <= 1 {
                        *slot = 0;
                    }
                }
            }
            return Ok(0);
        }
        op::StartJointFire => return start(host, ram, args),
        _ => {}
    }
    let Some(fire) = host.burning.effects.get_mut(&id) else {
        return Ok(0);
    };
    let frame: Frame = ram.read(frame)?;
    let advance = flags & 1 != 0;
    let mut life = ram.read::<i16>(id + LIFE)?;
    let draw = fire.started;
    if advance {
        if flags & 2 != 0 || life == 0 || ram.read::<u32>(fire.model + 212)? & 0x400 != 0 {
            if !fire.warp {
                shade(ram, fire.model, 128.)?;
            }
            host.burning.effects.remove(&id);
            Tasks::destroy(ram, id)?;
            return Ok(0);
        }
        if life % 5 == 0 {
            fire.sample(
                ram,
                &host.files.ambient.flame_joints[usize::from(fire.warp)],
            )?;
        }
        for joint in &mut fire.joints {
            if fire.started {
                joint.advance(life, fire.warp, &mut host.rng);
            } else {
                joint.previous = joint.center;
                for p in &mut joint.particles {
                    p.reset(joint.center, &mut host.rng, false);
                }
            }
        }
        fire.started = true;
    }
    if draw && (!fire.warp || ram.read::<u32>(fire.model + 376)? == render) {
        frame.draw_views(ram, |view| fire.draw(view))?;
    }
    if advance {
        life -= 1;
        ram.write(id + LIFE, bytes_of(&life))?;
        let color = if fire.warp {
            [1., 1., 1.5]
        } else {
            if life < 12 {
                shade(ram, fire.model, f32::from(12 - life) * 8. + 32.)?;
            }
            [0.617, 0.078, 0.]
        };
        host.lights
            .flash(fire.joints[0].center.to_array(), color, 200.);
    }
    Ok(0)
}
