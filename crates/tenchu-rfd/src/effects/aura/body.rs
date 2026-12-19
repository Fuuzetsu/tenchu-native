use super::{Layer, Motion, Vector, visible};
use crate::{
    effects::{Frame, Material, Vertex, View, arc::difference, impact::add, scatter, tag},
    host::{Host, Memory, op},
    math, model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Arcs {
    points: [[Vector; 8]; 3],
    alpha: [[u8; 8]; 3],
    life: [i16; 3],
    delay: [i16; 3],
    phase: [i16; 3],
    pad: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Burst {
    center: Vector,
    segment: [[Vector; 2]; 8],
    velocity: [Vector; 8],
    alpha: [u8; 8],
    life: [i16; 8],
    timer: i16,
    phase: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Aura {
    model: u32,
    health: u32,
    color: u32,
    position: [Vector; 14],
    previous: [Vector; 14],
    life: i16,
    fading: i16,
    glow: [Layer; 14],
    mist: [Layer; 14],
    arcs: Arcs,
    bursts: [Burst; 3],
}

fn endpoint(view: &mut View, [x, y, z, _]: Vector, rgb: u32, alpha: u8) {
    view.words.extend([
        x.to_bits(),
        (-y).to_bits(),
        z.to_bits(),
        rgb | (u32::from(alpha) << 24),
    ]);
}

impl Arcs {
    fn advance(&mut self, rng: &mut Random, origin: Vector) {
        for (i, points) in self.points.iter_mut().enumerate() {
            match self.phase[i] {
                0 if self.delay[i] != 0 => self.delay[i] -= 1,
                0 => {
                    let angle = math::wrap((rng.unit() - 0.5) * TAU);
                    let (x, z) = (angle.sin(), angle.cos());
                    points[0] = add(origin, [60. * x, 0., 60. * z, 0.]);
                    for j in 1..8 {
                        let offset = [
                            (rng.unit() + 0.5) * 10. * x,
                            (rng.unit() - 1.5) * 16.,
                            (rng.unit() + 0.5) * 10. * z,
                            0.,
                        ];
                        points[j] = add(points[j - 1], offset);
                    }
                    self.alpha[i][..7].fill(200);
                    self.life[i] = rng.below(5) as i16 + 1;
                    self.phase[i] = 1;
                }
                1 => {
                    for p in &mut points[1..] {
                        *p = add(*p, scatter(rng, 15.));
                    }
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    } else {
                        self.delay[i] = rng.below(60) as i16;
                        self.phase[i] = 0;
                    }
                }
                _ => {}
            }
        }
    }

    fn draw(&self, view: &mut View, rgb: u32) {
        let start = view.solid_header(tag::LINES_ADD, 0.);
        let mut count = 0;
        for i in (0..3).filter(|&i| self.phase[i] != 0) {
            for j in 0..7 {
                for k in [j, j + 1] {
                    endpoint(view, self.points[i][k], rgb, self.alpha[i][k]);
                }
                count += 1;
            }
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
        let tile = Vertex::square(30., [224.5, 64.5, 255.5, 95.5].map(|v| v / 256.));
        for i in (0..3).filter(|&i| self.phase[i] != 0) {
            for point in &self.points[i][..7] {
                view.billboard(
                    Vec3::from_slice(point),
                    tile,
                    0x08000000 | rgb,
                    Material::Add(0),
                );
            }
        }
    }
}

impl Burst {
    fn advance(&mut self, rng: &mut Random, positions: &[Vector; 14]) {
        match (self.phase, self.timer) {
            (0, 0) => {
                let offset = scatter(rng, 40.);
                self.center = add(positions[rng.below(14) as usize], offset);
                for i in 0..8 {
                    let v = scatter(rng, 8.);
                    self.velocity[i] = v;
                    self.segment[i] = [self.center, add(self.center, v)];
                    self.alpha[i] = 200;
                    self.life[i] = rng.below(5) as i16 + 5;
                }
                self.timer = 10;
                self.phase = 1;
            }
            (0, _) => self.timer -= 1,
            (1, 0) => {
                self.timer = rng.below(60) as i16;
                self.phase = 0;
            }
            (1, _) => {
                for i in 0..8 {
                    let p = self.segment[i][1];
                    self.segment[i] = [p, add(p, self.velocity[i])];
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    }
                }
                self.timer -= 1;
            }
            _ => {}
        }
    }
    fn draw(&self, view: &mut View, rgb: u32) {
        if self.phase == 0 {
            return;
        }
        let start = view.solid_header(tag::LINES_ADD, 0.);
        let mut count = 0;
        for i in (0..8).filter(|&i| self.life[i] != 0) {
            for p in self.segment[i] {
                endpoint(view, p, rgb, self.alpha[i]);
            }
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

impl Aura {
    fn advance(
        &mut self,
        ram: &Memory<'_>,
        rng: &mut Random,
        wind: Option<Vec3>,
        joints: [u16; 14],
    ) -> Result<()> {
        self.previous = self.position;
        for (i, joint) in joints.into_iter().enumerate() {
            let center = model::joint_point(ram, self.model, joint.into())?;
            self.position[i] = center;
            let motion = Motion {
                center,
                delta: difference(center, self.previous[i]),
                wind,
                life: self.life,
                head: false,
            };
            self.mist[i].advance(rng, motion, true);
            self.glow[i].advance(rng, motion, false);
        }
        self.arcs.advance(rng, ram.read(self.model + 112)?);
        for burst in &mut self.bursts {
            burst.advance(rng, &self.position);
        }
        if self.fading != 0 {
            self.life -= 1;
        }
        Ok(())
    }

    fn draw(&self, view: &mut View, detail: u8, special: bool) {
        let rgb = self.color.swap_bytes() >> 8;
        for i in 0..14 {
            self.mist[i].draw(
                view,
                detail,
                true,
                if special { 0x101010 } else { 0x020202 },
            );
            self.glow[i].draw(view, detail, false, rgb);
        }
        self.arcs.draw(view, rgb);
        for burst in &self.bursts {
            burst.draw(view, rgb);
        }
    }
}

pub(super) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if service == op::BodyAura {
        let [callback, alternate] = ram.read::<[u32; 2]>(d)?;
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate,
                priority: 23000,
                group: 17,
                label: *b"Aura",
                size: 11840,
            },
        )?;
        let mut aura = Aura {
            model: a,
            health: b,
            color: c & 0xffffff,
            life: 40,
            ..Aura::zeroed()
        };
        for (p, joint) in aura.position.iter_mut().zip(host.files.flares.aura) {
            *p = model::joint_point(ram, a, joint.into())?;
        }
        ram.write(task + 32, bytes_of(&aura))?;
        return Ok(task);
    }
    let mut aura = ram.read::<Aura>(a + 32)?;
    let frame = ram.read::<Frame>(b)?;
    if d & 1 != 0 {
        if d & 2 != 0 || aura.life == 0 || ram.read::<u32>(aura.model + 212)? & 0x400 != 0 {
            Tasks::destroy(ram, a)?;
            return Ok(0);
        }
        aura.advance(ram, &mut host.rng, frame.wind(ram)?, host.files.flares.aura)?;
        ram.write(a + 32, bytes_of(&aura))?;
    }
    let [render, mission, cut] = ram.read::<[u32; 3]>(c)?;
    let special = ram.read::<u16>(aura.model + 216)? == 18;
    if special && mission & 1 != 0 && cut as i16 <= 6 {
        return Ok(0);
    }
    if !special && mission & 1 == 0 {
        let [r, g, b, _] = aura.color.to_le_bytes();
        host.lights.flash(
            ram.read(aura.model + 112)?,
            [r, g, b].map(|v| f32::from(v) / 25.),
            200.,
        );
    }
    let Some(detail) = visible(ram, aura.model, aura.health, render, false)? else {
        return Ok(0);
    };
    frame.draw_views(ram, |view| aura.draw(view, detail[view.half], special))?;
    Ok(1)
}
