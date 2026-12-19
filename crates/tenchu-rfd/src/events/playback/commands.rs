//! High byte opcodes. Payloads are measured in bytes except the scene
//! light list, which counts 32-byte records. Only 0x98 schedules a frame.
use super::*;
use crate::lighting::bank::Light;

#[derive(Default)]
pub(super) struct Image {
    count: u16,
    index: u16,
    position: [u16; 2],
    step: f32,
    fade: f32,
    stagger: u16,
    delay: [f32; 24],
    alpha: [f32; 24],
    color: [u32; 24],
}

impl Image {
    fn begin(&mut self, [header, xy, step]: [u32; 3]) {
        self.count = (header >> 16) as u16;
        self.index = header as u16;
        self.position = [(xy >> 16) as u16, xy as u16];
        self.step = f32::from_bits(step);
        self.color.fill(0x80808080);
    }
    fn fade(&mut self, out: bool, stagger: u16, delay: u32, rate: f32) {
        self.stagger = stagger;
        self.fade = rate;
        self.delay[0] = (delay >> 16) as f32;
        let step = if stagger == 1 {
            f32::from(delay as u16)
        } else {
            0.
        };
        for i in 1..24 {
            self.delay[i] = self.delay[i - 1] + step;
        }
        self.alpha.fill(if out { 128. } else { 0. });
        self.color
            .fill(if stagger == 0 { 0x80808080 } else { 0x808080 });
    }
}

fn event_ticks(frames: u32, pal: bool) -> i32 {
    let scaled = frames as f32 / if pal { 1.2 } else { 1. };
    ((scaled * 1000. + 5.) * 0.001) as i32
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn take<T: Pod>(&mut self) -> Result<T> {
        let value = self.ram.read(self.m.commands)?;
        self.m.commands += size_of::<T>() as u32;
        Ok(value)
    }
    fn status(&mut self, bits: u16) -> Result<()> {
        let flags = self.ram.read::<u16>(self.s.status)?;
        self.ram.write(self.s.status, bytes_of(&(flags | bits)))
    }
    fn queue_song(&mut self, opcode: u32, id: u16) -> Result<()> {
        let s = self.s;
        let action = match opcode {
            0x37 => 1,
            0x39 => 3,
            _ => 2,
        };
        let once = u8::from(opcode == 0x38);
        if self.ram.read::<u8>(s.action)? == 0 {
            self.ram.write(s.action, &[action])?;
            self.ram.write(s.music_step, &[0])?;
            self.ram.write(s.queued, &[0])?;
            if action == 2 {
                self.ram.write(s.once, &[once])?;
                self.ram.write(s.song, bytes_of(&id))?;
            }
        } else {
            self.ram.write(s.queued, &[action])?;
            if action == 2 {
                self.ram.write(s.queued_once, &[once])?;
                self.ram.write(s.queued_id, &[id as u8])?;
            }
        }
        Ok(())
    }
    fn stop_voice(&mut self) -> Result<()> {
        self.host
            .request(self.ram, op::StopChannel, [17, 0, 0, 0])?;
        Ok(())
    }
    pub(super) fn hide_image(&mut self) -> Result<()> {
        self.flags &= !IMAGE;
        self.stop_voice()
    }
    fn prop(&mut self, id: u16, index: u32) -> Result<()> {
        let s = self.s;
        let [file, effect] = self
            .ram
            .read::<[u32; 2]>(s.props + 12 * u32::from(id) + 4)?;
        let xyz = self.take::<[f32; 4]>()?;
        let spec = Spec {
            callback: s.prop,
            priority: 9420,
            size: s.prop_size,
            label: *b"EvtS",
            alternate: 0,
            group: 2,
        };
        let prop = self
            .host
            .tasks
            .schedule(self.ram, &mut self.host.pool, spec)?;
        self.ram.write(prop + 32, &[0; 2])?;
        self.ram
            .write(prop + 40, bytes_of(&[file, index, effect, self.task]))?;
        self.ram.write(prop + 56, bytes_of(&xyz))
    }
    fn complete_mission(&mut self) -> Result<()> {
        let s = self.s;
        self.ram.write(s.time, bytes_of(&s.elapsed))?;
        let mut flags = self.ram.read::<[u8; 8]>(s.progress)?;
        if self.ram.read::<u16>(s.status)? & 1 != 0 {
            let route = u32::from(self.ram.read::<u8>(s.route + s.layout)?);
            flags[2 * s.layout as usize] = u8::from(route & (1 << s.stage) != 0);
        }
        match (s.layout, s.stage) {
            (0, 26) => flags[1] |= 2,
            (0, 4) => flags[1] |= 1,
            (1, 26) => flags[3] |= 2,
            _ => {}
        }
        self.ram.write(s.progress, &flags)?;
        self.flags = END_MISSION;
        self.blackout();
        Ok(())
    }
    fn start_choice(&mut self) -> Result<()> {
        self.status(1)?;
        self.flags |= CHOICE;
        self.ram.write(self.s.choice, &[0; 2])?;
        let [cuts, a, b] = self.take::<[u32; 3]>()?;
        self.m.choices = [(cuts >> 16) as u8, cuts as u8];
        self.film.positions = [a, b].map(|v| [(v >> 16) as i32, (v & 0xffff) as i32]);
        self.host.graphics.overlay.fade.start(15, TO_HALF_BLACK);
        Ok(())
    }

    pub(super) fn commands(&mut self) -> Result<u32> {
        let s = self.s;
        if self.m.frame != self.m.next {
            return Ok(0);
        }
        loop {
            let code = self.take::<u32>()?;
            let opcode = code >> 24;
            let size = code & 0xffffff;
            let index = (code >> 16) & 0xff;
            let id = code as u16;
            match opcode {
                0x98 => {
                    self.m.next = id.into();
                    break;
                }
                // The two relative delays do not update nextCommand.
                0x99 => {
                    self.m.delay = id as i16;
                    break;
                }
                0 => {
                    let keys = self.ram.read::<u32>(self.m.commands + 4)?;
                    self.m.camera_duration = keys as f32;
                    self.m.camera_frame = 0.;
                    self.m.keys = keys as i32;
                    self.m.camera_rate = 0;
                    self.m.camera_time = 0;
                    self.m.camera_data = self.m.commands + 8;
                    self.m.commands += size & !3;
                }
                5 => {
                    self.m.commands += 4 + (size & !3);
                    self.m.flags |= SHOW_TEXT;
                }
                6 => self.clear(),
                0x74 => {
                    let xy = self.take::<u32>()?;
                    self.film.captions.show(
                        self.ram,
                        &mut self.m.captions,
                        id,
                        xy,
                        s.japanese != 0,
                    )?;
                    self.m.flags |= SHOW_TEXT;
                }
                1 | 2 | 0x1a | 0x1b if self.m.cut != i16::from(self.m.last) => {
                    let mode = match opcode {
                        1 => FROM_BLACK,
                        2 => TO_BLACK,
                        0x1a => FROM_WHITE,
                        _ => 2,
                    };
                    self.host
                        .graphics
                        .overlay
                        .fade
                        .start(event_ticks(size, s.flags & PAL != 0), mode);
                }
                0x30 | 0x31 | 0x34 | 0x64 => {
                    let channel = if opcode == 0x64 { index } else { 17 };
                    let sound = id.wrapping_add(if s.bank == 1 { 3001 } else { 4001 });
                    self.host.audio.stereo(
                        sound,
                        Some(channel as u16),
                        opcode == 0x31,
                        [0x3fff; 2],
                    );
                    self.ram.write(s.channels + channel, &[1])?;
                }
                0x32 => self.stop_voice()?,
                7 => {
                    let [x, y, z, r, g, b, radius] = self.take::<[f32; 7]>()?;
                    self.host
                        .lights
                        .set(id.into(), Light::new([x, y, z], [r, g, b], radius, true, 0));
                }
                8 => {
                    self.host.lights.enable(id.into(), false);
                }
                0x41 => self.flags |= 2,
                0x43 => {
                    let requests = self.ram.read::<u16>(s.player + 760)?;
                    self.ram.write(s.player + 760, bytes_of(&(requests | 1)))?;
                    let next = self.ram.read::<i8>(s.index)?.wrapping_add(1);
                    self.ram.write(s.count, bytes_of(&next))?;
                    self.flags = END_MISSION;
                }
                0x42 => self.complete_mission()?,
                9 => {
                    self.ram.write(s.blend, bytes_of(&u32::from(id)))?;
                    let flags = (self.ram.read::<u32>(s.effects)? & !7) | (index & 7);
                    self.ram.write(s.effects, bytes_of(&flags))?;
                }
                0x52 => return Ok(1),
                0x36..=0x39 => self.queue_song(opcode, id)?,
                0x45 => self.prop(id, index)?,
                0x46 | 0x47 => {
                    let slot = self
                        .m
                        .props
                        .get_mut(usize::from(id))
                        .ok_or("Invalid RFD scene prop")?;
                    *slot = (opcode - 0x45) as u8;
                }
                0x48 => {
                    let offset = self.take::<[f32; 3]>()?;
                    self.ram.write(s.camera, bytes_of(&offset))?;
                    self.ram.write(s.step, bytes_of(&1u16))?;
                }
                0x53 => {
                    self.ram.write(s.view + 92, &[0; 4])?;
                    self.ram.write(s.view + 108, &[0; 4])?;
                }
                0x55 => {
                    let [r, g, b] = self.take::<[f32; 3]>()?;
                    self.host.lights.ambient(id.into(), [r, g, b, 1.]);
                }
                0x58 => self.start_choice()?,
                0x59 => {
                    self.flags |= CHANGE_CUT;
                    (self.m.next_cut, self.m.last) = if s.mask == 0 {
                        ((id >> 8) as u8, self.m.end_a)
                    } else {
                        (id as u8, self.m.end_b)
                    };
                }
                0x57 => {
                    self.flags |= CHANGE_CUT;
                    self.m.next_cut = id as u8;
                }
                0x5a => self.m.focal = self.take()?,
                0x60 => {
                    let flags = (self.ram.read::<u32>(s.effects)? & !8) | (u32::from(id != 0) << 3);
                    self.ram.write(s.effects, bytes_of(&flags))?;
                }
                0x65 => {
                    self.m.flags |= 4;
                    self.m.lights = self.m.commands - 4;
                    self.m.commands += size << 5;
                }
                0x66 => {
                    self.flags |= IMAGE;
                    self.film.image.begin(self.ram.read(self.m.commands)?);
                    self.m.commands += size.saturating_sub(4) & !3;
                }
                0x67 => self.hide_image()?,
                0x6c | 0x6d => {
                    let delay = self.take()?;
                    let rate = self.take()?;
                    self.film.image.fade(opcode == 0x6c, id, delay, rate);
                }
                0x72 => self.status(6)?,
                0x70 => self.status(2)?,
                0x71 => {
                    self.flags |= WAIT;
                    self.m.ready = 0;
                    self.blackout();
                    return Ok(2);
                }
                0x73 => {
                    self.host.request(
                        self.ram,
                        op::SelectSky,
                        [s.stage, s.layout, id.into(), 0],
                    )?;
                }
                _ => {}
            }
        }
        Ok(0)
    }
}
