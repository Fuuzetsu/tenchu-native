use super::{
    View,
    flare::{Camera, angles},
};
use crate::host::Memory;
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::{Result, darkness::lighting::flares::Flares};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Frame {
    wind: u32,
    pub split: u32,
    online: u32,
    capture: [f32; 2],
    camera: [u32; 2],
    projection: [u32; 2],
    words: u32,
    offsets: u32,
    length: u32,
    effects: u32,
    cameras: [u32; 2],
}

impl Frame {
    pub(crate) fn clear(&self, ram: &mut Memory<'_>) -> Result<()> {
        ram.write(self.length, &[0; 8])?;
        ram.write(self.effects, &[0; 8])
    }

    pub(crate) fn sample(
        &mut self,
        ram: &Memory<'_>,
        flags: u32,
        wind: u32,
        cameras: [u32; 2],
        size: [u32; 2],
    ) -> Result<()> {
        self.split = u32::from(ram.read::<u32>(flags)? & 0x4000000 != 0);
        let active = ram.read::<u32>(wind)?;
        self.wind = if active == 0 { 0 } else { active + 32 };
        self.cameras = [ram.read(cameras[0])?, ram.read(cameras[1])?];
        self.capture = [ram.read(size[0])?, ram.read(size[1])?];
        Ok(())
    }

    pub fn cursors(&self, ram: &Memory<'_>) -> Result<[u32; 2]> {
        let mut cursor = [self.words + 4 * ram.read::<u32>(self.length)?, 0];
        if self.split != 0 {
            cursor[1] = self.words + 4 * (65536 + ram.read::<u32>(self.length + 4)?);
        }
        Ok(cursor)
    }

    pub fn tag(
        &self,
        ram: &Memory<'_>,
        effects: &mut crate::graphics::Effects,
        starts: [u32; 2],
        layer: crate::EffectLayer,
    ) -> Result<()> {
        if layer != crate::EffectLayer::None {
            for (start, end) in starts.into_iter().zip(self.cursors(ram)?) {
                if start < end {
                    effects.push((start..end, layer));
                }
            }
        }
        Ok(())
    }
    pub fn wind_vector(&self, ram: &Memory<'_>) -> Result<Option<[f32; 4]>> {
        (self.wind != 0).then(|| ram.read(self.wind)).transpose()
    }

    pub fn wind(&self, ram: &Memory<'_>) -> Result<Option<Vec3>> {
        (self.wind != 0)
            .then(|| ram.read(self.wind).map(Vec3::from_array))
            .transpose()
    }

    pub fn eye(&self, ram: &Memory<'_>, half: usize) -> Result<[f32; 4]> {
        ram.read(self.cameras[half])
    }

    pub fn primary_yaw(&self, ram: &Memory<'_>) -> Result<f32> {
        ram.read(self.cameras[0] + 20)
    }

    pub fn camera(&self, ram: &Memory<'_>, half: usize) -> Result<Camera> {
        let addr = self.cameras[half];
        Ok(Camera {
            eye: Vec3::from_array(ram.read(addr)?),
            target: Vec3::from_array(ram.read(addr + 64)?),
        })
    }

    pub fn flare(
        ram: &mut Memory<'_>,
        flares: &Flares,
        [addr, id, strength, p]: [u32; 4],
    ) -> Result<u32> {
        ram.read::<Frame>(addr)?
            .project_flare(ram, flares, id, f32::from_bits(strength), p)
    }

    pub(super) fn project_flare(
        &self,
        ram: &mut Memory<'_>,
        flares: &Flares,
        id: u32,
        strength: f32,
        p: u32,
    ) -> Result<u32> {
        self.lens(ram, flares, id, strength, Vec3::from_array(ram.read(p)?))?;
        Ok(0)
    }
    pub(super) fn lens(
        &self,
        ram: &mut Memory<'_>,
        flares: &Flares,
        id: u32,
        strength: f32,
        p: Vec3,
    ) -> Result<()> {
        let frame = self;
        let layers = flares
            .patterns
            .get((id & 0x7fffffff) as usize)
            .ok_or("Unknown RFD lens flare")?;
        let rotation = if id & 0x80000000 == 0 {
            p.truncate()
        } else {
            angles(p - frame.camera(ram, 0)?.eye)
        };
        for half in 0..=usize::from(frame.split != 0) {
            let mut view = frame.view(ram, half)?;
            frame
                .camera(ram, half)?
                .directional(&mut view, layers, strength, rotation);
            frame.append(ram, &view)?;
        }
        Ok(())
    }

    pub fn view(&self, ram: &Memory<'_>, half: usize) -> Result<View> {
        let mut view = View::new(
            ram.read(self.camera[half])?,
            ram.read(self.projection[half])?,
        );
        view.split = self.split != 0;
        view.online = self.online != 0;
        view.half = half;
        view.capture = self.capture;
        view.count = ram.read(self.effects + 4 * half as u32)?;
        view.length = ram.read(self.length + 4 * half as u32)?;
        Ok(view)
    }

    pub fn primary(&self, ram: &mut Memory<'_>, draw: impl FnOnce(&mut View)) -> Result<()> {
        let mut view = self.view(ram, 0)?;
        draw(&mut view);
        self.append(ram, &view)
    }

    pub fn draw_water(
        &self,
        ram: &mut Memory<'_>,
        effects: &mut crate::graphics::Effects,
        draw: impl FnMut(&mut View),
    ) -> Result<()> {
        let starts = self.cursors(ram)?;
        self.draw_views(ram, draw)?;
        self.tag(ram, effects, starts, crate::EffectLayer::WaterContact)
    }

    pub fn draw_views(&self, ram: &mut Memory<'_>, mut draw: impl FnMut(&mut View)) -> Result<()> {
        for half in 0..=self.split as usize {
            let mut view = self.view(ram, half)?;
            draw(&mut view);
            self.append(ram, &view)?;
        }
        Ok(())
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
