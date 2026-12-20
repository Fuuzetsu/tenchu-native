//! Heart prop attached to the victim for the duration of the original action.
use crate::{
    blood::Cut,
    host::{Host, Memory, op},
    math, model,
    tasks::{Spec, Tasks},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Heart {
    actor: u32,
    action: u32,
    joint: i16,
    beat_delay: i16,
    remaining: f32,
    phase: i16,
    beat: i16,
    offset: f32,
    rate: f32,
    cut_delay: i16,
    unused: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    world: u32,
    motion: u32,
    bounds: u32,
    cloth: u32,
    device: u32,
    path: u32,
    eye: u32,
    callbacks: u32,
    display: u32,
    region: u32,
    end: u32,
    alternate: u32,
}

impl Heart {
    fn pulse(&mut self) -> f32 {
        match self.beat {
            0 => {
                self.beat = 1;
                self.beat_delay = 40;
                1.2
            }
            1 => {
                self.beat = 2;
                1.18
            }
            2 => {
                self.beat = 3;
                1.16
            }
            _ => {
                self.beat_delay -= 1;
                if self.beat_delay < 0 {
                    self.beat = 0;
                }
                1.
            }
        }
    }

    fn update<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        task: u32,
        s: &Scene,
    ) -> Result<bool> {
        let model = task + 32;
        let parent = self.actor + 160;
        if self.phase == 0 {
            host.request(ram, op::InitFileProp, [model, s.device, s.path, 0])?;
            self.phase = 1;
        }
        if self.phase == 1 {
            ram.write(task + 4, bytes_of(&s.alternate))?;
            ram.write(model + 358, bytes_of(&30u16))?;
            ram.write(model + 128, bytes_of(&[PI, 0., 0., 0.]))?;
            ram.write(model + 112, bytes_of(&[0f32, 4., 0., 1.]))?;
            host.request(ram, op::AttachModel, [model, parent, self.joint as u32, 0])?;
            ram.write(model + 380, &[128, 128])?;
            host.request(ram, op::BaseMotion, [model, s.motion, 0, 0])?;
            self.rate = 0.2;
            self.phase = 2;
        }
        if self.phase == 100 {
            host.request(ram, op::DropAppearance, [model, s.cloth, 0, 0])?;
            self.phase = 101;
            return Ok(false);
        }
        if self.phase == 101 {
            Tasks::destroy(ram, task)?;
            return Ok(false);
        }
        if s.end == 0 {
            self.remaining -= 1.;
        }
        if s.end != 0 || ram.read::<u32>(self.actor + 808)? != self.action || self.remaining < 1. {
            ram.write(task + 4, &[0; 4])?;
            self.phase = 100;
            return Ok(false);
        }
        self.cut_delay -= 1;
        if self.cut_delay < 0 {
            if s.region <= 1 {
                let eye = Vec3::from_array(ram.read(s.eye)?);
                let delta = normalize(eye - model::joint(ram, parent, 5)?);
                let angle = math::wrap(host.rng.unit() * TAU);
                let v = math::transform(&math::rotation_y(angle), delta.extend(0.).to_array());
                host.blood.schedule_cut(
                    ram,
                    &mut host.pool,
                    &mut host.tasks,
                    ram.read(s.callbacks)?,
                    Cut {
                        model: parent,
                        joint: 5,
                        flags: 0,
                        direction: Vec3::from_slice(&v),
                        mode: s.region,
                        streams_only: false,
                    },
                )?;
            }
            self.cut_delay = host.rng.below(40) as i16 + 10;
        }

        let pulse = self.pulse();
        let mut local = math::multiply(
            math::rotation_x(ram.read(model + 128)?),
            math::rotation_y(ram.read(model + 132)?),
        );
        local[3] = ram.read(model + 112)?;
        let basis = model::attachment(
            ram,
            parent,
            self.joint as u32,
            s.display,
            host.files.rig.tables.axes,
        )?;
        let mut matrix = math::multiply(local, basis);
        for row in &mut matrix[..3] {
            for value in &mut row[..3] {
                *value *= pulse;
            }
        }
        ram.write(model + 288, bytes_of(&matrix))?;
        host.request(ram, op::ResetJoints, [model, 0, 0, 0])?;
        Ok(true)
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if service == op::Heart {
        let [callback, region, pal] = ram.read::<[u32; 3]>(d)?;
        if region == 4 {
            return Ok(0);
        }
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate: 0,
                group: 2,
                priority: 20000,
                size: 472,
                label: *b"Hear",
            },
        )?;
        let state = Heart {
            actor: a,
            action: ram.read(a + 808)?,
            joint: b as i16,
            remaining: f32::from_bits(c) * if pal != 0 { 0.83 } else { 1. },
            ..Heart::zeroed()
        };
        ram.write(task + 440, bytes_of(&state))?;
        return Ok(task);
    }
    let s = ram.read::<Scene>(b)?;
    let model = a + 32;
    if c != 0 {
        let mut state = ram.read::<Heart>(a + 440)?;
        let active = state.update(host, ram, a, &s)?;
        ram.write(a + 440, bytes_of(&state))?;
        if !active {
            return Ok(0);
        }
    } else if s.region <= 1 {
        host.request(ram, op::AdvanceModel, [model, s.motion, 0, 0])?;
    } else {
        return Ok(0);
    }
    host.request(ram, op::ModelBounds, [model, s.bounds, 0, 0])?;
    if s.region <= 1 {
        host.request(ram, op::DrawModel, [s.world, model, 0x1002, 0])?;
    }
    Ok(0)
}
