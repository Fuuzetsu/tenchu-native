//! The ice projectile follows its source until impact. Shattering
//! detaches twenty triangles and lets the existing mist and chips expire.
use super::{Scene, Vector, View, add, difference, directed, orient, scale, scatter, schedule};
use crate::{
    effects::{Material, Vertex},
    host::{Host, Memory, op},
    math,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::{ReadAt, Result};

const MODEL: u32 = 68;
const TAIL: u32 = 476;

macro_rules! cloud {
    ($name:ident,$n:expr,$pad:expr) => {
        #[repr(C)]
        #[derive(Clone, Copy, Pod, Zeroable)]
        struct $name {
            position: [Vector; $n],
            velocity: [Vector; $n],
            tile: [i16; $n],
            size: [f32; $n],
            alpha: [u8; $n],
            timer: [i16; $n],
            phase: [i16; $n],
            pad: [u8; $pad],
        }

        impl $name {
            fn particles(&mut self) -> Particles<'_> {
                Particles {
                    position: &mut self.position,
                    velocity: &mut self.velocity,
                    tile: &mut self.tile,
                    size: &mut self.size,
                    alpha: &mut self.alpha,
                    timer: &mut self.timer,
                    phase: &mut self.phase,
                }
            }
        }
    };
}
cloud!(Mist, 30, 2);
cloud!(Chips, 16, 0);

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ice {
    phase: i16,
    life: i16,
    shattered: i16,
    pad: i16,
    mist: Mist,
    chips: Chips,
    slot: u32,
}

struct Particles<'a> {
    position: &'a mut [Vector],
    velocity: &'a mut [Vector],
    tile: &'a mut [i16],
    size: &'a mut [f32],
    alpha: &'a mut [u8],
    timer: &'a mut [i16],
    phase: &'a mut [i16],
}

impl Particles<'_> {
    fn advance(
        &mut self,
        rng: &mut Random,
        position: Vector,
        direction: Vector,
        renew: bool,
        chips: bool,
    ) {
        for i in 0..self.phase.len() {
            if self.phase[i] == 0 {
                let p = add(position, scatter(rng, 10.));
                self.position[i] = add(p, scale(direction, (rng.unit() - 0.5) * 80.));
                self.velocity[i] = [0., if chips { 0.1 } else { 0. }, 0., 0.];
                self.tile[i] = rng.below(4) as i16;
                self.size[i] = if chips {
                    rng.unit() * 5. + 5.
                } else {
                    rng.unit() * 10. + 30.
                };
                self.timer[i] = rng.below(40) as i16;
                self.phase[i] = 1;
            } else {
                self.velocity[i][1] += if chips { 0.04 } else { 0.02 };
                self.position[i] = add(self.position[i], self.velocity[i]);
                self.size[i] += if chips { 0.02 } else { 0.5 };
                self.alpha[i] = (self.timer[i] * if chips { 3 } else { 1 }) as u8;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if renew {
                    self.phase[i] = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View, chips: bool) {
        for i in 0..self.phase.len() {
            if self.phase[i] == 0 || self.timer[i] == 0 {
                continue;
            }
            let (uv, texture) = if chips {
                ([128.5, 128.5, 191.5, 191.5], 2)
            } else {
                let u = f32::from(self.tile[i]) * 32. + 0.5;
                ([u, 0.5, u + 31., 31.5], 6)
            };
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                Vertex::square(self.size[i], uv.map(|v| v / 256.)),
                u32::from(self.alpha[i]) << 24 | 0x808080,
                Material::Add(texture),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Fragments {
    center: Vector,
    position: [Vector; 20],
    local: [[Vector; 3]; 20],
    corners: [[Vector; 3]; 20],
    velocity: [Vector; 20],
    rotation: [Vector; 20],
    spin: [Vector; 20],
    alpha: [u8; 20],
    timer: [i16; 20],
    phase: i16,
    life: i16,
}

impl Fragments {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..20 {
            if self.phase == 0 {
                let delta = scatter(rng, 20.);
                self.position[i] = add(self.center, delta);
                self.rotation[i] = scatter(rng, TAU);
                self.spin[i] = scatter(rng, 0.2);
                for vertex in &mut self.local[i] {
                    *vertex = [(rng.unit() - 0.5) * 24., 0., (rng.unit() - 0.5) * 24., 0.];
                }
                self.velocity[i] = scale(delta, 0.2);
                self.timer[i] = rng.below(60) as i16;
            } else {
                self.velocity[i][1] += 0.1;
                self.position[i] = add(self.position[i], self.velocity[i]);
                for j in 0..3 {
                    self.rotation[i][j] = math::wrap(self.rotation[i][j] + self.spin[i][j]);
                }
                self.alpha[i] = (self.timer[i] * 2) as u8;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                }
            }
            let normal = directed(self.rotation[i], 1.);
            self.corners[i] = self.local[i].map(|p| orient(&mut self.position[i], p, normal));
        }
        self.phase = 1;
        self.life -= 1;
    }
    fn draw(&self, view: &mut View) {
        for i in 0..20 {
            if self.timer[i] == 0 {
                continue;
            }
            let alpha = self.alpha[i];
            let colors = [alpha / 2, alpha, alpha].map(|a| u32::from(a) << 24 | 0x808080);
            super::triangle(view, self.corners[i], colors);
        }
    }
}

pub(in crate::effects) fn fragments<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<bool> {
    let mut shards = ram.read::<Fragments>(id + 32)?;
    if advance {
        if scene.end || shards.life == 0 {
            Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        shards.advance(&mut host.rng);
        ram.write(id + 32, bytes_of(&shards))?;
    }
    if shards.phase == 0 {
        return Ok(false);
    }
    scene.frame.draw_views(ram, |view| shards.draw(view))?;
    Ok(true)
}

fn aim(ram: &mut Memory<'_>, id: u32, position: Vector, delta: Vector) -> Result<Vector> {
    let direction = directed(delta, 1.);
    let rotation = [0., direction[0].atan2(direction[2]), 0., 0.];
    ram.write(id + MODEL + 112, bytes_of(&[position, rotation]))?;
    ram.write(id + 36, bytes_of(&direction))?;
    Ok(direction)
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [id, advance, c, d]: [u32; 4],
) -> Result<u32> {
    if service == op::StartIce {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: c,
                alternate: d,
                priority: 23000,
                group: 17,
                label: *b"TeIc",
                size: TAIL + size_of::<Ice>() as u32,
            },
        )?;
        ram.write(task + 32, bytes_of(&id))?;
        ram.write(task + 36, bytes_of(&ram.read::<Vector>(advance)?))?;
        ram.write(
            task + TAIL,
            bytes_of(&Ice {
                life: 40,
                ..Ice::zeroed()
            }),
        )?;
        return Ok(task);
    }
    if service == op::ShatterIce {
        ram.write(id + TAIL + 4, bytes_of(&1i16))?;
        let state = Fragments {
            center: ram.read(id + 52)?,
            life: 60,
            ..Fragments::zeroed()
        };
        return schedule(
            host,
            ram,
            *b"TICr",
            [op::StepIceFragments, op::DrawIceFragments],
            &state,
        );
    }

    let [world, motion, bounds, cloth, device, path] = ram.read::<[u32; 6]>(c)?;
    let model = id + MODEL;
    let mut ice = ram.read::<Ice>(id + TAIL)?;
    if advance != 0 {
        if ram.read::<u32>(host.sky_data.signals)? & 1 != 0 || ice.life == 0 {
            ice.phase = ice.phase.max(100);
        }
        let mut direction = ram.read::<Vector>(id + 36)?;
        let source = ram.read::<u32>(id + 32)?;
        let position = ram.read::<Vector>(source)?;
        ram.write(id + 52, bytes_of(&position))?;
        match ice.phase {
            0 => {
                host.request(ram, op::InitFileProp, [model, device, path, 0])?;
                direction = aim(ram, id, position, direction)?;
                ice.phase = 1;
            }
            1 if ice.shattered == 0 => {
                let delta = difference(position, ram.read(model + 112)?);
                direction = aim(ram, id, position, delta)?;
            }
            1 if ice.life != 0 => ice.life -= 1,
            100 => ice.phase = 101,
            101 => {
                host.request(ram, op::DropAppearance, [model, cloth, 0, 0])?;
                Tasks::destroy(ram, id)?;
                return Ok(0);
            }
            _ => {}
        }
        ice.mist
            .particles()
            .advance(&mut host.rng, position, direction, ice.life >= 40, false);
        ice.chips
            .particles()
            .advance(&mut host.rng, position, direction, ice.life >= 40, true);
        ram.write(id + TAIL, bytes_of(&ice))?;
    }
    if (1..100).contains(&ice.phase) {
        if ice.life > 35 {
            host.request(ram, op::AdvanceModel, [model, motion, 0, 0])?;
            host.request(ram, op::ModelBounds, [model, bounds, 0, 0])?;
            host.request(ram, op::DrawModel, [world, model, 2, 0])?;
        }
        let frame = host.cues.effects(ram, host.layout.flags)?;
        frame.draw_views(ram, |view| ice.mist.particles().draw(view, false))?;
        frame.draw_views(ram, |view| ice.chips.particles().draw(view, true))?;
    }
    Ok(0)
}
