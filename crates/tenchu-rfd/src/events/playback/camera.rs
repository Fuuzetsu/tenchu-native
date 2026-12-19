use super::*;

// Keys are absolute offsets from two nested directories. Actors and the
// camera share a duration but select different entries in each cut.
pub(in crate::events) fn track(
    ram: &Memory<'_>,
    scene: u32,
    cut: u32,
    index: u32,
) -> Result<(u32, i32)> {
    let directory = scene + 32;
    let [offset, frames] = ram.read::<[u32; 2]>(directory + cut * 8)?;
    let base = directory + offset;
    let displacement = ram.read::<u32>(base + index * 4)?;
    Ok((
        if displacement == 0 {
            0
        } else {
            base + displacement
        },
        frames as i32,
    ))
}

fn interpolate(a: [f32; 6], b: [f32; 6], weight: f32) -> [f32; 6] {
    if weight >= 1. {
        return b;
    }
    if weight <= 0. {
        return a;
    }
    let w = 1. - weight;
    std::array::from_fn(|i| a[i] * w + b[i] * weight)
}

impl Manager {
    pub(super) fn begin(&mut self, ram: &Memory<'_>, scene: u32, cut: i16) -> Result<()> {
        let (commands, duration) = track(ram, scene, cut as u32, 0)?;
        self.commands = commands;
        self.duration = i32::from(duration as i16);
        self.elapsed = 0;
        self.rate = 0;
        self.frame = 0;
        self.delay = 0;
        self.next = 0;
        Ok(())
    }
    pub(super) fn advance(&mut self, pal: bool) {
        if pal && self.rate == 4 {
            self.rate = 0;
            self.elapsed += 2;
        } else {
            if pal {
                self.rate += 1;
            }
            self.elapsed += 1;
        }
        self.frame = self.elapsed;
    }
    fn key(&mut self, ram: &Memory<'_>, pal: bool) -> Result<Option<[f32; 6]>> {
        if !pal {
            if self.camera_time >= self.keys {
                return Ok(None);
            }
            let p = ram.read(self.camera_data + self.camera_time as u32 * 24)?;
            self.camera_time += 1;
            return Ok(Some(p));
        }
        let frame = self.camera_frame;
        if self.camera_duration <= frame + 0.005 {
            return Ok(None);
        }
        let pair = (((frame * 1000.) as i32 + 5) / 1000) >> 1;
        let base = self.camera_data + pair as u32 * 48;
        let first = ram.read(base)?;
        let second = if self.camera_duration - 2. > frame {
            ram.read(base + 48)?
        } else {
            first
        };
        let weight = ((frame * 50. + 0.5) as i32 % 100) as f32 * 0.01;
        self.camera_frame = (((frame + 1.2) * 1000.) as i32 as f32 + 5.) * 0.001;
        Ok(Some(interpolate(first, second, weight)))
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn camera(&mut self) -> Result<()> {
        let s = self.s;
        self.ram.write(s.view + 80, bytes_of(&self.m.focal))?;
        let pal = s.flags & PAL != 0;
        if let Some(mut keys) = self.m.key(self.ram, pal)? {
            let origin = self.ram.read::<[f32; 3]>(s.origin)?;
            let relative = self.ram.read::<[f32; 3]>(s.camera)?;
            for i in 0..3 {
                let offset = origin[i] + relative[i];
                keys[i] += offset;
                keys[i + 3] += offset;
            }
            self.film.view = keys;
            if pal {
                self.ram.write(s.view + 12, bytes_of(&1f32))?;
                self.ram.write(s.view + 76, bytes_of(&1f32))?;
            }
        }
        self.ram
            .write(s.view, bytemuck::cast_slice(&self.film.view[..3]))?;
        self.ram
            .write(s.view + 64, bytemuck::cast_slice(&self.film.view[3..]))?;
        self.host.illumination(
            self.ram,
            op::EventLights,
            [self.m.flags, self.m.lights, 0, 0],
        )?;
        Ok(())
    }
}
