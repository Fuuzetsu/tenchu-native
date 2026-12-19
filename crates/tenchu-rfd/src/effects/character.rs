//! Model-specific effects. The stage emitter precedes the local effects
//! and the number of flies is rolled once per character.
use super::{Frame, Material, Vertex, frost};
use crate::{
    actors::flags,
    host::{Host, Memory, op},
    math, model,
    tasks::{Spec, Tasks},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::{Vec3, Vec4};
use std::mem::offset_of;
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    stage: u32,
    layout: u32,
    split: u32,
    rain: [u32; 2],
    breath: [u32; 2],
    bubbles: u32,
    fly: [u32; 2],
    jobs: [u32; 3],
}

const ONI: u32 = 1;
const BAND: u32 = 2;
const DUST: u32 = 3;
const EYES: u32 = 4;
const ARM: u32 = 5;
const SECOND: u32 = 6;
const SKULL: u32 = 7;
const HEAD: u32 = 8;
const PURPLE: u32 = 0x301e2d;
const GREEN: u32 = 0x30500a;
const BLUE: u32 = 0x28283c;

impl<S> Host<S> {
    pub(crate) fn character_effects(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: u32,
        enemy: bool,
    ) -> Result<()> {
        let s = ram.read::<Scene>(scene)?;
        let model = actor + 160;
        let health = actor + 72;
        let id = ram.read::<u16>(model + 216)?;
        if enemy {
            match s.stage {
                0 | 16 => {
                    let rain = if s.split == 0 {
                        self.rain.start(
                            ram,
                            &mut self.pool,
                            &mut self.tasks,
                            [s.rain[0], s.rain[1], model, 8],
                        )?
                    } else {
                        0
                    };
                    ram.write(actor + 1380, bytes_of(&rain))?;
                }
                1 if !matches!(id, 12 | 44) => {
                    frost::request(
                        self,
                        ram,
                        op::ColdBreath,
                        [model, health, s.breath[0], s.breath[1]],
                    )?;
                }
                _ => {}
            }
            frost::request(self, ram, op::Bubbles, [model, health, s.bubbles, s.stage])?;
        }
        let jobs = match id {
            17 => [ONI, BAND, 0],
            31 => [EYES, ARM, 0],
            20 => {
                if !enemy || ram.read::<u8>(ram.read::<u32>(actor + 816)?)? == 41 {
                    flags(ram, model + 212, 0, 0x1000)?;
                }
                [0; 3]
            }
            _ if !enemy => [0; 3],
            14 if s.split == 0 => [PURPLE, 0, 0],
            13 if s.split == 0 => [GREEN, 0, 0],
            16 => [BAND, 0, 0],
            18 => [DUST, EYES, if s.layout == 0 { BLUE } else { 0 }],
            27 => [DUST, SECOND, 0],
            44 => [SKULL, 0, 0],
            41 | 55..=57 => [HEAD, 0, 0],
            40 => {
                for _ in 0..=(self.rng.next() & 3) {
                    let task = self.tasks.schedule(
                        ram,
                        &mut self.pool,
                        Spec {
                            callback: s.fly[0],
                            alternate: s.fly[1],
                            priority: 23000,
                            group: 17,
                            size: 104,
                            label: *b"Fly\0",
                        },
                    )?;
                    ram.write(task + 32 + offset_of!(Fly, source) as u32, bytes_of(&model))?;
                }
                [0; 3]
            }
            42 | 47..=50 | 53 => {
                if id == 49 {
                    flags(ram, model + 212, 0, 0x1000)?;
                }
                [EYES, 0, 0]
            }
            62 => {
                flags(ram, model + 212, 0, 0x1000)?;
                [0; 3]
            }
            _ => [0; 3],
        };
        ram.write(scene + offset_of!(Scene, jobs) as u32, bytes_of(&jobs))
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Fly {
    target: [f32; 4],
    center: [f32; 4],
    position: [f32; 4],
    angle: f32,
    turn: f32,
    rise: f32,
    frame: i16,
    pad: u16,
    source: u32,
    phase: i16,
    stop: i16,
}

impl Fly {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut crate::random::Random) -> Result<bool> {
        self.target = model::joint_point(ram, self.source, 20)?;
        if self.phase == 0 {
            self.center = self.target;
            self.position = [50., self.target[1], 0., 1.];
            self.angle = 0.;
            self.turn = 0.;
            self.rise = 0.;
            self.frame = 0;
            self.phase = 1;
            return Ok(false);
        }
        let center = Vec4::from_array(self.center);
        let delta = Vec4::from_array(self.target) - center;
        let step = normalize(delta.truncate()) * 5.;
        self.center = (center + step.extend(delta.w)).to_array();
        self.turn += (rng.unit() - 0.5) * 0.02;
        if self.turn > 0.15 {
            self.turn -= 0.01;
        }
        if self.turn < -0.15 {
            self.turn += 0.01;
        }
        self.angle = math::wrap(self.angle + self.turn);
        self.position[0] = self.center[0] + self.angle.cos() * 100.;
        self.position[2] = self.center[2] + self.angle.sin() * 100.;
        self.rise += rng.unit() - 0.5;
        if self.position[1] > self.target[1] + 20. {
            self.rise = -0.5;
        } else if self.position[1] < self.target[1] - 40. {
            self.rise = 0.5;
        }
        self.position[1] += self.rise;
        self.frame = if self.frame == 0 { 1 } else { 0 };
        Ok(true)
    }
}

pub(crate) fn fly(
    ram: &mut Memory<'_>,
    rng: &mut crate::random::Random,
    [task, frame, update, end]: [u32; 4],
) -> Result<()> {
    let mut fly = ram.read::<Fly>(task + 32)?;
    if update != 0 {
        if end != 0 || fly.stop != 0 || ram.read::<u32>(fly.source + 212)? & 0x400 != 0 {
            return Tasks::destroy(ram, task);
        }
        let draw = fly.advance(ram, rng)?;
        ram.write(task + 32, bytes_of(&fly))?;
        if !draw {
            return Ok(());
        }
    }
    let u = f32::from(fly.frame) * 16. + 0.5;
    let uv = [u, 0.5, u + 15., 15.5].map(|v| v / 256.);
    let [x, y, z, _] = fly.position;
    ram.read::<Frame>(frame)?.draw_views(ram, |view| {
        view.billboard(
            Vec3::new(x, y, z),
            Vertex::square(6., uv),
            0x80808080,
            Material::Alpha(4),
        );
    })
}
