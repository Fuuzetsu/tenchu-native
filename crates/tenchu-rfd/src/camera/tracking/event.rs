//! Event cameras have individual duration and motion clocks. The final
//! frame signals completion without advancing the key.
use super::shots::interpolate;
use super::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Event {
    finished: u32,
    eye: u32,
    elapsed: i16,
    frame: i16,
    sequence: u8,
    key: u8,
    index: u8,
    skippable: u8,
    previous: i32,
    reserved: [u32; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Key {
    unknown: u8,
    motion: u8,
    padding: u16,
    duration: i16,
    frames: i16,
    rate: f32,
    fov: f32,
    start: [Point; 2],
    end: [Point; 2],
}

impl Control {
    pub(super) fn sequence_view(
        &self,
        f: &mut Frame<'_, '_>,
        [eye, target]: [Point; 2],
        fov: f32,
    ) -> Result<()> {
        let focal = 224. / regions::tangent(math::wrap(fov / 2. / 180. * std::f32::consts::PI));
        f.ram.write(self.camera + 80, bytes_of(&focal))?;
        f.ram.write(self.camera, bytes_of(&eye))?;
        f.ram.write(self.camera + 64, bytes_of(&target))?;
        self.axes(f)
    }

    pub(super) fn begin_event(
        &mut self,
        f: &mut Frame<'_, '_>,
        id: u32,
        addr: u32,
        skippable: u32,
    ) -> Result<()> {
        let [finished, eye] = f.ram.read::<[u32; 2]>(addr)?;
        let (base, count, _) = f.banks.events(f.ram)?;
        let previous = self.mode;
        self.mode = EVENT;
        let state: &mut Event = bytemuck::cast_mut(&mut self.shot);
        let mut sequence = state.sequence;
        for i in 0..count {
            if u32::from(f.ram.read::<u8>(base + 4 * i)?) == id {
                sequence = i as u8;
                break;
            }
        }
        let key = f.ram.read(base + 4 * u32::from(sequence) + 2)?;
        *state = Event {
            previous,
            eye,
            finished,
            sequence,
            key,
            skippable: skippable as u8,
            reserved: state.reserved,
            ..Event::zeroed()
        };
        Ok(())
    }

    pub(super) fn advance_event(&mut self, f: &mut Frame<'_, '_>) -> Result<()> {
        let mut state: Event = bytemuck::cast(self.shot);
        if state.skippable != 0 && f.t.released & 0x10 != 0 {
            f.ram.write(state.finished, &[1])?;
        }
        if f.ram.read::<u8>(state.finished)? != 0 {
            return Ok(());
        }
        let (base, _, keys) = f.banks.events(f.ram)?;
        let mut key: Key = f.ram.read(keys + u32::from(state.key) * 80)?;
        let mut finished = false;
        state.elapsed = state.elapsed.wrapping_add(1);
        if state.frame >= f.frames(key.duration) {
            let count = f.ram.read::<u8>(base + 4 * u32::from(state.sequence) + 1)?;
            if i32::from(state.index) == i32::from(count) - 1 {
                f.ram.write(state.finished, &[1])?;
                finished = true;
            } else {
                state.key = state.key.wrapping_add(1);
                state.index = state.index.wrapping_add(1);
                state.frame = 0;
                key = f.ram.read(keys + u32::from(state.key) * 80)?;
            }
        }
        let mut view = if state.frame == 0 {
            self.eye_history = [ORIGIN; 3];
            self.target_history = [ORIGIN; 3];
            key.start
        } else {
            [f.ram.read(self.camera)?, f.ram.read(self.camera + 64)?]
        };
        if !finished {
            state.frame = state.frame.wrapping_add(1);
        }
        if state.frame < f.frames(key.duration) && matches!(key.motion, 1..=3) {
            let duration = f.frames(key.frames);
            let progress = f32::from(state.frame.min(duration));
            for (i, history) in [&mut self.eye_history, &mut self.target_history]
                .into_iter()
                .enumerate()
            {
                let start = key.start[i];
                let end = key.end[i];
                let delta = (xyz(end) - xyz(start)) / f32::from(duration);
                if key.motion == 1 {
                    if state.frame <= duration {
                        view[i] = (xyz(view[i]) + delta).extend(end[3] - start[3]).to_array();
                    }
                } else {
                    let goal = point(delta * progress + xyz(start));
                    view[i] = interpolate(history, view[i], goal, key.rate, key.motion == 2);
                }
            }
        }
        f.ram.write(state.eye, bytes_of(&view[0]))?;
        self.shot = bytemuck::cast(state);
        self.sequence_view(f, view, key.fov)
    }
    pub(super) fn end_event(&mut self, f: &mut Frame<'_, '_>) -> Result<()> {
        let event: Event = bytemuck::cast(self.shot);
        f.ram.write(self.camera + 80, bytes_of(&f.t.focal[0]))?;
        if event.previous == SHOT {
            self.mode = 0;
            self.change(f, 0, 0, self.subject, self.heading, true)?;
        } else {
            self.mode = event.previous;
        }
        self.eye_history = [ORIGIN; 3];
        self.target_history = [ORIGIN; 3];
        Ok(())
    }
}
