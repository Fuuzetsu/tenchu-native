//! Revival tries a single destination per tick. Success waits out the
//! unused attempts, with a different delay for the attacker search.
use super::*;
use crate::{
    actors::{actions, actor_damage_category, target},
    items::{self, world},
    math::wrap,
    random::Random,
    terrain::{OPPOSING, normalize},
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI};

const POSITION: u32 = 32;
const COUNTER: u32 = 764;
const SEARCH: u32 = 1744;
const ANGLES: [f32; 6] = [0., FRAC_PI_2, -FRAC_PI_2, PI, -FRAC_PI_8, FRAC_PI_8];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Search {
    center: [f32; 4],
    reserved: [u8; 6],
    delay: i16,
    angle: f32,
    attempt: i32,
    destination: [f32; 4],
    heading: f32,
    ring: i16,
    padding: i16,
}

impl Movement<'_, '_> {
    fn obstruction(&mut self, start: Vec3, delta: Vec3, radius: f32) -> Result<bool> {
        if let Some((_, index)) = self.stage.segment(start, delta, 0x860000, radius) {
            self.ram.write(self.check.index, bytes_of(&index))?;
            return Ok(true);
        }
        Ok(false)
    }

    fn revival_point(&mut self, search: &mut Search) -> Result<bool> {
        let a = self.actor;
        let kind = self.ram.read::<u32>(a + 816)?;
        let radius = self.ram.read::<f32>(kind + 36)?;
        self.ram.write(a + 64, bytes_of(&radius))?;
        let mut step = Vec3::new(search.angle.sin() * 200., 0., search.angle.cos() * 200.);
        let mut point = search.center;
        point[0] += step.x;
        point[2] += step.z;
        point[1] -= 120.;
        self.ram.write(a + POSITION, bytes_of(&point))?;
        let p = Vec3::from_slice(&point);
        search.destination[1] = search.center[1];
        let hit = self.stage.revival_space(p, radius);
        if let Some((height, flags, index)) = hit.floor {
            self.ram.write(self.check.index, bytes_of(&index))?;
            if flags & 0x840080 != 0 {
                return Ok(false);
            }
            search.destination[1] = height;
        }
        if hit.push.opposing() {
            return Ok(false);
        }
        let spacing = self.check.spacing;
        let height = self.terrain.contact_at(p, spacing).0;
        if (search.center[1] - height).abs() >= 120. {
            return Ok(false);
        }
        if search.destination[1] > height {
            search.destination[1] = height;
        }
        self.ram.write(a + MOTION, &[0; 16])?;
        let (mask, _) = self.terrain.push(self.ram, a, self.check.work, spacing)?;
        if mask & OPPOSING != 0 {
            return Ok(false);
        }
        let mut point = search.center;
        point[1] -= 60.;
        self.ram.write(a + POSITION, bytes_of(&point))?;
        let [x, z] = hit.push.sum();
        step.x += x + self.ram.read::<f32>(a + MOTION)?;
        step.z += z + self.ram.read::<f32>(a + MOTION + 8)?;
        step.y = search.destination[1] - 180. - point[1];
        search.destination[0] = point[0] + step.x;
        search.destination[2] = point[2] + step.z;
        let origin = Vec3::from_slice(&point);
        if self.obstruction(origin, step, radius)?
            || self
                .terrain
                .find_wall(origin, normalize(step), step.length(), spacing)
                .is_some()
        {
            return Ok(false);
        }
        let mut point = self.ram.read::<[f32; 4]>(a + CENTER)?;
        point[1] -= 180.;
        self.ram.write(a + POSITION, bytes_of(&point))?;
        step.y = search.destination[1] - 60. - point[1];
        step.x = search.destination[0] - point[0];
        step.z = search.destination[2] - point[2];
        let blocked = self.obstruction(Vec3::from_slice(&point), step, radius)?;
        self.ram.write(a + POSITION, bytes_of(&search.center))?;
        Ok(!blocked)
    }

    fn search(&mut self, ring: bool, rng: &mut Random) -> Result<bool> {
        let a = self.actor;
        let mut search: Search = self.ram.read(a + SEARCH)?;
        let mut phase = self.ram.read::<i16>(a + COUNTER)?;
        if phase == 0 {
            search.destination = self.ram.read(a + CENTER)?;
            if ring {
                search.angle = wrap(rng.below(8) as f32 * FRAC_PI_4);
            }
            search.attempt = 0;
            phase = 1;
        }
        let limit = if ring { 8 } else { 6 };
        let mut ready = false;
        match phase {
            1 => {
                if !ring {
                    let offset = ANGLES
                        .get(search.attempt as usize)
                        .ok_or("Invalid RFD revival angle")?;
                    search.angle = wrap(search.heading + offset);
                }
                if self.revival_point(&mut search)? {
                    if ring {
                        search.attempt = search.attempt.wrapping_add(1);
                    }
                    phase = 2;
                } else {
                    if ring {
                        search.angle = wrap(search.angle + FRAC_PI_4);
                    }
                    search.attempt = search.attempt.wrapping_add(1);
                    if search.attempt >= limit {
                        search.destination = self.ram.read(a + CENTER)?;
                        phase = 3;
                    }
                }
            }
            2 => {
                search.attempt = search.attempt.wrapping_add(1);
                if search.attempt >= limit {
                    phase = 3;
                    ready = true;
                }
            }
            3 => ready = true,
            _ => {}
        }
        self.ram.write(a + SEARCH, bytes_of(&search))?;
        self.ram.write(a + COUNTER, bytes_of(&phase))?;
        Ok(ready)
    }
}

const HELD_ITEM: u32 = 804;
const CONCEALED: u32 = 0x800;
const SPAWN: u32 = 1;
const FLASH: u32 = 2;
const REATTACH: u32 = 3;
const RESET: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Callbacks {
    resume: u32,
    reviving: [u32; 2],
    normal: [u32; 2],
    health_before: u32,
    health_after: u32,
}

impl Movement<'_, '_> {
    pub(super) fn try_revival(&mut self) -> Result<u32> {
        let a = self.actor;
        if self.ram.read::<u8>(a + 915)? > 1
            || self.ram.read::<u32>(a + 1228)? & 0x10000000 != 0
            || !items::take_item(self.ram, a + 1840, 22)?
        {
            return Ok(0);
        }
        actions::set(self.ram, a, 78)?;
        Ok(1)
    }

    fn choose_center(&mut self) -> Result<()> {
        let a = self.actor;
        let p = self.ram.read::<[f32; 4]>(a + CENTER)?;
        self.ram.write(a + POSITION, bytes_of(&p))?;
        let source = self.ram.read::<u32>(a + 1416)?;
        let near =
            actor_damage_category(self.ram.read(a + 1420)?) && source != 0 && source != a && {
                let kind = self.ram.read::<u32>(source + 816)?;
                items::pickup_restriction(i32::from(self.ram.read::<u8>(kind)?)) == 0
            };
        let mut search: Search = self.ram.read(a + SEARCH)?;
        if near {
            search.center = self.ram.read(source + POSITION)?;
            search.center[1] = p[1];
            search.heading = self.ram.read(source + 52)?;
        } else {
            search.center = p;
            search.heading = self.ram.read(a + 292)?;
        }
        search.ring = i16::from(!near);
        self.ram.write(a + SEARCH, bytes_of(&search))
    }

    fn conceal(&mut self) -> Result<()> {
        let a = self.actor;
        let item = self.ram.read::<u32>(a + HELD_ITEM)?;
        if self.ram.read::<u32>(item + world::FLAGS)? & world::CONSUMED != 0 {
            self.ram.write(a + STATE, bytes_of(&CONCEALED))?;
            flags(self.ram, a + 372, 0, 0x80000200)?;
            self.ram.write(a + PHASE, bytes_of(&[2i16, 0]))?;
            let delay = if self.check.pal != 0 { 150i16 } else { 180 };
            self.ram.write(a + SEARCH + 22, bytes_of(&delay))?;
        }
        Ok(())
    }

    fn revive(&mut self, hooks: &Callbacks) -> Result<()> {
        let a = self.actor;
        let offset = 4 * u32::from(self.ram.read::<u8>(a + 915)?);
        let previous = self.ram.read::<f32>(hooks.health_after + offset)?;
        self.ram.write(a + 84, bytes_of(&previous))?;
        for address in [
            hooks.health_after + offset,
            a + 72,
            hooks.health_before + offset,
        ] {
            self.ram.write(address, bytes_of(&100f32))?;
        }
        self.ram.write(a, bytes_of(&hooks.normal))?;
        flags(self.ram, a + 372, 0x80000600, 0)?;
        let attachment = self.ram.read(a + 876)?;
        actions::highlight(self.ram, attachment, true)?;
        flags(self.ram, a + 236, 0x80, 0)?;
        let destination = self.ram.read::<[f32; 4]>(a + SEARCH + 32)?;
        self.ram.write(a + MODEL, bytes_of(&destination))?;
        self.ram.write(a + CENTER, bytes_of(&destination))
    }

    pub(super) fn use_revival(&mut self, address: u32, rng: &mut Random) -> Result<u32> {
        let a = self.actor;
        let hooks: Callbacks = self.ram.read(address)?;
        let phase = self.ram.read::<i16>(a + PHASE)?;
        match (hooks.resume, phase) {
            (0, 0) => {
                self.choose_center()?;
                return Ok(SPAWN);
            }
            (SPAWN, _) => {
                flags(self.ram, a + STATE, CONCEALED, 0)?;
                flags(self.ram, a + 372, 0, 0x400)?;
                self.ram.write(a, bytes_of(&hooks.reviving))?;
                self.phase(1)?;
                self.conceal()?;
            }
            (0, 1) => self.conceal()?,
            (0, 2) => {
                let delay = self.ram.read::<i16>(a + SEARCH + 22)?;
                self.ram
                    .write(a + SEARCH + 22, bytes_of(&delay.wrapping_sub(1)))?;
                if delay < 0 {
                    self.phase(if self.ram.read::<i16>(a + SEARCH + 52)? != 0 {
                        4
                    } else {
                        3
                    })?;
                }
            }
            (0, 3 | 4) if self.search(phase == 4, rng)? => self.phase(5)?,
            (0, 5 | 6) => {
                self.phase(6)?;
                return Ok(FLASH);
            }
            (FLASH, _) => {
                flags(self.ram, a + STATE, CONCEALED, 0)?;
                return Ok(REATTACH);
            }
            (REATTACH, _) => {
                self.revive(&hooks)?;
                return Ok(RESET);
            }
            (RESET, _) => {
                self.play(70, 0)?;
                let search: Search = self.ram.read(a + SEARCH)?;
                let heading = target::heading(
                    search.center[0] - search.destination[0],
                    search.center[2] - search.destination[2],
                );
                self.ram.write(a + 292, bytes_of(&heading))?;
                let item = self.ram.read::<u32>(a + HELD_ITEM)?;
                flags(self.ram, item + world::FLAGS, 0, world::TRIGGERED)?;
                self.ram.write(a + HELD_ITEM, &[0; 4])?;
                self.ram.write(a + 1224, &[0; 2])?;
                self.ram.write(a + 768, bytes_of(&10u32))?;
                self.phase(7)?;
            }
            (0, 7) if self.ram.read::<u32>(a + FLAGS)? & 8 != 0 => self.finish_action(59)?,
            _ => {}
        }
        Ok(0)
    }
}
