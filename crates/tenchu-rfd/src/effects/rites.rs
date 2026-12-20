//! Power-up flashes, joint auras and the two area items. The contact
//! tasks also read the growing ring's radius and remaining lifetime.
mod karyu;
pub(super) mod kekkai;
mod power;
use super::{Material, Point, Vertex, View, breath, impact::add, story::Scene, tag};
use crate::{
    host::{Host, Memory, op},
    math::{self, wrap},
    model,
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;
type Vector = [f32; 4];

pub(super) fn schedule<S, T: Pod>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    label: [u8; 4],
    [step, draw]: [u32; 2],
    state: &T,
) -> Result<u32> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            priority: if step == op::StepKekkai { 20000 } else { 23000 },
            callback: callback(step),
            alternate: callback(draw),
            group: if step == op::StepSinmMotes { 2 } else { 17 },
            size: 32 + size_of::<T>() as u32,
        },
    )?;
    ram.write(id + 32, bytes_of(state))?;
    Ok(id)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Flash {
    center: Vector,
    light: Vector,
    position: [Vector; 4],
    size: [f32; 4],
    alpha: [u8; 4],
    remaining: [i16; 4],
    phase: i16,
    color: i16,
    stop: i16,
    pad: i16,
    aura: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Motes {
    position: [Vector; 6],
    velocity: [Vector; 6],
    alpha: [u8; 6],
    life: i16,
    phase: i16,
    color: i16,
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    let color = match service {
        op::StartKaryu => return karyu::start(host, ram, ram.read(a)?),
        op::StartKekkai => return kekkai::start(host, ram, ram.read(a)?, b as i16),
        op::StartPoisonCloud => return breath::poison(host, ram, a, b as i16),
        op::StartTimedAura => return power::start(host, ram, service, a, b),
        op::StartSinm => b as i16,
        op::StartRedSinm => 2,
        op::StartGoldSinm => 3,
        _ => unreachable!(),
    };
    let state = Flash {
        center: ram.read(a)?,
        color,
        ..Flash::zeroed()
    };
    let id = schedule(host, ram, *b"efSI", [op::StepSinm, op::DrawSinm], &state)?;
    if color >= 2 {
        let linked = ram.read::<u32>(d)?;
        let aura = if linked == 0 {
            let aura = power::start(host, ram, service, b, c)?;
            ram.write(d, bytes_of(&aura))?;
            aura
        } else if color == 2 {
            power::renew(ram, linked, c as i16)?;
            linked
        } else {
            0
        };
        ram.write(
            id + 32 + std::mem::offset_of!(Flash, aura) as u32,
            bytes_of(&aura),
        )?;
    }
    Ok(id)
}
fn tint(color: i16, alpha: u8) -> u32 {
    u32::from(alpha) << 24
        | match color {
            0 => 0x80b0ff,
            1 => 0xff90ff,
            3 => 0xffff00,
            _ => 0xc02020,
        }
}

impl Flash {
    fn init(&mut self, rng: &mut Random) {
        for i in 0..4 {
            self.position[i] = add(
                self.center,
                [
                    (rng.unit() - 0.5) * 110.,
                    -(rng.unit() * 60.),
                    (rng.unit() - 0.5) * 110.,
                    0.,
                ],
            );
            self.size[i] = rng.unit() * 25. + 10.;
            self.remaining[i] = rng.below(3) as i16 + 72;
        }
        self.phase = 1;
        self.light = self.center;
    }

    fn advance<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
        for i in 0..4 {
            let time = self.remaining[i];
            if time <= 12 {
                if i == 0 {
                    self.light[1] -= 15.;
                    let shade = match self.color {
                        0 => [0.64, 0.88, 1.275],
                        1 => [1.275, 0.72, 1.275],
                        3 => [1.275, 1.275, 0.16],
                        _ => [0.96, 0.16, 0.16],
                    };
                    host.lights
                        .flash(Vec3::from_slice(&self.light).to_array(), shade, 100.);
                }
                if self.alpha[i] == 32 {
                    self.position[i][0] = self.center[0] + (host.rng.unit() - 0.5) * 110.;
                    self.position[i][2] = self.center[2] + (host.rng.unit() - 0.5) * 110.;
                    self.position[i][1] -= 40.;
                }
                self.alpha[i] = if time % 4 == 0 {
                    32
                } else {
                    self.alpha[i].wrapping_sub(8)
                };
                if self.alpha[i] == 32 && time >= 0 {
                    let motes = Motes {
                        position: [self.position[i]; 6],
                        color: self.color,
                        ..Motes::zeroed()
                    };
                    schedule(
                        host,
                        ram,
                        *b"chdS",
                        [op::StepSinmMotes, op::DrawSinmMotes],
                        &motes,
                    )?;
                }
            }
            self.remaining[i] -= 1;
        }
        Ok(())
    }

    fn draw(&self, view: &mut View) {
        for i in 0..4 {
            if (1..12).contains(&self.remaining[i]) {
                let quad =
                    Vertex::square(self.size[i], [128.5, 128.5, 191.5, 191.5].map(|v| v / 256.));
                view.billboard(
                    Vec3::from_slice(&self.position[i]),
                    quad,
                    tint(self.color, self.alpha[i]),
                    Material::Add(2),
                );
            }
        }
    }
}

impl Motes {
    fn draw(&self, view: &mut View) {
        for i in 0..6 {
            let [x, y, z, _] = self.position[i];
            let mut world = view.inverse_camera();
            world[3] = [x, -y, z, 1.];
            let (depth, rejected) = view.test_point(world[3]);
            if rejected {
                continue;
            }
            let start = view.begin(tag::FACE_ADD, depth);
            view.words.extend([0x42, 16]);
            view.words
                .extend(world.into_iter().flatten().map(f32::to_bits));
            for vertex in Vertex::square(0.5, [0.; 4]) {
                view.words.extend([
                    vertex.x.to_bits(),
                    vertex.y.to_bits(),
                    0,
                    tint(self.color, self.alpha[i]),
                ]);
            }
            view.words[start] = (view.words.len() - start) as u32;
        }
    }
    fn step(
        ram: &mut Memory<'_>,
        rng: &mut Random,
        id: u32,
        scene: &Scene,
        update: bool,
    ) -> Result<bool> {
        let mut m = ram.read::<Self>(id + 32)?;
        let draw = m.phase != 0;
        if update {
            if scene.end {
                Tasks::destroy(ram, id)?;
                return Ok(false);
            }
            if draw {
                for i in 0..6 {
                    m.velocity[i][1] += 0.04;
                    m.position[i] = add(m.position[i], m.velocity[i]);
                    m.alpha[i] -= 3;
                }
                m.life -= 1;
            } else {
                ram.write(id + 26, &[17])?;
                for v in &mut m.velocity {
                    *v = super::scatter(rng, 2.);
                }
                m.alpha = [120; 6];
                m.life = 40;
                m.phase = 1;
            }
            ram.write(id + 32, bytes_of(&m))?;
            if m.life <= 0 {
                Tasks::destroy(ram, id)?;
            }
        }
        if draw {
            scene.frame.draw_views(ram, |view| m.draw(view))?;
        }
        Ok(draw)
    }
}
pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<bool> {
    match service {
        op::StepSinm | op::DrawSinm => {
            let mut flash = ram.read::<Flash>(id + 32)?;
            let draw = flash.phase != 0;
            if service == op::StepSinm {
                if scene.end || flash.stop != 0 {
                    Tasks::destroy(ram, id)?;
                    return Ok(false);
                }
                if draw {
                    flash.advance(host, ram)?;
                } else {
                    flash.init(&mut host.rng);
                }
                ram.write(id + 32, bytes_of(&flash))?;
                if flash.remaining[0] <= -20 {
                    Tasks::destroy(ram, id)?;
                }
            }
            if draw {
                scene.frame.draw_views(ram, |view| flash.draw(view))?;
            }
        }
        op::StepSinmMotes | op::DrawSinmMotes => {
            return Motes::step(ram, &mut host.rng, id, scene, service == op::StepSinmMotes);
        }
        op::StepRedAura..=op::DrawTimedAura => power::step(host, ram, id, scene, service)?,
        op::StepPoisonCloud | op::DrawPoisonCloud => {
            breath::poison_step(host, ram, id, scene, service == op::StepPoisonCloud)?
        }
        op::StepKaryu | op::DrawKaryu => {
            return karyu::step(host, ram, id, scene, service == op::StepKaryu);
        }
        op::StepKekkai | op::DrawKekkai => {
            return kekkai::step(host, ram, id, scene, service == op::StepKekkai);
        }
        _ => unreachable!(),
    }
    Ok(false)
}
