//! The second aura distorts the full capture in the first view.
//! Its smoke keeps a pointer to the chosen joint until the task expires.
use super::{Layer, Motion, Vector, visible};
use crate::{
    blood::{Bleed, Blood},
    effects::{
        Frame, Material, Vertex, View,
        arc::{difference, scale},
        impact::add,
        scatter,
    },
    host::{Host, Memory, op},
    math, model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Heat {
    position: [Vector; 8],
    velocity: [Vector; 8],
    size: [f32; 8],
    unused: [u8; 8],
    timer: [i16; 8],
    phase: [i16; 8],
}

impl Heat {
    fn advance(&mut self, rng: &mut Random, motion: Motion) {
        for i in 0..8 {
            if self.phase[i] == 0 {
                (self.position[i], self.velocity[i]) = motion.spawn(rng, false);
                self.size[i] = rng.unit() * 16. + 24.;
                self.timer[i] = rng.below(40) as i16;
                self.phase[i] = 1;
            } else {
                motion.drift(&mut self.position[i], self.velocity[i], self.timer[i]);
                self.size[i] -= 0.5;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if motion.life >= 40 {
                    self.phase[i] = 0;
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Second {
    model: u32,
    health: u32,
    position: [Vector; 14],
    previous: [Vector; 14],
    life: i16,
    fading: i16,
    heat: [Heat; 14],
    bleed_delay: i16,
    smoke_delay: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    render: u32,
    setting: u32,
    cut: i32,
    blood: [u32; 2],
    smoke: [u32; 2],
}

impl Second {
    fn advance<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        task: u32,
        wind: Option<Vec3>,
        scene: Scene,
    ) -> Result<()> {
        let rng = &mut host.rng;
        let joints = host.files.flares.aura;
        self.previous = self.position;
        for (i, joint) in joints.into_iter().enumerate() {
            let center = model::joint_point(ram, self.model, joint.into())?;
            self.position[i] = center;
            self.heat[i].advance(
                rng,
                Motion {
                    center,
                    delta: difference(center, self.previous[i]),
                    wind,
                    life: self.life,
                    head: false,
                },
            );
        }
        if self.bleed_delay != 0 {
            self.bleed_delay -= 1;
        } else {
            let joint = joints[rng.below(14) as usize];
            let angle = scatter(rng, TAU);
            if Blood::mode(scene.setting) != 0 {
                let bleed = Bleed::new(
                    self.model,
                    joint.into(),
                    Vec3::ZERO,
                    angle,
                    0,
                    scene.cut as i16,
                );
                host.blood.schedule_bleed(
                    ram,
                    &mut host.pool,
                    &mut host.tasks,
                    scene.blood,
                    bleed,
                )?;
            }
            self.bleed_delay = rng.below(60) as i16;
        }
        if self.smoke_delay != 0 {
            self.smoke_delay -= 1;
        } else {
            let source = task + 40 + rng.below(14) as u32 * 16;
            let life = rng.below(100) as i16 + 100;
            let [callback, alternate] = scene.smoke;
            let id = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback,
                    alternate,
                    priority: 23000,
                    group: 17,
                    label: *b"BigS",
                    size: 400,
                },
            )?;
            let smoke = Smoke {
                source,
                life,
                ..Smoke::zeroed()
            };
            ram.write(id + 32, bytes_of(&smoke))?;
            self.smoke_delay = life + rng.below(100) as i16;
        }
        if self.fading != 0 {
            self.life -= 1;
        }
        Ok(())
    }

    fn draw(&self, view: &mut View, rng: &mut Random) {
        view.split = false;
        // All fourteen joints move. Only the first eight are sampled.
        for layer in &self.heat[..8] {
            for i in 0..8 {
                if layer.phase[i] != 0 {
                    view.diamond(
                        Vec3::from_slice(&layer.position[i]),
                        layer.size[i],
                        0x80ffffff,
                        rng,
                    );
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Smoke {
    source: u32,
    center: Vector,
    particles: Layer,
    life: i16,
    stop: i16,
}

impl Smoke {
    fn advance(&mut self, rng: &mut Random, wind: Option<Vector>) {
        let layer = &mut self.particles;
        for i in 0..8 {
            if layer.phase[i] == 0 {
                layer.position[i] = add(self.center, scatter(rng, 10.));
                layer.velocity[i] = [0., rng.unit() - 2., 0., 0.];
                layer.tile[i] = rng.below(4) as i16;
                layer.size[i] = rng.unit() * 10. + 10.;
                layer.alpha[i] = 0;
                layer.timer[i] = rng.below(60) as i16;
                layer.phase[i] = 1;
            } else {
                let p = &mut layer.position[i];
                *p = add(*p, layer.velocity[i]);
                if let Some(wind) = wind {
                    *p = add(*p, wind);
                }
                layer.size[i] += 0.05;
                layer.alpha[i] = layer.timer[i] as u8;
                if layer.timer[i] != 0 {
                    layer.timer[i] -= 1;
                } else if self.life > 60 {
                    layer.phase[i] = 0;
                }
            }
        }
        self.life -= 1;
    }
    fn draw(&self, view: &mut View) {
        let layer = &self.particles;
        for i in 0..8 {
            if layer.phase[i] == 0 || layer.timer[i] == 0 || layer.alpha[i] == 0 {
                continue;
            }
            let u = f32::from(layer.tile[i]) * 32. + 0.5;
            let mut tile = Vertex::square(layer.size[i], [u, 0.5, u + 31., 31.5].map(|v| v / 256.));
            // Smoke uses the same U on both vertices of a row.
            tile[1].u = tile[0].u;
            tile[2].u = tile[3].u;
            let color = (u32::from(layer.alpha[i]) << 24) | 0x707070;
            view.billboard(
                Vec3::from_slice(&layer.position[i]),
                tile,
                color,
                Material::Add(6),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Breath {
    model: u32,
    health: u32,
    color: u32,
    center: Vector,
    position: [Vector; 8],
    velocity: [Vector; 8],
    angle: [f32; 8],
    spin: [f32; 8],
    tile: [i16; 8],
    size: [f32; 8],
    alpha: [u8; 8],
    timer: [i16; 8],
    delay: [i16; 8],
    phase: [i16; 8],
    cycle: i16,
    stop: i16,
}

impl Breath {
    fn advance<S>(&mut self, host: &mut Host<S>, ram: &Memory<'_>, display: u32) -> Result<()> {
        let rng = &mut host.rng;
        for i in 0..8 {
            match self.phase[i] {
                0 => {
                    self.angle[i] = math::wrap((rng.unit() - 0.5) * PI);
                    self.spin[i] = math::wrap((rng.unit() - 0.5) * 0.1);
                    self.tile[i] = rng.below(4) as i16;
                    self.size[i] = rng.unit() * 5. + 8.;
                    self.alpha[i] = 0;
                    self.timer[i] = rng.below(30) as i16;
                    self.delay[i] = rng.below(10) as i16;
                    self.phase[i] = 1;
                }
                1 if self.delay[i] != 0 => self.delay[i] -= 1,
                1 => {
                    let p = model::joint_point(ram, self.model, 11)?;
                    let joint = model::attachment(
                        ram,
                        self.model,
                        11,
                        display,
                        host.files.rig.tables.axes,
                    )?;
                    self.center = add(p, math::transform(&joint, host.files.flares.breath));
                    self.position[i] = add(self.center, scatter(rng, 6.));
                    self.velocity[i] =
                        math::transform(&joint, [rng.unit() - 0.5, 0., rng.unit() - 2., 0.]);
                    self.phase[i] = 2;
                }
                2 => {
                    self.velocity[i][1] -= 0.03;
                    self.velocity[i] = scale(self.velocity[i], 0.95);
                    self.position[i] = add(self.position[i], self.velocity[i]);
                    self.angle[i] = math::wrap(self.angle[i] + self.spin[i]);
                    if self.timer[i] % 5 == 0 {
                        self.tile[i] = (self.tile[i] + 1) & 3;
                    }
                    self.size[i] -= 0.3;
                    self.alpha[i] = self.timer[i].min(5) as u8 * 40;
                    if self.timer[i] != 0 {
                        self.timer[i] -= 1;
                    } else {
                        self.phase[i] = 3;
                    }
                }
                _ => {}
            }
        }
        if self.cycle != 0 {
            self.cycle -= 1;
        } else {
            self.cycle = 60;
            self.phase.fill(0);
        }
        Ok(())
    }
    fn draw(&self, view: &mut View) {
        for i in 0..8 {
            if self.phase[i] == 0 || self.timer[i] == 0 || self.alpha[i] == 0 {
                continue;
            }
            let c = self.angle[i].cos() * self.size[i];
            let s = self.angle[i].sin() * self.size[i];
            let u = f32::from(self.tile[i]) * 32. + 0.5;
            let mut tile =
                Vertex::square(self.size[i], [u, 160.5, u + 31., 191.5].map(|v| v / 256.));
            for (v, [x, y]) in tile.iter_mut().zip([[-c, -s], [s, -c], [-s, c], [c, s]]) {
                v.x = x;
                v.y = y;
            }
            let color = (u32::from(self.alpha[i]) << 24) | (self.color.swap_bytes() >> 8);
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                tile,
                color,
                Material::Add(6),
            );
        }
    }
}

pub(super) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::SecondAura => {
            let id = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: c,
                    alternate: d,
                    priority: 23000,
                    group: 17,
                    label: *b"Aura",
                    size: 5088,
                },
            )?;
            let mut aura = Second {
                model: a,
                health: b,
                life: 40,
                ..Second::zeroed()
            };
            for (p, joint) in aura.position.iter_mut().zip(host.files.flares.aura) {
                *p = model::joint_point(ram, a, joint.into())?;
            }
            ram.write(id + 32, bytes_of(&aura))?;
            return Ok(id);
        }
        op::AuraBreath => {
            let [callback, alternate] = ram.read::<[u32; 2]>(d)?;
            let id = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback,
                    alternate,
                    priority: 23000,
                    group: 17,
                    label: *b"FBrt",
                    size: 488,
                },
            )?;
            let breath = Breath {
                model: a,
                health: b,
                color: c & 0xffffff,
                ..Breath::zeroed()
            };
            ram.write(id + 32, bytes_of(&breath))?;
            return Ok(id);
        }
        op::StepSecondAura => {
            let mut effect = ram.read::<Second>(a + 32)?;
            let frame = ram.read::<Frame>(b)?;
            let scene = ram.read::<Scene>(c)?;
            if d & 1 != 0 {
                if d & 2 != 0
                    || effect.life == 0
                    || ram.read::<u32>(effect.model + 212)? & 0x400 != 0
                {
                    Tasks::destroy(ram, a)?;
                    return Ok(0);
                }
                effect.advance(host, ram, a, frame.wind(ram)?, scene)?;
                ram.write(a + 32, bytes_of(&effect))?;
            }
            if visible(ram, effect.model, effect.health, scene.render, false)?.is_some() {
                frame.primary(ram, |view| effect.draw(view, &mut host.rng))?;
            }
        }
        op::StepAuraSmoke => {
            let mut smoke = ram.read::<Smoke>(a + 32)?;
            let frame = ram.read::<Frame>(b)?;
            if d & 1 != 0 {
                if d & 2 != 0 || smoke.life == 0 || smoke.stop != 0 {
                    Tasks::destroy(ram, a)?;
                    return Ok(0);
                }
                smoke.center = ram.read(smoke.source)?;
                smoke.advance(&mut host.rng, frame.wind_vector(ram)?);
                ram.write(a + 32, bytes_of(&smoke))?;
            }
            frame.primary(ram, |view| smoke.draw(view))?;
        }
        op::StepAuraBreath => {
            let mut breath = ram.read::<Breath>(a + 32)?;
            let [render, mission, cut, display] = ram.read::<[u32; 4]>(c)?;
            if d & 1 != 0 {
                if d & 2 != 0
                    || breath.stop != 0
                    || ram.read::<u32>(breath.model + 212)? & 0x400 != 0
                {
                    Tasks::destroy(ram, a)?;
                    return Ok(0);
                }
                breath.advance(host, ram, display)?;
                ram.write(a + 32, bytes_of(&breath))?;
            }
            if ram.read::<u16>(breath.model + 216)? == 18 && mission & 1 != 0 && cut as i16 <= 6 {
                return Ok(0);
            }
            if ram.read::<u32>(breath.model + 376)? == render
                && ram.read::<f32>(breath.health)? > 0.
            {
                ram.read::<Frame>(b)?
                    .primary(ram, |view| breath.draw(view))?;
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}
