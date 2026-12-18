//! The ground and air sweeps keep separate extrema on each side of the
//! body. Airborne motion has distinct upper and lower contact rules.
use super::*;
use crate::terrain::{OPPOSING, Push, normalize};
use glam::Vec3;

const NORMAL: u32 = 744;
const CHANGE: u32 = 1408;
const CEILING_Y: u32 = 1396;

fn overlap(radius: f32, distance: f32, point: Vec3, end: Vec3) -> Option<f32> {
    let depth = if radius > distance {
        distance
    } else {
        (point - end).length()
    };
    (radius > depth).then_some(radius - depth)
}

struct Response {
    push: Push,
    y: [f32; 2],
    normal: Vec3,
    movement: Vec3,
    radius: f32,
    change: u16,
    combat: u32,
    mask: u32,
}

impl Response {
    fn new(ram: &Memory<'_>, actor: u32) -> Result<Self> {
        let [x, y, z] = ram.read::<[f32; 3]>(actor + MOTION)?;
        let mut push = Push::default();
        push.add(x, z);
        Ok(Self {
            push,
            y: [y.min(0.), y.max(0.)],
            normal: Vec3::ZERO,
            movement: Vec3::new(x, y, z),
            radius: ram.read(actor + 64)?,
            change: ram.read(actor + CHANGE)?,
            combat: 0,
            mask: 0,
        })
    }

    fn sweep(&self, ram: &Memory<'_>, actor: u32, air: bool) -> Result<(Vec3, f32, bool)> {
        let step = Vec3::new(self.movement.x, 0., self.movement.z);
        let (axis, mut distance) = if step == Vec3::ZERO {
            let angle = ram.read::<f32>(actor + 292)?;
            (Vec3::new(-angle.sin(), 0., -angle.cos()), self.radius)
        } else {
            (normalize(step), step.length())
        };
        let check_end = step != Vec3::ZERO && distance >= 4.;
        if air && distance > self.movement.y.abs() {
            distance = self.movement.y.abs();
        }
        if step != Vec3::ZERO {
            distance += self.radius;
        }
        Ok((axis * distance, distance, check_end))
    }

    fn ground(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        stage: &mut Stage,
        step: &Step,
    ) -> Result<()> {
        let (delta, distance, check_end) = self.sweep(ram, actor, false)?;
        let mut point = step.start;
        if ram.read::<i32>(actor + 792)? == 60 {
            point[1] = ram.read::<f32>(actor + MODEL + 4)? - 60.;
        } else {
            point[1] -= 60. + self.movement.y;
        }
        point[3] = 1.;
        ram.write(actor + 32, bytes_of(&point))?;
        let origin = Vec3::from_slice(&point);
        let mut end = origin + self.movement;
        for hit in stage.wall_contacts(origin, delta, self.radius, 0x840000, false) {
            let depth = if let Some(index) = hit.index {
                ram.write(step.index, bytes_of(&index))?;
                distance - hit.distance
            } else if self.radius > hit.distance {
                self.radius - hit.distance
            } else if check_end {
                let depth = (hit.point - end).length();
                if depth >= self.radius {
                    continue;
                }
                self.radius - depth
            } else {
                continue;
            };
            if hit.flags & 32 != 0 {
                self.combat |= 0x1000;
            }
            let push = hit.normal * depth;
            if hit.index.is_some() {
                end.x += push.x;
                end.z += push.z;
            } else if hit.normal.y.abs() >= 0.9 {
                continue;
            }
            self.normal += hit.normal;
            self.push.add(push.x, push.z);
            self.mask = 3;
        }
        Ok(())
    }

    fn air(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        stage: &mut Stage,
        step: &Step,
    ) -> Result<()> {
        let (mut delta, distance, _) = self.sweep(ram, actor, true)?;
        let mut ceiling = ram.read::<f32>(actor + 420)?;
        let height = ram.read::<f32>(actor + 68)?.abs();
        let margin = if ram.read::<u32>(actor + STATE)? & 32 != 0 {
            30.
        } else {
            10.
        };
        let reach = self.radius.max(60.);
        for upper in [true, false] {
            let mut point = step.start;
            let mask = if upper {
                point[1] += -height + self.radius - margin;
                delta.y = -20.;
                0x840000
            } else {
                point[1] -= reach;
                delta = Vec3::new(0., distance.max(reach + self.movement.y), 0.);
                0x860000
            };
            ram.write(actor + 32, bytes_of(&point))?;
            let origin = Vec3::from_slice(&point);
            let mut end = origin + self.movement;
            for hit in stage.wall_contacts(origin, delta, self.radius, mask, true) {
                if let Some(index) = hit.index {
                    ram.write(step.index, bytes_of(&index))?;
                    if !upper && hit.flags & 32 != 0 {
                        self.combat |= 0x1000;
                    }
                }
                let Some(mut amount) = overlap(self.radius, hit.distance, hit.point, end) else {
                    continue;
                };
                if hit.flags & 32 != 0 {
                    self.combat |= 0x1000;
                }
                if hit.flags & 0x8000 != 0 {
                    self.change |= 2;
                }
                self.mask |= 16;
                if upper {
                    if hit.normal.y > 0.7 {
                        ceiling = hit.point.y;
                        self.change |= 1;
                        self.mask |= 4;
                    } else {
                        self.normal += hit.normal;
                        self.mask |= 3;
                    }
                    // Even if the endpoint brought the line into range, the
                    // upper correction uses the original intersection distance.
                    if hit.index.is_some() {
                        amount = self.radius - hit.distance;
                    }
                } else {
                    self.normal += hit.normal;
                    if hit.index.is_none() {
                        if hit.flags & 0x840000 != 0 {
                            self.mask |= 3;
                        }
                        self.normal += hit.normal;
                    }
                }
                let push = hit.normal * amount;
                if hit.index.is_some() {
                    end += push;
                }
                self.push.add(push.x, push.z);
                if self.y[0] > push.y {
                    self.y[0] = push.y;
                } else if push.y > self.y[1] {
                    self.y[1] = push.y;
                }
            }
        }
        ram.write(actor + CEILING_Y, bytes_of(&ceiling))?;
        ram.write(actor + CHANGE, bytes_of(&self.change))
    }

    fn apply(self, ram: &mut Memory<'_>, actor: u32) -> Result<u32> {
        flags(ram, actor + 1228, 0, self.combat)?;
        ram.write(actor + NORMAL, bytes_of(&self.normal.extend(0.).to_array()))?;
        if self.mask != 0 {
            let [x, z] = self.push.shift();
            let y = if self.mask & 16 != 0 {
                self.y[0] + self.y[1]
            } else {
                self.movement.y
            };
            ram.write(actor + MOTION, bytes_of(&[x, y, z]))?;
        }
        Ok(self.mask)
    }
}

impl Step {
    pub(super) fn terrain_walls(
        &self,
        ram: &mut Memory<'_>,
        actor: u32,
        terrain: &Terrain,
    ) -> Result<u32> {
        let mut start = self.start;
        if ram.read::<i32>(actor + 792)? == 60 {
            start[1] = ram.read::<f32>(actor + MODEL + 4)? - 60.;
        } else {
            start[1] -= 60.;
        }
        let mut movement = ram.read::<[f32; 4]>(actor + MOTION)?;
        let mut normal = ram.read::<[f32; 4]>(actor + NORMAL)?;
        let mask = terrain.clip_steps(
            Vec3::from_slice(&start),
            &mut movement,
            &mut normal,
            ram.read(actor + 64)?,
            self.spacing,
        );
        if mask != 0 {
            ram.write(actor + NORMAL, bytes_of(&normal))?;
            ram.write(actor + MOTION, bytes_of(&movement))?;
        }
        let end: [f32; 4] = std::array::from_fn(|i| start[i] + movement[i]);
        ram.write(actor + 32, bytes_of(&end))?;
        let (push, _) = terrain.push(ram, actor, self.work, self.spacing)?;
        Ok(mask | (push & !OPPOSING))
    }

    pub(super) fn walls(
        &self,
        ram: &mut Memory<'_>,
        actor: u32,
        stage: &mut Stage,
        terrain: &Terrain,
        air: bool,
    ) -> Result<u32> {
        let mut response = Response::new(ram, actor)?;
        if air {
            response.air(ram, actor, stage, self)?;
        } else {
            response.ground(ram, actor, stage, self)?;
        }
        Ok(response.apply(ram, actor)? | self.terrain_walls(ram, actor, terrain)?)
    }
}

impl Movement<'_, '_> {
    pub(super) fn clip(&mut self, argument: u32) -> Result<u32> {
        let actor = self.actor;
        let (ram, stage, terrain) = (&mut *self.ram, &mut *self.stage, &*self.terrain);
        let [start, delta] = ram.read::<[u32; 2]>(argument)?;
        let mut step = Step::new(&self.check);
        step.start = ram.read(start)?;
        let saved = ram.read::<[f32; 4]>(actor + 32)?;
        let movement = ram.read::<[f32; 4]>(actor + MOTION)?;
        let mut requested = ram.read::<[f32; 4]>(delta)?;
        ram.write(actor + MOTION, bytes_of(&requested))?;
        let mask = step.walls(ram, actor, stage, terrain, false)?;
        if mask & 1 != 0 {
            requested[0] = ram.read(actor + MOTION)?;
        }
        if mask & 2 != 0 {
            requested[2] = ram.read(actor + MOTION + 8)?;
        }
        let [x, y, z, _] = step.start;
        let origin = Vec3::new(x + requested[0], y - 60., z + requested[2]);
        let floor = stage
            .surface_line(origin, Vec3::new(0., 60., 0.), 0x20000, false)
            .map_or_else(|| terrain.height(origin, false).0, |hit| hit.point.y);
        if y > floor {
            requested[1] = floor - y;
        }
        ram.write(delta, bytes_of(&requested))?;
        ram.write(actor + MOTION, bytes_of(&movement))?;
        ram.write(actor + 32, bytes_of(&saved))?;
        Ok(mask)
    }
}
