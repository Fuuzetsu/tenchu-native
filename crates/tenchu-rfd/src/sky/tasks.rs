//! Shared stage, sky and background task inputs bound at startup.
use crate::{
    graphics::{
        packet::{Sprite, fixed},
        queue::Blend,
    },
    host::{Host, Memory, op},
    math::{self, Matrix},
    tasks::{Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub(crate) struct Bindings {
    pub(crate) signals: u32,
    pub(crate) active: u32,
    pub(crate) areas: u32,
    pub(crate) blocks: u32,
    camera: u32,
    view: u32,
    viewport: u32,
    pub(crate) projection: u32,
    moon: u32,
    pub(crate) cut: u32,
    pub(crate) event: u32,
    pub(crate) mode: u32,
    pub(crate) mission: u32,
    pub(crate) loaded: u32,
    pub(crate) view_mode: u32,
    pub(crate) view_projection: u32,
    pub(crate) display: u32,
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn sky_task(&mut self, ram: &mut Memory<'_>, service: u32, id: u32) -> Result<()> {
        let data = self.sky_data;
        let end = ram.read::<u32>(data.signals)? & 1 != 0;
        match service {
            op::UpdateSky => {
                self.request(ram, service, [0; 4])?;
            }
            op::StopLandscape if end => {
                self.request(ram, service, [id, 0, 0, 0])?;
            }
            op::StopLandscape => {}
            op::UpdateMoon if end => {
                Tasks::destroy(ram, id)?;
                ram.write(data.moon, &[0; 4])?;
            }
            op::UpdateMoon => {
                let stage = ram.read::<u16>(id + 34)?;
                let (eye, visible, opening) = if stage == 3 {
                    let player = ram.read::<u32>(ram.read::<u32>(data.mission)? + 60)?;
                    let x = ram.read::<f32>(player + 32)?;
                    let eye = ram.read(ram.read::<u32>(data.camera)?)?;
                    let visible = !(x >= 10500. || self.tasks.gameplay_suspended());
                    let opening = ram.read::<u16>(data.mode)? == 5
                        && ram.read::<i16>(data.cut)? == 0
                        && ram.read::<i8>(data.event)? == 0;
                    (eye, visible, opening)
                } else {
                    ([0.; 3], true, false)
                };
                let active = self.sky.moon.update(stage, eye, visible, opening)?;
                ram.write(data.moon, bytes_of(&active))?;
            }
            op::AreaMoon if end => Tasks::destroy(ram, id)?,
            op::AreaMoon => self.project_moon(ram, id)?,
            // All four background work hooks are no-ops in the Xbox game.
            // Keep the loop index and both release ticks.
            op::Background if end => {
                ram.write(id + 36, &[0; 2])?;
                ram.write(id, bytes_of(&[callback(op::DropBackground), 0]))?;
            }
            op::Background => {
                if ram.read::<u32>(data.active)? != 0 {
                    let count = ram.read::<u32>(id + 32)?;
                    ram.write(id + 36, bytes_of(&(count as u16)))?;
                }
            }
            op::DropBackground => {
                if ram.read::<u16>(id + 36)? == 0 {
                    let count = ram.read::<u32>(id + 32)?;
                    ram.write(id + 36, bytes_of(&(count as u16).wrapping_add(1)))?;
                } else {
                    Tasks::destroy(ram, id)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }

    fn project_moon(&mut self, ram: &mut Memory<'_>, id: u32) -> Result<()> {
        let data = self.sky_data;
        if ram.read::<u32>(data.areas)? & ram.read::<u32>(id + 216)? == 0 {
            return Ok(());
        }
        let mut sprite: Sprite = ram.read(id + 224)?;
        if ram.read::<u16>(id + 32)? == 0 {
            sprite.flags = 0x158;
            sprite.region([0, 0, 0x7f0, 0x7f0]);
            sprite.rgba = 0xff808080;
            ram.write(id + 40, bytes_of(&2370f32))?;
            ram.write(id + 32, bytes_of(&1u16))?;
        }
        let eye = ram.read::<[f32; 4]>(ram.read(data.camera)?)?;
        let mut shift = math::IDENTITY;
        shift[3][..3].copy_from_slice(&eye[..3]);
        let lens = crate::camera::moon_lens(ram, data.viewport)?;
        let view: Matrix = ram.read(data.view)?;
        let projection = math::multiply(shift, math::multiply(view, lens));
        ram.write(id + 136, bytes_of(&projection))?;
        ram.write(data.projection, bytes_of(&projection))?;
        let offset = ram.read::<[f32; 4]>(id + 200)?;
        let mut point = eye;
        for i in 0..4 {
            point[i] += offset[i];
        }
        ram.write(id + 56, bytes_of(&point))?;
        // projectOutside uses rows and tests x > min OR x < max, which
        // accepts every x. Its integer W is then read back as a float.
        let [x, y, z, w] =
            projection.map(|[a, b, c, d]| a * point[0] + b * point[1] + c * point[2] + d);
        let inv = 1. / w;
        let projected_w = (w * inv) as i32;
        let radius = ram.read::<f32>(id + 40)?;
        let diameter = fixed(radius * 500. * f32::from_bits(projected_w as u32));
        ram.write(id + 36, bytes_of(&diameter))?;
        let (x, y, z) = (fixed(x * inv), fixed(y * inv), (z * inv) as i32);
        let (dx, dy) = (diameter >> 1, diameter >> 2);
        sprite.corners[0] = [x.wrapping_sub(dx), y.wrapping_sub(dy), z, projected_w];
        sprite.corners[1] = [
            x.wrapping_add(dx),
            y.wrapping_add(dy),
            z,
            sprite.corners[1][3],
        ];
        ram.write(id + 224, bytes_of(&sprite))?;
        let queue = &mut self.graphics.queue;
        queue.select(ram.read(id + 220)?)?;
        queue.blend = Blend::Translucent;
        queue.sprite(&sprite);
        Ok(())
    }
}
