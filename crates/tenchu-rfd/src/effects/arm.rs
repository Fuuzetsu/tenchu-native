//! The idle loops follow a random point on the forearm. A discharge
//! instead travels along two bones before revealing its target arcs.
use super::{Frame, View, arc, impact::add, scatter, tag};
use crate::{
    host::{Host, Memory, op},
    model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Arm {
    model: u32,
    health: u32,
    color: u32,
    center: Vector,
    previous: Vector,
    visible: i16,
    pad: i16,
    loops: arc::Loops,
    streaks: Streaks,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Streaks {
    center: Vector,
    ends: [[Vector; 2]; 8],
    velocity: [Vector; 8],
    life: [i16; 8],
    alpha: [u8; 8],
    phase: i16,
    timer: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spark {
    model: u32,
    target: u32,
    center: Vector,
    active: i16,
    step: i16,
    phase: i16,
    life: i16,
    points: [[Vector; 8]; 20],
    offset: [Vector; 20],
    widths: [[f32; 8]; 20],
    lives: [i16; 20],
    delay: [i16; 20],
    phases: [i16; 20],
}

fn scale(mut delta: Vector, factor: f32) -> Vector {
    for v in &mut delta[..3] {
        *v *= factor;
    }
    delta
}

fn between(ram: &Memory<'_>, model: u32, from: u32, to: u32, step: f32) -> Result<Vector> {
    let a = model::joint_point(ram, model, from)?;
    let b = model::joint_point(ram, model, to)?;
    Ok(add(a, scale(arc::difference(b, a), step)))
}

impl Arm {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<()> {
        self.center = between(ram, self.model, 18, 19, rng.unit())?;
        self.loops
            .advance(rng, &mut self.center, self.previous, 20.);
        self.streaks.advance(rng, self.center);
        self.visible = 1;
        self.previous = self.center;
        Ok(())
    }
    fn draw(&self, view: &mut View) {
        self.loops
            .draw(view, self.color.swap_bytes() >> 8, 0x04001e8c);
        self.streaks.draw(view);
    }
}

impl Streaks {
    fn advance(&mut self, rng: &mut Random, center: Vector) {
        if self.phase == 0 {
            if self.timer != 0 {
                self.timer -= 1;
                return;
            }
            self.center = add(center, scatter(rng, 20.));
            for i in 0..8 {
                self.velocity[i] = scatter(rng, 8.);
                self.ends[i] = [self.center, add(self.center, self.velocity[i])];
                self.alpha[i] = 200;
                self.life[i] = rng.below(5) as i16 + 3;
            }
            self.timer = 8;
            self.phase = 1;
        } else if self.timer != 0 {
            for i in 0..8 {
                let head = self.ends[i][1];
                self.ends[i] = [head, add(head, self.velocity[i])];
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                }
            }
            self.timer -= 1;
        } else {
            self.timer = rng.below(60) as i16;
            self.phase = 0;
        }
    }

    fn draw(&self, view: &mut View) {
        let start = view.solid_header(tag::LINES_ADD, 0.);
        let mut count = 0;
        for i in 0..8 {
            if self.life[i] == 0 {
                continue;
            }
            let color = u32::from(self.alpha[i]) << 24 | 0x6c581e;
            for [x, y, z, _] in self.ends[i] {
                view.words
                    .extend([x.to_bits(), (-y).to_bits(), z.to_bits(), color]);
            }
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

impl Spark {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<()> {
        if self.phase < 2 {
            let (from, to) = if self.phase == 0 { (17, 18) } else { (18, 6) };
            self.center = between(ram, self.model, from, to, f32::from(self.step) * 0.1)?;
            self.step += 1;
            if self.step > 9 {
                if self.phase == 0 {
                    self.step = 0;
                }
                self.phase += 1;
            }
        } else {
            self.center = model::joint_point(ram, self.model, 6)?;
        }
        if self.active != 0 {
            self.life -= 1;
        }
        // The second bank consumes random numbers even while hidden.
        for i in 0..20 {
            if self.phases[i] == 0 {
                if self.delay[i] != 0 {
                    self.delay[i] -= 1;
                    continue;
                }
                let (model, joint, amount, width) = if i < 10 {
                    (self.model, 9, 0.125, 16.)
                } else {
                    (self.target, 20, 0.25, 30.)
                };
                let end = model::joint_point(ram, model, joint)?;
                let delta = scale(arc::difference(end, self.center), amount);
                self.offset[i] = add(scatter(rng, width), delta);
                let points = &mut self.points[i];
                points[0] = add(self.center, delta);
                for j in 1..8 {
                    points[j] = add(add(points[j - 1], self.offset[i]), scatter(rng, 16.));
                }
                self.widths[i].fill_with(|| (rng.unit() + 1.) * 3.);
                self.lives[i] = rng.below(5) as i16 + 2;
                self.phases[i] = 1;
            } else {
                for p in &mut self.points[i] {
                    *p = add(*p, scatter(rng, 6.));
                }
                self.widths[i][1..7].fill_with(|| (rng.unit() + 1.) * 3.);
                if self.lives[i] != 0 {
                    self.lives[i] -= 1;
                } else {
                    self.delay[i] = rng.below(20) as i16;
                    self.phases[i] = 0;
                }
            }
        }
        Ok(())
    }
    fn draw(&self, view: &mut View) {
        let count = if self.phase < 2 { 10 } else { 20 };
        for i in 0..count {
            arc::horizontal(
                view,
                &self.points[i],
                &self.widths[i],
                self.delay[i],
                0x505080,
            );
        }
        for points in &self.points[..count] {
            arc::sparks(view, points, 20., 0x06505080);
        }
    }
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if matches!(service, op::ArmSpark | op::ArmEffect) {
        let spark = service == op::ArmSpark;
        let (label, size) = if spark {
            (*b"ArmS", size_of::<Spark>())
        } else {
            (*b"McAr", size_of::<Arm>())
        };
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: c,
                alternate: d,
                priority: 23000,
                group: 17,
                label,
                size: 32 + size as u32,
            },
        )?;
        if spark {
            let effect = Spark {
                model: a,
                target: b,
                active: 1,
                life: 200,
                ..Spark::zeroed()
            };
            ram.write(task + 32, bytes_of(&effect))?;
        } else {
            let center = model::joint_point(ram, a, 18)?;
            let arm = Arm {
                model: a,
                health: b,
                color: 0x80581c,
                center,
                previous: center,
                ..Arm::zeroed()
            };
            ram.write(task + 32, bytes_of(&arm))?;
        }
        return Ok(task);
    }
    let frame = ram.read::<Frame>(b)?;
    let model = ram.read::<u32>(a + 32)?;
    if c != 0 && (d != 0 || ram.read::<u32>(model + 212)? & 0x400 != 0) {
        Tasks::destroy(ram, a)?;
        return Ok(0);
    }
    if service == op::StepArmSpark {
        let mut spark = ram.read::<Spark>(a + 32)?;
        if c != 0 {
            if spark.life == 0 {
                Tasks::destroy(ram, a)?;
                return Ok(0);
            }
            spark.advance(ram, &mut host.rng)?;
            ram.write(a + 32, bytes_of(&spark))?;
        }
        if spark.step != 0 {
            frame.draw_views(ram, |view| spark.draw(view))?;
        }
        return Ok(0);
    }
    let mut arm = ram.read::<Arm>(a + 32)?;
    if c != 0 {
        arm.advance(ram, &mut host.rng)?;
        ram.write(a + 32, bytes_of(&arm))?;
    }
    if arm.visible == 0 || ram.read::<f32>(arm.health)? < 1. {
        return Ok(0);
    }
    frame.draw_views(ram, |view| arm.draw(view))?;
    Ok(1)
}
