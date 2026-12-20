//! Grenade and powder box fuses. A cutscene ties the emitter's source
//! position to a joint and can extinguish the whole trail on a cut.
use super::{Frame, View, arc::scale, impact::add, tag};
use crate::{
    actors,
    host::{Host, Memory, op},
    math, model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Fuse {
    owner: u32,
    source: u32,
    trail: [[Vector; 4]; 20],
    velocity: [Vector; 20],
    alpha: [u8; 20],
    delay: [i16; 20],
    phase: [i16; 20],
    stopped: i16,
    life: i16,
    id: u8,
    pad: [u8; 3],
}

impl Fuse {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<bool> {
        let detached =
            self.stopped == 0 && self.owner != 0 && ram.read::<u32>(self.owner + 212)? & 0x400 != 0;
        if detached {
            self.stopped = 1;
        }
        if self.stopped != 0 {
            self.life = self.life.wrapping_sub(1);
        }
        for (i, trail) in self.trail.iter_mut().enumerate() {
            let v = &mut self.velocity[i];
            match self.phase[i] {
                0 if self.stopped != 0 => {}
                0 if self.delay[i] != 0 => self.delay[i] -= 1,
                0 => {
                    *v = [
                        (rng.unit() - 0.5) * 2.,
                        rng.unit() - 2.,
                        (rng.unit() - 0.5) * 2.,
                        0.,
                    ];
                    let mut point: Vector = ram.read(self.source)?;
                    point[1] -= 5.;
                    *trail = [point, point, point, add(point, *v)];
                    self.alpha[i] = rng.below(16) as u8 + 239;
                    self.phase[i] = 1;
                }
                1 => {
                    v[1] += 0.1;
                    if v[1] < -3. {
                        *v = scale(*v, 0.87);
                    }
                    trail.copy_within(1.., 0);
                    trail[3] = add(trail[3], *v);
                    if self.alpha[i] > 16 {
                        self.alpha[i] -= 4;
                    } else {
                        self.phase[i] = 0;
                    }
                }
                _ => {}
            }
        }
        Ok(detached)
    }

    fn draw(&self, view: &mut View) {
        let start = view.solid_header(tag::LINES_ADD, 0.);
        let mut count = 0;
        for (i, trail) in self.trail.iter().enumerate() {
            if self.phase[i] == 0 || self.alpha[i] <= 16 {
                continue;
            }
            let [x, y, z, _] = trail[0];
            let [u, v, w, _] = trail[3];
            let center = math::transform(
                &math::IDENTITY,
                [(x + u) / 2., (-y + -v) / 2., (z + w) / 2., 1.],
            );
            if view.test_point(center).1 {
                continue;
            }
            let color = (u32::from(self.alpha[i]) << 24) | 0xff8850;
            for [x, y, z, _] in [trail[0], trail[3]] {
                view.words
                    .extend([x.to_bits(), (-y).to_bits(), z.to_bits(), color]);
            }
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }

    fn step<S>(
        mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        [task, frame, advance, end]: [u32; 4],
    ) -> Result<u32> {
        let mut detached = false;
        if advance != 0 {
            if end != 0 || self.life == 0 {
                Tasks::destroy(ram, task)?;
                return Ok(0);
            }
            detached = self.advance(ram, &mut host.rng)?;
            if self.stopped == 0 {
                host.lights
                    .flash(ram.read(self.source)?, [4., 2.4, 1.5], 100.);
            }
            ram.write(task + 32, bytes_of(&self))?;
        }
        ram.read::<Frame>(frame)?
            .draw_views(ram, |view| self.draw(view))?;
        Ok(1 + u32::from(detached))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CutFuse {
    model: u32,
    joint: i16,
    pad: i16,
    offset: Vector,
    position: Vector,
    time: i16,
    gap: i16,
    fuse: u32,
    cut: i16,
    tail: i16,
}

impl CutFuse {
    fn point(&self, ram: &Memory<'_>) -> Result<Vector> {
        Ok(add(
            model::joint_point(ram, self.model, self.joint as u32)?,
            self.offset,
        ))
    }

    fn step(self, ram: &mut Memory<'_>, task: u32, cut: i16, stop: bool) -> Result<()> {
        if stop
            || self.time == 0
            || cut != self.cut
            || ram.read::<u32>(self.model + 212)? & 0x400 != 0
        {
            let life = self.fuse + 32 + std::mem::offset_of!(Fuse, life) as u32;
            ram.write(life, &[0; 2])?;
            return Tasks::destroy(ram, task);
        }
        ram.write(task + 56, bytes_of(&self.point(ram)?))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Fade {
    phase: u16,
    cut: u16,
    step: u16,
    fade: u16,
    model: u32,
}

impl Fade {
    fn step(mut self, ram: &mut Memory<'_>, [task, cut, running, amount]: [u32; 4]) -> Result<()> {
        if cut != u32::from(self.cut) || running == 0 {
            actors::flags(ram, self.model + 76, 0x40000, 0)?;
            return Tasks::destroy(ram, task);
        }
        if self.phase == 0 {
            actors::flags(ram, self.model + 76, 0, 0x40000)?;
            self.phase = 1;
        }
        ram.write(amount, bytes_of(&u32::from(self.fade.min(256))))?;
        self.fade = self.fade.wrapping_add(self.step).min(255);
        ram.write(task + 32, bytes_of(&self))
    }
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [a, b, c, d] = args;
    match service {
        op::Fuse => {
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: c,
                    alternate: d,
                    priority: 23000,
                    group: 17,
                    size: 1748,
                    label: *b"douk",
                },
            )?;
            let fuse = Fuse {
                owner: a,
                source: b,
                life: 50,
                delay: std::array::from_fn(|i| i as i16 * 3),
                ..Fuse::zeroed()
            };
            ram.write(task + 32, bytes_of(&fuse))?;
            return Ok(task);
        }
        op::StepFuse => return ram.read::<Fuse>(a + 32)?.step(host, ram, args),
        op::StepCutFuse => ram
            .read::<CutFuse>(a + 32)?
            .step(ram, a, b as i16, c != 0)?,
        op::CutFade => {
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: d,
                    alternate: 0,
                    priority: 20000,
                    group: 2,
                    size: 44,
                    label: *b"Crsh",
                },
            )?;
            let fade = Fade {
                phase: 0,
                cut: c as u16,
                step: (b >> 16) as u16,
                fade: b as u16,
                model: a,
            };
            ram.write(task + 32, bytes_of(&fade))?;
        }
        op::StepCutFade => ram.read::<Fade>(a + 32)?.step(ram, args)?,
        _ => unreachable!(),
    }
    Ok(0)
}

pub(super) fn attach<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    joint: u32,
    offset: Vector,
    cut: i16,
) -> Result<()> {
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: crate::tasks::callback(op::StepFuseOwner),
            alternate: 0,
            priority: 0,
            group: 17,
            size: 84,
            label: *b"CutF",
        },
    )?;
    let mut source = CutFuse {
        model,
        joint: joint as i16,
        offset,
        time: 400,
        cut,
        ..CutFuse::zeroed()
    };
    source.position = source.point(ram)?;
    ram.write(task + 32, bytes_of(&source))?;
    let [update, draw] = host.cues.roles.fuse;
    let fuse = request(host, ram, op::Fuse, [model, task + 56, update, draw])?;
    ram.write(task + 76, bytes_of(&fuse))
}
