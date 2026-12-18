//! Falling and attacking share the two landing scripts. Both camera height
//! and impact effects must observe the position before snapping to ground.
mod drop;
mod jump;
pub(crate) mod steer;
mod strike;
mod wall;
use super::{Actors, actions, fall, flags, stealth::attempt::equipment, strikes, target};
use crate::{
    collision::Stage,
    host::{Memory, op},
    math,
    model::{self, Rig, motion},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    Result,
    darkness::motions::{frame_events, jump_profiles},
};

const MODEL: u32 = 160;
const MOTION: u32 = MODEL + 80;
const POSITION: u32 = MODEL + 112;
const PITCH: u32 = MODEL + 128;
const HEADING: u32 = PITCH + 4;
const PHASE: u32 = 762;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const EVENTS: u32 = 1216;
const LANDED: u32 = 0x20000;
const ENDED: u32 = 8;
const ACTIVE: u32 = 0x1000;

const PLAY_EVENTS: u32 = 1;
const VIBRATE: u32 = 8;
const NOISE: u32 = 9;
const AIR_ATTACK: u32 = 10;
const SHAKE: u32 = 11;
const AURA: u32 = 12;

const SCRIPTS: [(u32, usize); 17] = [
    (0x4cd9b4, 4),
    (0x4cd96c, 3),
    (0x4cd990, 3),
    (0x4cee68, 5),
    (0x4ceea4, 5),
    (0x461380, 13),
    (0x4d3a7c, 5),
    (0x4cd8c4, 3),
    (0x4d16d8, 3),
    (0x4cd90c, 2),
    (0x4cd924, 3),
    (0x4cd9e4, 2),
    (0x4cd8a0, 3),
    (0x4cda20, 7),
    (0x4cda78, 8),
    (0x4cdad8, 8),
    (0x4cdb38, 7),
];

pub(crate) struct Scripts {
    data: Vec<Vec<u8>>,
    jumps: [[[f32; 4]; 6]; 2],
}

impl Scripts {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut data = Vec::new();
        for (address, count) in SCRIPTS {
            data.push(frame_events(exe, address, count)?.to_vec());
        }
        Ok(Self {
            data,
            jumps: jump_profiles(exe)?,
        })
    }

    pub fn bind(&self, ram: &mut Memory<'_>, address: u32) -> Result<()> {
        let targets = ram.read::<[u32; SCRIPTS.len()]>(address)?;
        for (to, script) in targets.into_iter().zip(&self.data) {
            ram.write(to, script)?;
        }
        Ok(())
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Scene {
    pub bank: [u32; 2],
    pub projection: u32,
    pub idle: u32,
    pub pal: u32,
    pub final_phase: u32,
    pub codes: u32,
    pub gauge: [u16; 2],
    pub bounds: u32,
    level: u32,
    advance: u32,
    delay: u32,
    difficulty: u32,
    jump: u32,
    rebound: u32,
    skills: u32,
    stage: u32,
    index: u32,
    scripts: [u32; SCRIPTS.len()],
}

impl Scene {
    pub(super) fn hit(&self, mask: u32, flags: u32, impact: i16) -> strikes::Strike {
        strikes::Strike {
            hit: strikes::Damage {
                mask,
                power: 10.,
                flags,
            },
            impact,
            final_phase: self.final_phase as i16,
            codes: self.codes,
            gauge: self.gauge,
        }
    }
}

pub(crate) struct Air<'a, 'm> {
    pub ram: &'a mut Memory<'m>,
    pub stage: &'a mut Stage,
    pub terrain: &'a Terrain,
    pub actors: &'a mut Actors,
    pub rig: &'a Rig,
    pub bodies: &'a crate::bodies::Contacts,
    pub scripts: &'a Scripts,
}

impl Air<'_, '_> {
    fn play(&mut self, scene: &Scene, a: u32, clip: u32, frames: u32) -> Result<()> {
        motion::play_action(self.ram, self.rig, scene.bank, a, clip, frames)
    }

    fn finish(&mut self, scene: &Scene, a: u32, blend: u8) -> Result<()> {
        let [clip, frames, action] = actions::rest_blend(self.ram, a, Some(blend))?;
        self.play(scene, a, clip, frames)?;
        actions::set(self.ram, a, action)
    }

    fn landing_events(&mut self, scene: &Scene, a: u32, from: f32) -> Result<()> {
        let long = from - self.ram.read::<f32>(a + POSITION + 4)? < -180.;
        self.ram
            .write(a + EVENTS, bytes_of(&scene.scripts[1 + usize::from(long)]))
    }

    pub(crate) fn step(
        &mut self,
        service: u32,
        [a, addr, resume, success]: [u32; 4],
    ) -> Result<u32> {
        let scene: Scene = self.ram.read(addr)?;
        match service {
            op::PlayerFall | op::EnemyFall => {
                self.falling(&scene, a, service == op::PlayerFall, resume)
            }
            op::AirStrike => self.strike(&scene, a, resume),
            op::PlayerStand..=op::Rebound => self.jump(&scene, a, service, resume, success != 0),
            op::WallJump..=op::WallJumpBack => {
                self.wall_jump(&scene, a, service, resume, success != 0)
            }
            _ => unreachable!(),
        }
    }
}

pub(crate) fn visibility(ram: &mut Memory<'_>, a: u32) -> Result<()> {
    let kind = ram.read::<u32>(a + 816)?;
    let visible = !matches!(ram.read::<u8>(kind)?, 86 | 90);
    strikes::visibility(ram, a + MODEL, visible, false)
}
