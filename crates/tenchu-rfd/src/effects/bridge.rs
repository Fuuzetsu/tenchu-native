use super::View;
use crate::host::Memory;
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Frame {
    pub wind: u32,
    pub split: u32,
    online: u32,
    capture: [f32; 2],
    camera: [u32; 2],
    projection: [u32; 2],
    words: u32,
    offsets: u32,
    length: u32,
    effects: u32,
    callbacks: [u32; 3],
    pub transformed: u32,
}

impl Frame {
    pub fn view(&self, ram: &Memory<'_>, half: usize) -> Result<View> {
        let mut view = View::new(
            ram.read(self.camera[half])?,
            ram.read(self.projection[half])?,
            self.callbacks,
        );
        view.split = self.split != 0;
        view.online = self.online != 0;
        view.half = half;
        view.capture = self.capture;
        view.count = ram.read(self.effects + 4 * half as u32)?;
        view.length = ram.read(self.length + 4 * half as u32)?;
        Ok(view)
    }

    pub fn append(&self, ram: &mut Memory<'_>, view: &View) -> Result<()> {
        if view.offsets.is_empty() {
            return Ok(());
        }
        let half = view.half as u32;
        ram.write(
            self.words + 4 * (half * 65536 + view.length),
            cast_slice(&view.words),
        )?;
        ram.write(
            self.offsets + 4 * (half * 1024 + view.count),
            cast_slice(&view.offsets),
        )?;
        ram.write(
            self.length + 4 * half,
            bytes_of(&(view.length + view.words.len() as u32)),
        )?;
        ram.write(
            self.effects + 4 * half,
            bytes_of(&(view.count + view.offsets.len() as u32)),
        )
    }
}
