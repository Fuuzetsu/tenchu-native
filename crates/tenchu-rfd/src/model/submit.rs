//! Render requests update the model even if it is already linked for
//! the current frame. Actor draws and older props use different keys.
pub(crate) mod needle;
use super::{
    Matrix, Memory, NO_MOTION,
    draw_list::{self, List},
    math, slots,
};
use crate::host::op;
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct World {
    list: List,
    resources: u32,
    projection: u32,
    pub(super) bounds: u32,
    pub(super) frame: u32,
    pub(super) fade: i32,
    pub(super) split: u32,
    pub(super) display: u32,
    pub(super) end: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Submission {
    pub(super) highlight: i32,
    pub(super) deferred: super::stage::Queue,
    views: [Matrix; 2],
}

pub(crate) fn attach(
    ram: &mut Memory<'_>,
    model: u32,
    parent: u32,
    joint: u16,
    mode: u16,
) -> Result<()> {
    ram.write(model + 68, bytes_of(&parent))?;
    ram.write(model + 218, bytes_of(&[mode, joint]))
}

pub(crate) fn lights(
    ram: &mut Memory<'_>,
    model: u32,
    [a, b, c, d, ambient]: [u16; 5],
) -> Result<()> {
    ram.write(model + 352, bytes_of(&[a, b, c, d]))?;
    if ram.read::<u16>(model + 382)? != 8 {
        ram.write(model + 382, bytes_of(&ambient))?;
    }
    Ok(())
}

pub(super) fn transformed_bounds(ram: &mut Memory<'_>, model: u32, scratch: u32) -> Result<()> {
    let transform: Matrix = ram.read(model + 288)?;
    ram.write(scratch, bytes_of(&transform))?;
    let bounds = ram.read::<[[f32; 4]; 2]>(model + 224)?;
    ram.write(
        model + 256,
        bytes_of(&bounds.map(|v| math::transform(&transform, v))),
    )
}

pub(crate) fn update_bounds(ram: &mut Memory<'_>, model: u32, scratch: u32) -> Result<()> {
    if ram.read::<u32>(model + 80)? & NO_MOTION != 0 {
        return transformed_bounds(ram, model, scratch);
    }
    let [x, y, z] = ram.read::<[f32; 3]>(model + 112)?;
    let bounds = ram.read::<[[f32; 4]; 2]>(model + 224)?;
    ram.write(
        model + 256,
        bytes_of(&bounds.map(|[a, b, c, w]| [x + a, y + b, z + c, w])),
    )
}

impl Submission {
    pub(super) fn draw(
        &self,
        ram: &mut Memory<'_>,
        priorities: &[u16],
        world: &World,
        model: u32,
        mut mode: u32,
        mut actor: bool,
    ) -> Result<u32> {
        if world.fade == 128 {
            return Ok(u32::MAX);
        }
        let id = u32::from(ram.read::<u16>(model + 216)?);
        if !actor {
            if id == 94 {
                mode = 0x1002;
            } else {
                actor = ram.read::<u32>(model + 364)? == super::motion::NEW;
            }
        }
        let mut flags = ram.read::<u32>(model + 76)?;
        if actor
            && ram.read::<u32>(model + 32)?
                != ram.read::<u32>(world.resources + id * slots::SIZE)?
        {
            if ram.read::<u32>(model + 376)?.wrapping_add(3) < world.frame {
                // Request a fresh appearance before marking the skipped draw.
                return Ok(0x80000000);
            }
            ram.write(model + 76, bytes_of(&(flags | 0x1000)))?;
            return Ok(u32::MAX);
        }
        world.list.count(ram, false)?;
        ram.write(model + 372, bytes_of(&world.frame))?;
        ram.write(world.projection, bytes_of(&self.views[0]))?;
        let mut key = math::transform(&self.views[0], ram.read(model + 112)?)[2] as i32;
        if mode & 0x800 != 0 {
            key = key.clamp(0, 0x7fffff00);
        }
        let priority = if actor {
            update_bounds(ram, model, world.bounds)?;
            mode |= 0x4000;
            if flags & 0x40000 != 0 {
                mode |= 0x5000;
            }
            if flags & 0x3000 != 0 {
                ram.write(model + 76, bytes_of(&(flags & !0x1000)))?;
                world.list.count(ram, true)?;
                return Ok(u32::MAX);
            }
            u32::from(
                *priorities
                    .get(id as usize)
                    .ok_or_else(|| format!("Invalid RFD model priority {id}"))?,
            )
        } else {
            id
        };
        if actor || mode & 0x800 != 0 {
            flags |= if world.split != 0 { 0x300 } else { 0x100 };
            ram.write(model + 76, bytes_of(&flags))?;
        }
        world.list.queue(ram, model, mode, priority)?;
        ram.write(model + 376, bytes_of(&world.frame))?;
        Ok((key >> 8) as u32)
    }

    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        priorities: &[u16],
        service: u32,
        args: [u32; 4],
    ) -> Result<u32> {
        let [a, b, c, d] = args;
        match service {
            op::InitModelList..=op::SubmitModelNode => {
                return draw_list::request(ram, service, args);
            }
            op::SaveModelProjection => {
                if c == 0 {
                    self.views = [ram.read(a)?, ram.read(b)?];
                }
            }
            op::ModelBounds => update_bounds(ram, a, b)?,
            op::AttachModel => attach(ram, a, b, c as u16, d as u16)?,
            op::ModelLights => lights(ram, a, ram.read(b)?)?,
            op::DrawModel => return self.draw(ram, priorities, &ram.read(a)?, b, c, d != 0),
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn displaced_bounds_keep_local_w_but_fixed_models_use_it_for_translation() -> Result<()> {
        let mut ram = Memory(&mut [0; 1024]);
        let model = 64;
        let mut matrix = math::IDENTITY;
        matrix[3] = [10., 20., 30., 1.];
        ram.write(model + 112, bytes_of(&matrix[3]))?;
        ram.write(model + 288, bytes_of(&matrix))?;
        ram.write(
            model + 224,
            bytes_of(&[[1f32, 2., 3., 0.], [4., 5., 6., 1.]]),
        )?;
        update_bounds(&mut ram, model, 640)?;
        assert_eq!(ram.read::<[f32; 4]>(model + 256)?, [11., 22., 33., 0.]);
        assert_eq!(ram.read::<Matrix>(640)?, [[0.; 4]; 4]);
        ram.write(model + 80, bytes_of(&NO_MOTION))?;
        update_bounds(&mut ram, model, 640)?;
        assert_eq!(ram.read::<[f32; 4]>(model + 256)?, [1., 2., 3., 0.]);
        assert_eq!(ram.read::<[f32; 4]>(model + 272)?, [14., 25., 36., 1.]);
        assert_eq!(ram.read::<Matrix>(640)?, matrix);
        Ok(())
    }
}
