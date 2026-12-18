use super::{Flames, Task};
use crate::{
    effects::View,
    host::{Memory, op},
    lighting::bank::Bank,
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    sites: u32,
    lights: u32,
    count: i32,
    wind: u32,
    split: u32,
    online: u32,
    capture: [f32; 2],
    camera: [u32; 2],
    projection: [u32; 2],
    words: u32,
    offsets: u32,
    length: u32,
    effects: u32,
    callbacks: [u32; 3],
}

impl Frame {
    fn view(&self, ram: &Memory<'_>, half: usize) -> Result<View> {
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

    fn append(&self, ram: &mut Memory<'_>, view: &View) -> Result<()> {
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

impl Flames {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        bank: &mut Bank,
        op: u32,
        [id, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::StartFlames => {
                if c > 1024 {
                    return Err("Invalid RFD emitter capacity".into());
                }
                self.0.insert(id, Task::new(b, c as usize, d as u16)?);
            }
            op::StartCampfire => {
                ram.write(b, bytes_of(&[3418_f32, -4893., -1963., 1.]))?;
                self.0.insert(id, Task::campfire());
            }
            op::DropFlames => {
                self.0.remove(&id);
            }
            op::Flames => {
                let frame: Frame = ram.read(b)?;
                if frame.count <= 0 {
                    return Ok(0);
                }
                let task = self.0.get_mut(&id).ok_or("Missing RFD emitter")?;
                if frame.count as usize > task.len() {
                    return Err(format!(
                        "RFD flame count {} exceeds capacity {}",
                        frame.count,
                        task.len()
                    ));
                }
                let point = |address| ram.read::<[f32; 3]>(address).map(Vec3::from);
                let positions: Vec<_> = (0..frame.count as u32)
                    .map(|i| point(frame.sites + 16 * i))
                    .collect::<Result<_>>()?;
                if d != 0 {
                    let eyes: [u32; 2] = ram.read(d)?;
                    if ![point(eyes[0])?, point(eyes[1])?]
                        .iter()
                        .any(|eye| positions[0].distance_squared(*eye) < 9_000_000.)
                    {
                        return Ok(0);
                    }
                }
                if c != 0 {
                    let wind = (frame.wind != 0).then(|| point(frame.wind)).transpose()?;
                    task.tick(&positions, wind, rng);
                }
                let mut lights = Vec::new();
                if frame.lights != 0 && task.flags & 0x100 != 0 {
                    for i in 0..frame.count as u32 {
                        lights.push(ram.read(frame.lights + i * 2)?);
                    }
                }
                let mut views = vec![frame.view(ram, 0)?];
                if frame.split != 0 {
                    views.push(frame.view(ram, 1)?);
                }
                task.draw(&mut views, &positions, &lights, bank, rng);
                for view in &views {
                    frame.append(ram, view)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}
