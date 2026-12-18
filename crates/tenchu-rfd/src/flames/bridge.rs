use super::{Flames, Source, Task, fixed};
use crate::{
    effects::View,
    host::{Memory, op},
    lighting::bank::Bank,
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::{Result, darkness::lighting::rooms::Room};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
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
        rooms: &[Room],
        op: u32,
        [id, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        let room = |stage: u32| rooms.get(stage as usize).ok_or("Missing RFD flame stage");
        let campfire = || -> Result<_> {
            let [x, y, z] = room(6)?.campfire.ok_or("Missing RFD campfire")?;
            Ok([x, y, z, 1.])
        };
        match op {
            op::PlaceFlames => {
                let room = room(id)?;
                let batches = self.place(room, id, b);
                ram.write(c, cast_slice(&batches))?;
                return Ok(batches.len() as u32);
            }
            op::VisibleFlames => {
                let visibility: fixed::Visibility = ram.read(id)?;
                if visibility.update(room(visibility.stage)?, &mut self.counts) {
                    self.lists.contacts.set(&[campfire()?]);
                }
            }
            op::SetupFlames => {
                let batch = self.lists.setup(ram.read(id)?)?;
                ram.write(b, bytes_of(&batch))?;
            }
            op::ReserveFlames => self.lists.reserve_contacts(id as usize)?,
            op::FlameCapacity => {
                return Ok(self.lists.contact_capacity().map_or(u32::MAX, |n| n as u32));
            }
            op::ClearFlames => self.lists.clear(id),
            op::ClearFlameLights => self.lists.clear_lights(),
            op::EquipmentFlames => ram.write(id, cast_slice(&self.lists.equipment()))?,
            op::StartFlames => {
                self.tasks.insert(id, Task::new(ram.read(b)?)?);
            }
            op::StartCampfire => {
                let point = campfire()?;
                ram.write(b, bytes_of(&point))?;
                self.tasks
                    .insert(id, Task::campfire(Vec3::from_slice(&point)));
            }
            op::DropFlames => {
                self.tasks.remove(&id);
            }
            op::Flames => {
                let frame: Frame = ram.read(b)?;
                let task = self.tasks.get_mut(&id).ok_or("Missing RFD emitter")?;
                let point = |address| ram.read::<[f32; 3]>(address).map(Vec3::from);
                let mut lights: &[i16] = &[];
                let source = task.source;
                let positions = match &source {
                    Source::Fixed(i) => self
                        .fixed
                        .get(*i)
                        .and_then(|batch| batch.get(..self.counts[*i] as usize))
                        .ok_or("Invalid RFD fixed flame batch")?,
                    Source::List(i, lit) => {
                        let group = &self.lists.groups[*i];
                        if *lit {
                            lights = &group.lights[..group.count];
                        }
                        &group.positions[..group.count]
                    }
                    Source::Campfire(p) => std::slice::from_ref(p),
                };
                if positions.is_empty() {
                    return Ok(0);
                }
                if positions.len() > task.len() {
                    return Err(format!(
                        "RFD flame count {} exceeds capacity {}",
                        positions.len(),
                        task.len()
                    ));
                }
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
                    task.tick(positions, wind, rng);
                }
                let mut views = vec![frame.view(ram, 0)?];
                if frame.split != 0 {
                    views.push(frame.view(ram, 1)?);
                }
                task.draw(&mut views, positions, lights, bank, rng);
                for view in &views {
                    frame.append(ram, view)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}
