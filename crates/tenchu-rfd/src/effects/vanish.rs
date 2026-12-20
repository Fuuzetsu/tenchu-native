//! Both effects snapshot joint locations at creation. Lifetimes control
//! which layers draw, while expired joints still update their particles.
use super::{
    Material, Point, Vertex, View, impact::add, ofuda, rites::schedule, scatter, story::Scene,
    strike::scale,
};
use crate::{
    host::{Host, Memory, op},
    math::{self, IDENTITY},
    model,
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;
type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Cloud {
    position: [Vector; 8],
    velocity: [Vector; 8],
    tile: [i16; 8],
    size: [f32; 8],
    alpha: [u8; 8],
    timer: [i16; 8],
    phase: [i16; 8],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Embers {
    position: [Vector; 4],
    velocity: [Vector; 4],
    tile: [i16; 4],
    size: [f32; 4],
    alpha: [u8; 4],
    timer: [i16; 4],
    phase: [i16; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Beam {
    top: Vector,
    bottom: Vector,
    width: f32,
    alpha: i16,
    timer: i16,
    phase: i16,
    pad: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Joints {
    center: [Vector; 16],
    remaining: [i16; 16],
    life: i16,
    pad: i16,
    smoke: [Cloud; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Death {
    model: u32,
    joints: Joints,
    beam: Beam,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vanish {
    model: u32,
    count: i16,
    pad: i16,
    joints: Joints,
    embers: [Embers; 32],
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    callbacks: u32,
) -> Result<u32> {
    let death = callbacks != 0;
    let count = if !death && matches!(ram.read::<u16>(model + 216)?, 41 | 55..=57) {
        1
    } else {
        16
    };
    let tables = &host.files.ordnance;
    let mut joints = Joints {
        life: if death { 40 } else { 200 },
        ..Joints::zeroed()
    };
    let times = if death {
        tables.death_duration
    } else {
        tables.vanish_duration
    };
    for (i, time) in times.into_iter().take(count).enumerate() {
        joints.center[i] = model::joint_point(ram, model, tables.vanish_joints[i] as u32)?;
        joints.remaining[i] = time;
    }
    if death {
        let state = Death {
            model,
            joints,
            beam: Beam::zeroed(),
        };
        let id = schedule(
            host,
            ram,
            *b"DAur",
            [op::StepDeathAura, op::DrawDeathAura],
            &state,
        )?;
        ofuda::fall(host, ram, callbacks, Vec3::from_slice(&joints.center[1]), 3)?;
        Ok(id)
    } else {
        let state = Vanish {
            model,
            count: count as i16,
            joints,
            ..Vanish::zeroed()
        };
        schedule(
            host,
            ram,
            *b"Vani",
            [op::StepVanish, op::DrawVanish],
            &state,
        )
    }
}

impl Cloud {
    fn advance(
        &mut self,
        rng: &mut Random,
        center: Vector,
        large: bool,
        remaining: i16,
        wind: Option<Vector>,
        death: bool,
    ) {
        let duration = if death { 30 } else { 60 };
        let spread = if large { 30. } else { 20. };
        for i in 0..8 {
            if self.phase[i] == 0 {
                let delta = [
                    (rng.unit() - 0.5) * spread,
                    (rng.unit() - if death { 0.8 } else { 0.5 }) * spread,
                    (rng.unit() - 0.5) * spread,
                    0.,
                ];
                self.position[i] = add(center, delta);
                self.velocity[i] = if death {
                    scale(delta, 0.1)
                } else {
                    [
                        rng.unit() - 0.5,
                        (rng.unit() - 0.7) * 0.5,
                        rng.unit() - 0.5,
                        0.,
                    ]
                };
                self.size[i] = if large {
                    rng.unit() * 20. + 10.
                } else {
                    rng.unit() * 15. + 7.
                };
                self.tile[i] = rng.below(4) as i16;
                self.timer[i] = rng.below(duration) as i16;
                self.phase[i] = 1;
            } else {
                if death {
                    self.velocity[i][1] -= 0.05;
                }
                self.position[i] = add(self.position[i], self.velocity[i]);
                if let Some(v) = wind {
                    self.position[i] = add(self.position[i], scale(v, 0.5));
                }
                if death && self.timer[i] % 5 == 0 {
                    self.tile[i] = (self.tile[i] + 1) & 3;
                }
                self.size[i] += 0.5;
                self.alpha[i] = (self.timer[i] * 2) as u8;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if i32::from(remaining) >= duration {
                    self.phase[i] = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View, count: usize, remaining: i16, death: bool) {
        let top = if death { 160.5 } else { 0.5 };
        for i in 0..count {
            if self.timer[i] == 0 || (death && self.phase[i] == 0) {
                continue;
            }
            let (rgb, material) = if death {
                if i < count / 2 {
                    (0x1e0000, Material::Alpha(6))
                } else {
                    (0x965aeb, Material::Add(6))
                }
            } else {
                let red = (60 - remaining).max(0) as u32 / 4;
                ((red << 16) + 0x080808, Material::Alpha(6))
            };
            let u = f32::from(self.tile[i]) * 32. + 0.5;
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                Vertex::square(self.size[i], [u, top, u + 31., top + 31.].map(|v| v / 256.)),
                u32::from(self.alpha[i]) << 24 | rgb,
                material,
            );
        }
    }
}

impl Embers {
    fn advance(&mut self, rng: &mut Random, center: Vector, remaining: i16) {
        for i in 0..4 {
            if self.phase[i] == 0 {
                self.position[i] = add(center, scatter(rng, 15.));
                self.velocity[i] = scatter(rng, 0.5);
                self.tile[i] = rng.below(4) as i16;
                self.size[i] = rng.unit() * 5. + 5.;
                self.alpha[i] = 0;
                self.timer[i] = rng.below(60) as i16;
                self.phase[i] = 1;
            } else {
                self.position[i] = add(self.position[i], self.velocity[i]);
                self.size[i] += 0.1;
                if i16::from(self.alpha[i]) < self.timer[i] {
                    self.alpha[i] += 2;
                } else {
                    self.alpha[i] = self.timer[i] as u8;
                }
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if remaining >= 60 {
                    self.phase[i] = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View, count: usize) {
        // The close pass reads eight elements from four-element fields.
        // The high slots overlap velocity, size, opacity, timers and phases.
        let data = bytes_of(self);
        for i in 0..count {
            let timer = bytemuck::pod_read_unaligned::<i16>(&data[156 + 2 * i..158 + 2 * i]);
            if timer == 0 {
                continue;
            }
            let tile = bytemuck::pod_read_unaligned::<i16>(&data[128 + 2 * i..130 + 2 * i]);
            let size = bytemuck::pod_read_unaligned::<f32>(&data[136 + 4 * i..140 + 4 * i]);
            let position = bytemuck::pod_read_unaligned::<Vector>(&data[16 * i..16 * i + 16]);
            let u = f32::from(tile) * 32. + 0.5;
            view.billboard(
                Vec3::from_slice(&position),
                Vertex::square(size, [u, 0.5, u + 31., 31.5].map(|v| v / 256.)),
                u32::from(data[152 + i]) << 24 | 0x600000,
                Material::Alpha(6),
            );
        }
    }
}

impl Beam {
    fn advance(&mut self, center: Vector) {
        if self.phase == 0 {
            self.top = center;
            self.bottom = center;
            self.width = 70.;
            self.timer = 40;
            self.phase = 1;
        } else {
            self.top[1] -= 5.;
            self.bottom[1] -= 2.;
            self.width -= 1.7;
            self.alpha = self.timer * 4;
            if self.timer != 0 {
                self.timer -= 1;
            }
        }
    }
    fn draw(&self, view: &mut View) {
        if self.phase == 0 || self.timer == 0 {
            return;
        }
        let mut center = [0., 0., 0., 1.];
        let quad = [0, 1, 2, 3].map(|i| {
            let [x, y, z, _] = [self.top, self.bottom][i / 2];
            let x = x + [-self.width, self.width][i % 2];
            center[0] += x;
            center[1] -= y;
            center[2] += z;
            Point {
                position: [x, -y, z],
                color: (self.alpha as u32) << 24 | 0x808080,
                uv: [[160.5, 191.5][i % 2] / 256., [128.5, 191.5][i / 2] / 256.],
            }
        });
        for v in &mut center[..3] {
            *v /= 4.;
        }
        let (depth, reject) = view.test_point(math::transform(&IDENTITY, center));
        if !reject {
            view.enqueue(depth, Material::Alpha(8), IDENTITY, quad);
        }
    }
}

impl Joints {
    fn advance(
        &mut self,
        rng: &mut Random,
        wind: Option<Vector>,
        mut embers: Option<&mut [Embers]>,
    ) {
        let count = embers.as_ref().map_or(16, |e| e.len());
        for i in 0..count {
            if self.remaining[i] != 0 {
                self.remaining[i] -= 1;
            }
            if let Some(slots) = &mut embers {
                slots[i].advance(rng, self.center[i], self.remaining[i]);
            }
            self.smoke[i].advance(
                rng,
                self.center[i],
                i < 4,
                self.remaining[i],
                wind,
                embers.is_none(),
            );
        }
        self.life -= 1;
    }
    fn draw(
        &self,
        ram: &mut Memory<'_>,
        scene: &Scene,
        embers: Option<&[Embers]>,
        beam: Option<&Beam>,
    ) -> Result<()> {
        for half in 0..=scene.frame.split as usize {
            let eye = scene.frame.eye(ram, half)?;
            let distance = Vec3::from_slice(&eye).distance(Vec3::from_slice(&self.center[0]));
            let (smoke, sparks) = if distance > 1000. {
                (2, 1)
            } else if distance > 500. {
                (4, 2)
            } else {
                (8, 8)
            };
            let mut view = scene.frame.view(ram, half)?;
            for i in 0..16 {
                if self.remaining[i] == 0 {
                    continue;
                }
                if let Some(slots) = embers {
                    slots[i].draw(&mut view, sparks);
                }
                self.smoke[i].draw(&mut view, smoke, self.remaining[i], beam.is_some());
            }
            if let Some(beam) = beam {
                beam.draw(&mut view);
            }
            scene.frame.append(ram, &view)?;
        }
        Ok(())
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    if matches!(service, op::StepVanish | op::DrawVanish) {
        let mut effect = ram.read::<Vanish>(id + 32)?;
        let count = effect.count as usize;
        if service == op::StepVanish {
            if scene.end || effect.joints.life == 0 {
                return Tasks::destroy(ram, id);
            }
            effect.joints.advance(
                &mut host.rng,
                scene.frame.wind_vector(ram)?,
                Some(&mut effect.embers[..count]),
            );
            ram.write(id + 32, bytes_of(&effect))?;
        }
        effect.joints.draw(ram, scene, Some(&effect.embers), None)
    } else {
        let mut effect = ram.read::<Death>(id + 32)?;
        if service == op::StepDeathAura {
            if scene.end || effect.joints.life == 0 {
                return Tasks::destroy(ram, id);
            }
            effect
                .joints
                .advance(&mut host.rng, scene.frame.wind_vector(ram)?, None);
            effect.beam.advance(effect.joints.center[1]);
            ram.write(id + 32, bytes_of(&effect))?;
        }
        effect.joints.draw(ram, scene, None, Some(&effect.beam))
    }
}
