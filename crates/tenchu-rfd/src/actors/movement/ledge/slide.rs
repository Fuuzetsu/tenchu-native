//! Sliding sweeps across the ledge first, then probes ahead to decide
//! whether the hands have reached an end or a new edge.
use super::*;
use crate::{math::wrap, terrain::Push};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

fn bearing(x: f32, z: f32) -> f32 {
    wrap(x.atan2(z))
}

struct Slide {
    side: Vec3,
    yaw: f32,
    difference: f32,
    turn: f32,
    radius: f32,
    offset: f32,
    normal: Vec3,
    movement: [f32; 4],
    point: [f32; 4],
}

impl Slide {
    fn across(&mut self, ram: &mut Memory<'_>, stage: &mut Stage, index: u32) -> Result<bool> {
        let [x, _, z, _] = self.movement;
        let distance = (x * x + z * z).sqrt() + self.radius;
        let mut delta = self.side * -distance;
        delta.y = -(170. - self.offset);
        let origin = Vec3::from_slice(&self.point);
        let mut corrections = Push::default();
        let mut changed = false;
        for hit in stage.wall_contacts(origin, delta, self.radius, 0x840000, false) {
            let normal = hit.normal;
            if let Some(face) = hit.index {
                ram.write(index, bytes_of(&face))?;
                if normal.y < 0.6 {
                    return Ok(false);
                }
                self.difference = wrap(self.yaw - bearing(normal.x, normal.z));
                if self.difference.abs() > FRAC_PI_4 {
                    return Ok(false);
                }
                continue;
            }
            let dx = hit.point.x - origin.x;
            let dz = hit.point.z - origin.z;
            let separation = dx * dx + dz * dz;
            if separation >= distance * distance {
                continue;
            }
            if normal.y < 0.6 {
                self.difference = wrap(bearing(x, z) - bearing(normal.x, normal.z) - PI);
                if self.difference.abs() < FRAC_PI_4 {
                    return Ok(false);
                }
            }
            // Upward normals reuse the preceding angle. Without a line
            // contact it can still be the angle from an earlier sweep.
            if (self.difference + PI).abs() > FRAC_PI_4 {
                let depth = self.radius - separation.sqrt();
                corrections.add(normal.x * depth, normal.z * depth);
                self.normal += normal;
                changed = true;
            }
        }
        if changed {
            let [x, z] = corrections.sum();
            self.movement[0] += x;
            self.movement[2] += z;
        }
        Ok(true)
    }

    fn corner(&mut self, stage: &mut Stage, ledge: &mut Ledge, model: [f32; 4], forward: Vec3) {
        let delta = forward * (self.radius + 80.);
        for i in [0, 2] {
            self.point[i] = self.side[i] * self.radius * 0.8 + model[i] - forward[i] * 40.;
        }
        self.point[1] = model[1] + 30. - self.offset;
        let probe = |stage: &mut Stage, p: &[f32; 4]| {
            stage.surface_line(Vec3::from_slice(p), delta, 0x840000, true)
        };
        if let Some(first) = probe(stage, &self.point) {
            for i in [0, 2] {
                self.point[i] += -self.side[i] * 2. * self.radius * 0.8;
            }
            if let Some(second) = probe(stage, &self.point) {
                let tangent = second.point - first.point;
                ledge.target_heading = wrap(bearing(tangent.x, tangent.z) + self.turn);
            }
        }
    }

    fn ahead(
        &mut self,
        stage: &mut Stage,
        ledge: &mut Ledge,
        model: &mut [f32; 4],
        number: u32,
    ) -> u32 {
        let forward = Vec3::new(-self.yaw.sin(), 0., -self.yaw.cos());
        let (rise, depth) = if number == 5 { (45., 85.) } else { (40., 80.) };
        let reach = if ledge.small == 0 { 25. } else { 12.5 };
        self.point = std::array::from_fn(|i| model[i] + self.movement[i]);
        self.point[1] -= self.offset;
        self.point[0] += forward.x * reach;
        self.point[2] += forward.z * reach;
        self.point[1] -= rise;
        let delta = Vec3::new(forward.x * 7., depth, forward.z * 7.);
        if let Some(hit) = stage.surface_line(Vec3::from_slice(&self.point), delta, 0x20000, true) {
            if hit.flags & 0x10000 != 0 {
                self.normal.x = self.side.x;
                self.normal.z = self.side.z;
                return 3;
            }
            ledge.terrain = 0;
            if ledge.axial == 0 {
                model[1] = hit.point.y + self.offset;
            }
            if hit.flags & 2 != 0 || ledge.corner == 1 {
                self.corner(stage, ledge, *model, forward);
            }
            ledge.at_end = 0;
        } else {
            ledge.at_end = 1;
        }
        ledge.corner = 0;
        0
    }
}

impl Step {
    pub(in crate::actors::movement) fn slide(
        &self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        a: u32,
        number: u32,
    ) -> Result<u32> {
        let movement = ram.read::<[f32; 4]>(a + MOTION)?;
        if movement[0] == 0. && movement[2] == 0. {
            return Ok(0);
        }
        let mut ledge = ram.read::<Ledge>(a + LEDGE)?;
        ledge.terrain = 1;
        let mut model = ram.read::<[f32; 4]>(a + MODEL)?;
        let yaw = ram.read::<f32>(a + 292)?;
        let turn = if ram.read::<i32>(a + 792)? == 58 {
            -FRAC_PI_2
        } else {
            FRAC_PI_2
        };
        let angle = wrap(yaw + turn);
        let mut slide = Slide {
            side: Vec3::new(angle.sin(), 0., angle.cos()),
            yaw,
            difference: stage.slide_angle,
            turn,
            radius: ram.read(a + 64)?,
            offset: height_offset(ram, a)?,
            normal: Vec3::ZERO,
            movement,
            point: self.start,
        };
        slide.point[1] = model[1] + 140. - slide.offset;
        let clear = slide.across(ram, stage, self.index)?;
        stage.slide_angle = slide.difference;
        let mask = if clear {
            slide.ahead(stage, &mut ledge, &mut model, number)
        } else {
            0
        };
        if !clear || mask != 0 {
            slide.movement[0] = 0.;
            slide.movement[2] = 0.;
        }
        ram.write(a + 32, bytes_of(&slide.point))?;
        ram.write(a + 744, bytes_of(&slide.normal.extend(0.).to_array()))?;
        ram.write(a + MODEL + 4, bytes_of(&model[1]))?;
        ram.write(a + MOTION, bytes_of(&slide.movement))?;
        ram.write(a + LEDGE, bytes_of(&ledge))?;
        Ok(mask)
    }
}
