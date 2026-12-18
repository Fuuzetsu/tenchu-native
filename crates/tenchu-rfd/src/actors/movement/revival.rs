//! Revival tries a single destination per tick. Success waits out the
//! unused attempts, with a different delay for the attacker search.
use super::*;
use crate::{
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

    pub(super) fn search(&mut self, ring: bool, rng: &mut Random) -> Result<u32> {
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
        Ok(ready.into())
    }
}
