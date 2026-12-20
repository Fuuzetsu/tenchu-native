//! The legacy props share the current stage's motion and submission lists.
use super::{
    motion::Scene,
    submit::{self, World},
};
use crate::host::{Host, Memory, op};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Bindings {
    world: World,
    motion: Scene,
    frame: u32,
    fade: u32,
    display: u32,
    device: u32,
    files: u32,
    cloth: u32,
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn load_prop(
        &mut self,
        ram: &mut Memory<'_>,
        model: u32,
        file: u32,
        mode: u32,
    ) -> Result<()> {
        let b = self.props_frame;
        let path = ram.read(b.files + file * 4)?;
        self.request(
            ram,
            op::InitFileProp,
            [model, ram.read(b.device)?, path, mode],
        )?;
        Ok(())
    }

    pub(crate) fn release_prop(&mut self, ram: &mut Memory<'_>, model: u32) -> Result<()> {
        self.request(
            ram,
            op::DropAppearance,
            [model, self.props_frame.cloth, 0, 0],
        )?;
        Ok(())
    }

    pub(crate) fn draw_prop(&mut self, ram: &mut Memory<'_>, model: u32, mode: u32) -> Result<()> {
        let b = self.props_frame;
        let mut motion = b.motion;
        motion.mode = u32::from(ram.read::<u16>(self.sky_data.mode)?);
        motion.display = ram.read(b.display)?;
        motion.flags = ram.read(self.layout.flags)?;
        motion.advance(
            ram,
            &mut self.collision,
            &self.terrain,
            model,
            &self.files.rig,
        )?;
        let mut world = b.world;
        world.frame = ram.read(b.frame)?;
        world.fade = i32::from(ram.read::<i16>(b.fade)?);
        world.split = motion.flags & 0x4000000;
        world.display = motion.display;
        world.end = ram.read::<u32>(self.sky_data.signals)? & 1;
        submit::update_bounds(ram, model, world.bounds)?;
        self.submission
            .draw(ram, &self.files.priorities, &world, model, mode, false)?;
        Ok(())
    }
}
