//! The camera can accept an upward shot as soon as the preparation
//! timer expires. The throw animation performs a second trace at frame 18.
mod pull;
use super::*;
use crate::{
    actors::{actions, target},
    items::grapple::{self, Shot},
    math::wrap,
    model,
    terrain::normalize,
};
use glam::Vec3;

const ITEM: u32 = 804;
const TARGET: u32 = 1744;
const HEADING: u32 = TARGET + 44;
const TIMER: u32 = TARGET + 52;
const MOTION_FLAGS: u32 = 240;
const SPAWN: u32 = 1;
const THROW: u32 = 2;
const LOCK: u32 = 3;
const EVENTS: u32 = 4;
const FIRE: u32 = 5;
const CANCEL: u32 = 6;
const LOCK_EXIT: u32 = 7;
const RETICLE: u32 = 8;
const VALID_RETICLE: u32 = 9;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    resume: u32,
    tasks: u32,
    shutdown: u32,
    turns: [u32; 2],
}

impl Movement<'_, '_> {
    fn camera(&self) -> Result<u32> {
        let slot = self.ram.read::<u32>(self.actor + 936)?;
        self.ram.read(slot)
    }

    fn trace_grapple(&mut self, start: Option<[f32; 4]>) -> Result<bool> {
        let item = self.ram.read(self.actor + ITEM)?;
        grapple::aim(
            self.ram,
            self.stage,
            self.terrain,
            item,
            self.actor + TARGET,
            start,
            (self.check.index, self.check.spacing),
        )
    }

    fn launch(&mut self, tasks: u32) -> Result<u32> {
        let a = self.actor;
        if self.ram.read::<i32>(a + 256)? < 18 {
            return Ok(0);
        }
        let hand = model::joint(self.ram, a + 160, 9)?;
        let [x, _, z] = self.ram.read::<[f32; 3]>(a + MODEL)?;
        let start = [x, hand.y, z, 0.];
        self.trace_grapple(Some(start))?;
        let item = self.ram.read(a + ITEM)?;
        let shot = Shot {
            start,
            target: self.ram.read(a + TARGET)?,
            speed: 30.,
            skip: false,
        };
        grapple::fire(self.ram, item, tasks, shot)?;
        Ok(FIRE)
    }

    fn aim(&mut self, mut phase: i16) -> Result<u32> {
        let a = self.actor;
        let buttons = self.ram.read::<u32>(a + 824)?;
        let camera = self.camera()?;
        let visible = self.upward(camera)?;
        let mut found = false;
        match phase {
            1 if self.ram.read::<u32>(a + FLAGS)? & 8 != 0 => {
                phase = 2;
                self.phase(phase)?;
            }
            2 => {
                let timer = self.ram.read::<i32>(a + TIMER)?;
                self.ram
                    .write(a + TIMER, bytes_of(&timer.wrapping_add(1)))?;
                if timer >= 20 {
                    phase = 3;
                    self.phase(phase)?;
                }
            }
            3 => {
                found = visible && self.trace_grapple(None)?;
                if buttons & 0x800 == 0 {
                    let heading = self.ram.read::<f32>(camera + 20)?;
                    self.ram.write(a + HEADING, bytes_of(&heading))?;
                    if found {
                        return Ok(THROW);
                    }
                    if buttons & 0x2000 != 0 {
                        return Ok(LOCK_EXIT);
                    }
                    self.phase(6)?;
                    return Ok(0);
                }
            }
            _ => {}
        }
        if self.ram.read::<u32>(a + 828)? & 0x4400 != 0 {
            flags(self.ram, a + MOTION_FLAGS, 1, 0)?;
            grapple::retire_held(self.ram, a)?;
            self.phase(6)?;
            return Ok(if buttons & 0x2000 != 0 { LOCK_EXIT } else { 0 });
        }
        if phase == 3 && visible {
            return Ok(if found { VALID_RETICLE } else { RETICLE });
        }
        Ok(0)
    }

    fn upward(&self, camera: u32) -> Result<bool> {
        let target = Vec3::from_array(self.ram.read(camera + 64)?);
        let eye = Vec3::from_array(self.ram.read(camera)?);
        let y = normalize(target - eye).y;
        Ok(y.atan2(1.) < -0.10471976)
    }

    pub(super) fn use_grapple(&mut self, hooks: u32) -> Result<u32> {
        let hooks: Hooks = self.ram.read(hooks)?;
        let a = self.actor;
        let phase = self.ram.read::<i16>(a + PHASE)?;
        match (hooks.resume, phase) {
            (0, 0) => {
                self.ram.write(a + 768, bytes_of(&36u32))?;
                flags(self.ram, a + FLAGS, 0, 32)?;
                flags(self.ram, a + MOTION_FLAGS, 0, 1)?;
                self.ram.write(a + STATE, bytes_of(&16u32))?;
                self.play(153, self.ram.read::<i16>(a + 1810)? as u32)?;
                return Ok(SPAWN);
            }
            (SPAWN, _) => {
                self.ram.write(a + TARGET + 36, bytes_of(&[0f32, 1070.]))?;
                self.ram.write(a + TIMER, &[0; 4])?;
                self.phase(1)?;
            }
            (0, 1..=3) => return self.aim(phase),
            (THROW, _) => {
                self.play(154, 0)?;
                self.phase(4)?;
                return Ok(LOCK);
            }
            (LOCK, _) => {
                flags(self.ram, a + FLAGS, 0, 0x100)?;
                let yaw = self.ram.read::<f32>(a + 292)?;
                self.ram.write(a + 1188, bytes_of(&yaw))?;
                let camera = self.camera()?;
                let object = Vec3::from_array(self.ram.read(camera + 64)?);
                let eye = Vec3::from_array(self.ram.read(camera)?);
                let d = object - eye;
                let goal = target::heading(d.x, d.z);
                target::start_aim(self.ram, a, goal, hooks.turns)?;
            }
            (LOCK_EXIT, _) => self.phase(6)?,
            (0, 4) => return Ok(EVENTS),
            (EVENTS, _) => return self.launch(hooks.tasks),
            (FIRE, _) => {
                flags(self.ram, a + FLAGS, 0, 0x2000000)?;
                let height = self.ram.read::<f32>(a + CENTER + 4)?;
                self.ram.write(a + 872, bytes_of(&height))?;
                let item = self.ram.read::<u32>(a + ITEM)?;
                let heading = wrap(self.ram.read::<f32>(a + HEADING)? + 0.);
                self.ram
                    .write(item + grapple::ROTATION + 4, bytes_of(&heading))?;
                self.phase(5)?;
            }
            (0, 5) => {
                let item = self.ram.read::<u32>(a + ITEM)?;
                let mask = self.ram.read::<u32>(item + grapple::FLAGS)?;
                if mask & grapple::TRIGGERED != 0 && self.ram.read::<u32>(a + FLAGS)? & 8 != 0 {
                    flags(self.ram, a + MOTION_FLAGS, 1, 0)?;
                    self.ram.write(a + STATE, bytes_of(&32u32))?;
                    actions::set(self.ram, a, 62)?;
                    self.ram
                        .write(item + grapple::OWNER_ACTION, bytes_of(&62i16))?;
                    flags(self.ram, a + FLAGS, 0x100, 0)?;
                } else if mask & grapple::BOUNCE != 0
                    || self.ram.read::<u32>(item)? == hooks.shutdown
                {
                    flags(self.ram, a + MOTION_FLAGS, 1, 0)?;
                    grapple::retire_held(self.ram, a)?;
                    self.phase(7)?;
                }
            }
            (0, 6) => return Ok(CANCEL),
            (0, 7) if self.ram.read::<u32>(a + FLAGS)? & 8 != 0 => {
                self.ram.write(a + 768, &[0; 4])?;
                return Ok(CANCEL);
            }
            (CANCEL, _) => {
                grapple::retire_held(self.ram, a)?;
                flags(self.ram, a + MOTION_FLAGS, 1, 0)?;
                self.finish_action(30)?;
            }
            _ => {}
        }
        Ok(0)
    }
}
