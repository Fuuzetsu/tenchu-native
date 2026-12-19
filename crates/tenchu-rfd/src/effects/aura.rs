//! Enemy auras. Visibility and level of detail are sampled separately:
//! an unsubmitted model can still show particles when detail is zero.
mod body;
mod heat;

use super::{
    Frame, Material, Vertex, View,
    arc::difference,
    impact::add,
    sphere::{self, Light},
};
use crate::{
    host::{Host, Memory, op},
    model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;
type Vector = [f32; 4];

fn visible(
    ram: &Memory<'_>,
    model: u32,
    health: u32,
    render: u32,
    skull: bool,
) -> Result<Option<[u8; 2]>> {
    let detail = ram.read::<[u8; 2]>(model + 380)?;
    if detail[0] == 0 {
        return Ok(Some(detail));
    }
    if ram.read::<u32>(model + 376)? != render {
        return Ok(None);
    }
    let hp = ram.read::<f32>(health)?;
    Ok((if skull { hp > 0. } else { hp >= 1. }).then_some(detail))
}

fn count(detail: u8) -> usize {
    match detail {
        2 => 4,
        3 => 2,
        _ => 8,
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Skull {
    model: u32,
    health: u32,
    center: [Vector; 11],
    previous: [Vector; 11],
    position: [[Vector; 4]; 11],
    velocity: [[Vector; 4]; 11],
    size: [[f32; 4]; 11],
    life: [[u8; 4]; 11],
    ready: i16,
    stop: i16,
}

impl Skull {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random, joints: [u16; 11]) -> Result<()> {
        for (j, joint) in joints.into_iter().enumerate() {
            let mut center = model::joint_point(ram, self.model, joint.into())?;
            center[1] -= 5.;
            self.center[j] = center;
            self.previous[j] = center;
            for i in 0..4 {
                let point = &mut self.position[j][i];
                let v = &mut self.velocity[j][i];
                let life = &mut self.life[j][i];
                if self.ready == 0 || *life < 16 {
                    *point = center;
                    point[0] += (rng.unit() - 0.5) * 20.;
                    point[2] += (rng.unit() - 0.5) * 20.;
                    *v = [0., -rng.unit() - 4., 0., 0.];
                    self.size[j][i] = rng.unit() * 10. + 18.;
                    if self.ready == 0 {
                        *life = rng.below(32) as u8;
                        continue;
                    }
                    *life = rng.below(16) as u8 + 16;
                }
                v[1] += 0.05;
                v[0] += (rng.unit() - 0.5) * 1.5;
                v[2] += (rng.unit() - 0.5) * 1.5;
                *point = add(*point, *v);
                // Neither seed reaches the tracking window (49..239).
                self.size[j][i] -= 0.6;
                *life -= 1;
            }
        }
        self.ready = 1;
        Ok(())
    }

    fn draw(&self, view: &mut View, rng: &mut Random, detail: u8) {
        for j in 0..11 {
            for i in 0..count(detail) / 2 {
                view.diamond(
                    Vec3::from_slice(&self.position[j][i]),
                    self.size[j][i],
                    0x80ffffff,
                    rng,
                );
            }
        }
    }

    fn step<S>(
        mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        [task, frame, render, flags]: [u32; 4],
    ) -> Result<()> {
        let advance = flags & 1 != 0;
        if advance
            && (flags & 2 != 0 || self.stop != 0 || ram.read::<u32>(self.model + 212)? & 0x400 != 0)
        {
            return Tasks::destroy(ram, task);
        }
        if self.ready == 0 {
            if advance {
                self.advance(ram, &mut host.rng, host.files.flares.skull)?;
                ram.write(task + 32, bytes_of(&self))?;
            }
            return Ok(());
        }
        if let Some(detail) = visible(ram, self.model, self.health, render, true)? {
            if advance {
                self.advance(ram, &mut host.rng, host.files.flares.skull)?;
                ram.write(task + 32, bytes_of(&self))?;
            }
            ram.read::<Frame>(frame)?.draw_views(ram, |view| {
                self.draw(view, &mut host.rng, detail[view.half])
            })?;
        }
        Ok(())
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Layer {
    position: [Vector; 8],
    velocity: [Vector; 8],
    tile: [i16; 8],
    size: [f32; 8],
    alpha: [u8; 8],
    timer: [i16; 8],
    phase: [i16; 8],
}

#[derive(Clone, Copy)]
struct Motion {
    center: Vector,
    delta: Vector,
    wind: Option<Vec3>,
    life: i16,
    head: bool,
}

impl Motion {
    fn spawn(self, rng: &mut Random, mist: bool) -> (Vector, Vector) {
        let offset = [
            (rng.unit() - 0.5) * 30.,
            (rng.unit() - if self.head { 0.3 } else { 0.2 }) * 30.,
            (rng.unit() - 0.5) * 30.,
            0.,
        ];
        let point = add(self.center, offset);
        let y = if mist { -rng.unit() } else { -rng.unit() - 0.7 };
        (point, [0., y, 0., 0.])
    }
    fn drift(self, p: &mut Vector, velocity: Vector, t: i16) {
        *p = add(*p, velocity);
        if let Some(wind) = self.wind {
            p[0] += wind.x * 0.2;
            p[2] += wind.z * 0.2;
        }
        if t > if self.head { 20 } else { 15 } {
            *p = add(*p, self.delta);
        }
    }
}
impl Layer {
    fn advance(&mut self, rng: &mut Random, m: Motion, mist: bool) {
        let fade = if mist { 6 } else { 2 };
        for i in 0..8 {
            let p = &mut self.position[i];
            let t = &mut self.timer[i];
            let alpha = &mut self.alpha[i];
            if self.phase[i] == 0 {
                (*p, self.velocity[i]) = m.spawn(rng, mist);
                self.tile[i] = rng.below(4) as i16;
                self.size[i] = rng.unit() * 16. + 24.;
                *alpha = 0;
                *t = rng.below(40) as i16;
                self.phase[i] = 1;
            } else {
                m.drift(p, self.velocity[i], *t);
                self.size[i] -= 0.5;
                let target = (*t * fade) as u8;
                *alpha = if *alpha < target {
                    *alpha + fade as u8
                } else {
                    target
                };
                if *t != 0 {
                    *t -= 1;
                } else if m.life >= 40 {
                    self.phase[i] = 0;
                }
            }
        }
    }

    fn draw(&self, view: &mut View, detail: u8, mist: bool, rgb: u32) {
        for i in 0..count(detail) {
            if self.timer[i] == 0 || self.phase[i] == 0 {
                continue;
            }
            let u = f32::from(self.tile[i]) * 32. + 0.5;
            let v = if mist { 160.5 } else { 0.5 };
            let tile = Vertex::square(self.size[i], [u, v, u + 31., v + 31.].map(|c| c / 256.));
            let alpha = if mist && rgb == 0x101010 {
                self.alpha[i] >> 1
            } else {
                self.alpha[i]
            };
            let color = (u32::from(alpha) << 24) | rgb;
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                tile,
                color,
                Material::Add(6),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Head {
    model: u32,
    health: u32,
    unused: u32,
    center: Vector,
    previous: Vector,
    life: i16,
    fading: i16,
    glow: Layer,
    mist: Layer,
    sphere: u32,
}

impl Head {
    fn step(
        mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        [task, b, render, flags]: [u32; 4],
    ) -> Result<()> {
        let frame = ram.read::<Frame>(b)?;
        if flags & 1 != 0 {
            if flags & 2 != 0 || self.life == 0 || ram.read::<u32>(self.model + 212)? & 0x400 != 0 {
                if self.sphere != 0 {
                    sphere::stop(ram, self.sphere)?;
                }
                return Tasks::destroy(ram, task);
            }
            self.previous = self.center;
            self.center = model::joint_point(ram, self.model, 11)?;
            let motion = Motion {
                center: self.center,
                delta: difference(self.center, self.previous),
                wind: frame.wind(ram)?,
                life: self.life,
                head: true,
            };
            self.mist.advance(rng, motion, true);
            self.glow.advance(rng, motion, false);
            if self.fading != 0 {
                self.life -= 1;
            }
            ram.write(task + 32, bytes_of(&self))?;
        }
        if let Some(detail) = visible(ram, self.model, self.health, render, false)? {
            // Both halves submit to the first queue, with their own counts.
            frame.primary(ram, |view| {
                let levels = &detail[..=frame.split as usize];
                for &level in levels {
                    self.mist.draw(view, level, true, 0x1e3232);
                }
                for &level in levels {
                    self.glow.draw(view, level, false, 0x2e262e);
                }
            })?;
        }
        Ok(())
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
        op::SecondAura..=op::StepAuraBreath => return heat::request(host, ram, service, args),
        op::BodyAura | op::StepBodyAura => return body::request(host, ram, service, args),
        op::SkullAura => {
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: c,
                    alternate: d,
                    group: 3,
                    priority: 23000,
                    label: *b"skAu",
                    size: 2024,
                },
            )?;
            ram.write(task + 32, bytes_of(&[a, b]))?;
            return Ok(task);
        }
        op::HeadEffect => {
            let [callback, alternate, update, draw] = ram.read::<[u32; 4]>(c)?;
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback,
                    alternate,
                    group: 17,
                    priority: 23000,
                    label: *b"Head",
                    size: 772,
                },
            )?;
            let center = model::joint_point(ram, a, 11)?;
            let sphere = sphere::create(
                host,
                ram,
                task + 44,
                Light {
                    center,
                    callbacks: [update, draw],
                    radius: 40.,
                    rgba: 0x20130b06,
                    variant: 0,
                },
            )?;
            let head = Head {
                model: a,
                health: b,
                center,
                life: 40,
                sphere,
                ..Head::zeroed()
            };
            ram.write(task + 32, bytes_of(&head))?;
            return Ok(task);
        }
        op::StepSkullAura => ram.read::<Skull>(a + 32)?.step(host, ram, args)?,
        op::StepHeadEffect => ram.read::<Head>(a + 32)?.step(ram, &mut host.rng, args)?,
        _ => unreachable!(),
    }
    Ok(0)
}
