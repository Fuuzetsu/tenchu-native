//! Connect the remaining task, model and action callbacks to guard logic.
use super::{
    Clash, Fallen,
    area::{self, Activity},
    decision::Decision,
};
use crate::host::{Host, Memory, op};
use bytemuck::{bytes_of, cast_slice};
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
            op::ClearFallen => {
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
