//! Connect the remaining task, model and action callbacks to guard logic.
use super::{
    Clash, Fallen,
    area::{self, Activity},
    decision::Decision,
    sight::{Observation, SightResult},
    target::{self, Alert, Selection, Target},
};
use crate::host::{Host, Memory, op};
use crate::{collision::path::Query, lighting};
use bytemuck::{bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::{ReadAt, Result};

impl Fallen {
    fn nearby(
        &self,
        ram: &mut Memory<'_>,
        [out, distances, center, radius]: [u32; 4],
    ) -> Result<u32> {
        if self.count == 0 {
            return Ok(u32::MAX);
        }
        let [x, y, z] = ram.read::<[f32; 3]>(center)?;
        let mut ids = [0u32; 64];
        let mut squared = [0.; 64];
        let mut count = 0;
        for &actor in &self.actors[..self.count.max(0) as usize] {
            let [a, b, c] = ram.read::<[f32; 3]>(actor + 0x20)?;
            let (dx, dy, dz) = (a - x, b - y, c - z);
            let d = dx * dx + dy * dy + dz * dz;
            if d <= f32::from_bits(radius) {
                ids[count] = actor;
                squared[count] = d;
                count += 1;
            }
        }
        ram.write(out, cast_slice(&ids[..count]))?;
        ram.write(distances, cast_slice(&squared[..count]))?;
        Ok(count as u32)
    }
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn enemy(&mut self, ram: &mut Memory<'_>, op: u32, args: [u32; 4]) -> Result<u32> {
        let [a, b, c, d] = args;
        match op {
            op::EnemyLayer => {
                let point = ram.read(b)?;
                Ok(area::layer(a, point, c as i32, |map| self.terrain.area(point, map)) as u32)
            }
            op::EnemyRange => Ok(u32::from(area::in_range(
                ram.read(a)?,
                f32::from_bits(b),
                c & 1 != 0,
                c & 2 != 0,
                d != 0,
                self.tools.tweaks.keep_active,
            ))),
            op::EnemyArea => {
                let mut state: Activity = ram.read(a)?;
                let (registration, exit) = state.advance(b != 0 || self.tools.tweaks.keep_active);
                ram.write(a, bytes_of(&state))?;
                Ok(registration as u32 | if exit { 8 } else { 0 })
            }
            op::EnemyChoice => {
                let mut state: Decision = ram.read(a)?;
                let response = state.choose();
                ram.write(a, bytes_of(&state))?;
                Ok(response as u32)
            }
            op::EnemyClash => {
                let mut clash: Clash = ram.read(a)?;
                clash.choose(&mut self.rng);
                ram.write(a, bytes_of(&clash))?;
                Ok(0)
            }
            op::EnemySight => {
                let mut test: Observation = ram.read(a)?;
                test.range = self.tools.tweaks.sight_range(test.range);
                let mut sight = test.test();
                if sight.result == SightResult::Visible {
                    let eye = Vec3::from(sight.eye);
                    let delta = Vec3::from(sight.target) - eye;
                    if let Some(hit) =
                        self.collision
                            .obstruction(&self.terrain, eye, delta, Query::Actor)
                    {
                        sight.result = if let Some(index) = hit.index {
                            ram.write(d, bytes_of(&index))?;
                            SightResult::Object
                        } else {
                            SightResult::Terrain
                        };
                        sight.impact = Some(Vec3::from_slice(&hit.point).to_array());
                    }
                }
                if b < 128 {
                    let log = &mut self.tools.sightings;
                    if log.len() <= b as usize {
                        log.resize(b as usize + 1, None);
                    }
                    log[b as usize] = Some(sight);
                }
                ram.write(c, bytes_of(&sight.distance))?;
                Ok(u32::from(sight.result == SightResult::Visible)
                    | (u32::from(sight.ignore()) << 1))
            }
            op::EnemyObject => {
                let eye = Vec3::from(ram.read::<[f32; 3]>(a)?);
                let mut point = Vec3::from(ram.read::<[f32; 3]>(b)?);
                for offset in [10., 150.].into_iter().take(if c != 0 { 2 } else { 1 }) {
                    point.y -= offset;
                    let Some(hit) =
                        self.collision
                            .obstruction(&self.terrain, eye, point - eye, Query::Object)
                    else {
                        return Ok(1);
                    };
                    if let Some(index) = hit.index {
                        ram.write(d, bytes_of(&index))?;
                    }
                }
                Ok(0)
            }
            op::EnemyForward => {
                let [x, y, z, w, height, yaw] = ram.read::<[f32; 6]>(a)?;
                let distance = f32::from_bits(b);
                let eye = Vec3::new(x, height * 0.9 + y, z);
                let delta = Vec3::new(-yaw.sin() * distance, 0., -yaw.cos() * distance);
                if let Some(hit) =
                    self.collision
                        .obstruction(&self.terrain, eye, delta, Query::Forward(w))
                {
                    if c != 0 {
                        ram.write(c, bytes_of(&hit.point))?;
                    }
                    return Ok(if hit.index.is_some() { 2 } else { 1 });
                }
                Ok(0)
            }
            op::EnemyWaypoint => {
                let size = size_of::<target::Command>() as u32;
                let commands = (b..u32::MAX)
                    .step_by(size as usize)
                    .map(|address| ram.read(address));
                Ok(target::nearest_point(ram.read(a)?, commands)? as u32)
            }
            op::EnemyTarget => Ok(match ram.read::<Selection>(a)?.select() {
                Target::Player(side) => side as u32,
                Target::StageActor => 2,
                Target::Nearest => 3,
                Target::Keep => 4,
            }),
            op::EnemyNearest => {
                let candidates = ram.read::<[target::Candidate; 128]>(b)?;
                Ok(ram
                    .read::<Selection>(a)?
                    .nearest(&candidates)
                    .map_or(u32::MAX, |n| n as u32))
            }
            op::EnemyAcquired => Ok(u32::from(target::acquired(
                a,
                f32::from_bits(b),
                self.tools.tweaks.sight_range(f32::from_bits(c)),
                d,
            ))),
            op::EnemyAlert => {
                let mut alert = ram.read::<Alert>(a)?;
                let change = alert.update(b, self.tools.tweaks.stealth);
                ram.write(a, bytes_of(&alert))?;
                Ok(u32::from(change))
            }
            op::EnemyLight => {
                let mut presets = [lighting::Preset::default(); 32];
                let active = &mut presets[..c.min(32) as usize];
                let bytes = ram.bytes(b, size_of_val(active))?;
                for (src, dst) in bytes
                    .chunks_exact(size_of::<lighting::Preset>())
                    .zip(active.iter_mut())
                {
                    *dst = bytemuck::pod_read_unaligned(src);
                }
                Ok(u32::from(lighting::active(ram.read(a)?, active, d)))
            }
            op::InsideLight => Ok(u32::from(lighting::inside(
                ram.read(a)?,
                &ram.read::<[lighting::Volume; 32]>(b)?,
            ))),
            op::StageLights => Ok(lighting::select(a as i32, b != 0, c)
                .map_or(0, |(ambient, light)| {
                    u32::from(ambient) | u32::from(light) << 16
                })),
            op::ClearFallen => {
                self.tools.sightings.clear();
                self.fallen.count = 0;
                Ok(0)
            }
            op::AddFallen => Ok(if self.fallen.register(a) { 0 } else { u32::MAX }),
            op::RemoveFallen => {
                self.fallen.unregister(a);
                Ok(0)
            }
            op::FindFallen => self.fallen.nearby(ram, args),
            _ => unreachable!(),
        }
    }
}
