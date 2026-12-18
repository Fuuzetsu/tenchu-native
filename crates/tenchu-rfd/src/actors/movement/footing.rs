//! Careful steps discard unsupported axes separately. Ceiling traversal
//! also samples the final, clipped position to place the hanging model.
use super::*;
use crate::terrain::{OPPOSING, Push, normalize};
use glam::Vec3;

impl Step {
    pub(super) fn footing(
        &self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        terrain: &Terrain,
        actor: u32,
        ceiling: bool,
    ) -> Result<u32> {
        let start = ram.read::<[f32; 4]>(actor + PREVIOUS)?;
        let requested = ram.read::<[f32; 4]>(actor + MOTION)?;
        let radius = ram.read::<f32>(actor + 64)?;
        let depth = if ceiling {
            ram.read::<f32>(actor + 68)?.abs() - 15.
        } else {
            60.
        };
        let mut p = start;
        p[0] += requested[0];
        p[2] += requested[2];
        if !ceiling {
            p[1] += requested[1];
            p[3] += requested[3];
        }
        p[1] -= depth;
        ram.write(actor + 32, bytes_of(&p))?;
        let (mask, terrain_push) = terrain.push(ram, actor, self.work, self.spacing)?;
        let mut movement = requested;
        let mut result = 0;
        let mut push = Push::default();
        let mut changed = false;
        if ceiling {
            result = mask & !OPPOSING;
            if result != 0 {
                push.merge(terrain_push);
                changed = true;
            }
        } else {
            movement = ram.read(actor + MOTION)?;
            push.add(movement[0], movement[2]);
        }
        p = start;
        p[1] -= depth;
        let travel = Vec3::new(movement[0], 0., movement[2]);
        let delta = normalize(travel) * (travel.length() + radius);
        let mut normal = ram.read::<[f32; 4]>(actor + 744)?;
        for hit in stage.wall_contacts(Vec3::from_slice(&p), delta, radius, 0x840000, false) {
            if let Some(index) = hit.index {
                ram.write(self.index, bytes_of(&index))?;
            } else if hit.distance >= radius {
                continue;
            }
            if ceiling && hit.normal.y >= 0.4 {
                continue;
            }
            let overlap = radius - hit.distance;
            push.add(hit.normal.x * overlap, hit.normal.z * overlap);
            if !ceiling {
                for (i, value) in normal[..3].iter_mut().enumerate() {
                    *value += hit.normal[i];
                }
                normal[3] = 0.;
            } else if hit.index.is_none() {
                result = 3;
            }
            changed = true;
        }
        if changed {
            let [x, z] = push.shift();
            if ceiling {
                movement[0] += x;
                movement[2] += z;
                // Only the Z pair sets this flag on the ceiling path.
                if push.opposing_z() {
                    result |= OPPOSING;
                }
            } else {
                movement[0] = x;
                movement[2] = z;
                result |= 3;
                ram.write(actor + 744, bytes_of(&normal))?;
            }
        }

        let (ahead, lift, dy, mask) = if ceiling {
            (50., 15., -depth * 2., 0x840000)
        } else {
            (10., 90., 150., 0x20000)
        };
        let delta = Vec3::new(0., dy, 0.);
        for (i, bit) in [(0, 1), (2, 2)] {
            if movement[i] == 0. {
                continue;
            }
            p[0] = start[0];
            p[1] = start[1] - lift;
            p[i] = start[i] + movement[i] + if movement[i] > 0. { ahead } else { -ahead };
            let origin = Vec3::from_slice(&p);
            if stage.surface_line(origin, delta, mask, true).is_none()
                && (ceiling || terrain.unsafe_footing(origin))
            {
                movement[i] = 0.;
                result |= bit;
            }
        }
        if ceiling {
            p[0] = start[0] + movement[0];
            p[1] = start[1] - 15.;
            p[2] = start[2] + movement[2];
            if let Some(hit) = stage.surface_line(Vec3::from_slice(&p), delta, mask, true) {
                ram.write(actor + MODEL + 4, bytes_of(&hit.point.y))?;
            }
        }
        ram.write(actor + 32, bytes_of(&p))?;
        ram.write(actor + MOTION, bytes_of(&movement))?;
        Ok(result)
    }
}
