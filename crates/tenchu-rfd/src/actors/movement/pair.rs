//! Paired actors first follow the moving actor's collision correction,
//! then test a cylinder spanning both participants at their midpoint.
use super::*;
use crate::terrain::{Push, normalize};
use glam::Vec3;

type Vector = [f32; 4];

fn radius(ram: &Memory<'_>, a: u32) -> Result<f32> {
    let [min, max] = ram.read::<[Vector; 2]>(a + 416)?;
    let x = (min[0] - max[0]).abs();
    let z = (min[2] - max[2]).abs();
    Ok((if x > z { x } else { z }) * 0.5)
}

fn shift(ram: &mut Memory<'_>, actors: [u32; 2], [x, z]: [f32; 2]) -> Result<()> {
    for a in actors {
        for offset in [MODEL, CENTER] {
            let mut p = ram.read::<Vector>(a + offset)?;
            p[0] += x;
            p[2] += z;
            ram.write(a + offset, bytes_of(&p))?;
        }
    }
    Ok(())
}

struct Pair<'a, 'm> {
    ram: &'a mut Memory<'m>,
    actors: [u32; 2],
    step: &'a Step,
    stage: &'a mut Stage,
    terrain: &'a Terrain,
}

impl Pair<'_, '_> {
    fn sweep(
        &mut self,
        from: Vector,
        delta: Vec3,
        radius: f32,
        distance: f32,
        combined: bool,
    ) -> Result<(Push, bool)> {
        let (bounds, changed, hit) =
            self.stage
                .pair_push(Vec3::from_slice(&from), delta, radius, distance, combined);
        if let Some(index) = hit {
            self.ram.write(self.step.index, bytes_of(&index))?;
        }
        Ok((bounds, changed))
    }

    fn terrain(&mut self, position: Vector, radius: f32, bounds: &mut Push) -> Result<bool> {
        let a = self.actors[0];
        self.ram.write(a + 32, bytes_of(&position))?;
        self.ram.write(a + 64, bytes_of(&radius))?;
        self.ram.write(a + MOTION, &[0; 16])?;
        let (mask, push) = self
            .terrain
            .push(self.ram, a, self.step.work, self.step.spacing)?;
        if mask == 0 {
            return Ok(false);
        }
        bounds.merge(push);
        Ok(true)
    }

    fn first(&mut self, height: f32, radius: f32) -> Result<f32> {
        let a = self.actors[0];
        let movement = self.ram.read::<Vector>(a + MOTION)?;
        for offset in [CENTER, MODEL] {
            let mut p = self.ram.read::<Vector>(a + offset)?;
            for (value, inc) in p.iter_mut().zip(movement) {
                *value += inc;
            }
            self.ram.write(a + offset, bytes_of(&p))?;
        }
        let mut origin = self.ram.read::<Vector>(a + PREVIOUS)?;
        origin[1] = height;
        let current = self.ram.read::<Vector>(a + CENTER)?;
        let travel = Vec3::new(current[0] - origin[0], 0., current[2] - origin[2]);
        let change = self.ram.read::<u16>(a + 1408)?;
        let scale = if change & 16 != 0 { 1. } else { 0.5 };
        self.ram.write(a + 1408, bytes_of(&(change & !16)))?;
        let (axis, distance) = if travel == Vec3::ZERO {
            (Vec3::X, radius * scale)
        } else {
            (normalize(travel), travel.length() + scale * radius)
        };
        let (mut push, mut changed) =
            self.sweep(origin, axis * distance, radius, distance, false)?;
        // The reference writes point.w only on the diagonal path. Start
        // with zero so an axis-aligned step cannot read stale stack data.
        let mut w = 0.;
        if travel.x != 0. && travel.z != 0. {
            let step = (travel + axis * 20.).extend(0.).to_array();
            let (mut point, clipped) = self.terrain.clip_pair(origin, step, self.step.spacing);
            if clipped {
                for i in 0..4 {
                    origin[i] += step[i];
                    point[i] -= origin[i];
                }
                push.add(point[0], point[2]);
                origin[0] += point[0];
                origin[2] += point[2];
                changed = true;
            }
            w = point[3];
        }
        changed |= self.terrain(origin, radius, &mut push)?;
        if changed {
            shift(self.ram, self.actors, push.shift())?;
        }
        Ok(w)
    }

    fn combined(&mut self, height: f32, w: f32, radius: f32, old: [Vector; 2]) -> Result<()> {
        let [a, b] = self.actors;
        let current = self.ram.read::<Vector>(a + CENTER)?;
        let partner = self.ram.read::<Vector>(b + CENTER)?;
        let dx = partner[0] - current[0];
        let dz = partner[2] - current[2];
        let separation = (dx * dx + dz * dz).sqrt();
        let second = self::radius(self.ram, b)?;
        let span = (separation + radius + second) * 0.5;
        let center = [
            (current[0] + partner[0]) * 0.5,
            height,
            (current[2] + partner[2]) * 0.5,
            w,
        ];
        let first = self.ram.read::<Vector>(a + PREVIOUS)?;
        let other = self.ram.read::<Vector>(b + PREVIOUS)?;
        let from = [
            (first[0] + other[0]) * 0.5,
            height,
            (first[2] + other[2]) * 0.5,
            0.,
        ];
        let movement = Vec3::new(center[0] - from[0], 1., center[2] - from[2]);
        let axis = if movement.x == 0. && movement.z == 0. {
            Vec3::X
        } else {
            normalize(movement)
        };
        let delta = movement + axis * span;
        let (mut push, mut changed) = self.sweep(from, delta, span, separation, true)?;
        changed |= self.terrain(center, span, &mut push)?;
        if changed {
            if push.pinched(span.min(second) * 0.5) {
                for (offset, pos) in [MODEL, CENTER].into_iter().zip(old) {
                    self.ram.write(b + offset, bytes_of(&pos))?;
                }
                for actor in self.actors {
                    self.ram.write(actor + 768, &[0; 4])?;
                    unpair(self.ram, actor)?;
                }
            } else {
                shift(
                    self.ram,
                    self.actors,
                    push.shift().map(|amount| amount.clamp(-3., 3.)),
                )?;
            }
        }
        self.ram.write(a + 64, bytes_of(&radius))
    }
}

pub(super) fn resolve(
    ram: &mut Memory<'_>,
    a: u32,
    stage: &mut Stage,
    terrain: &Terrain,
    step: &Step,
) -> Result<()> {
    let b = ram.read::<u32>(a + PARTNER)?;
    let old = [ram.read(b + MODEL)?, ram.read(b + CENTER)?];
    let height = ram.read::<f32>(a + MODEL + 4)? - 60.;
    let radius = radius(ram, a)?;
    let mut pair = Pair {
        ram,
        actors: [a, b],
        stage,
        terrain,
        step,
    };
    let w = pair.first(height, radius)?;
    pair.combined(height, w, radius, old)
}
