//! Weighted stealth, skill and encounter shots. The starting candidate
//! consumes one RNG draw per phase. A blocked shot advances in disc order.
use super::*;
use crate::camera::banks::{Phase, Shots, View};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Shot {
    first: u32,
    second: u32,
    first_heading: u32,
    second_heading: u32,
    alternate: u32,
    sequence: u8,
    phase: u8,
    index: u8,
    collision: u8,
    elapsed: i16,
    frame: i16,
    reserved: u32,
}

fn pose(values: [[i16; 4]; 2]) -> [Point; 2] {
    values.map(|[x, y, z, _]| [f32::from(x), f32::from(y), f32::from(z), 1.])
}

impl Shot {
    fn anchor(&self, control: &mut Control, ram: &Memory<'_>, mode: u8) -> Result<()> {
        let (position, heading) = match mode {
            0 | 1 if self.frame != 0 => return Ok(()),
            0 | 2 => (self.first, self.first_heading),
            1 | 3 => (self.second, self.second_heading),
            4 => (self.alternate, self.first_heading),
            _ => return Ok(()),
        };
        control.anchor = ram.read(position)?;
        control.current = ram.read(heading)?;
        Ok(())
    }

    fn select(
        &mut self,
        c: &mut Control,
        f: &mut Frame<'_, '_>,
        bank: &Shots,
        phase: Phase,
    ) -> Result<()> {
        self.collision = 0;
        c.eye_history = [ORIGIN; 3];
        c.target_history = [ORIGIN; 3];
        let start = phase.first as usize;
        let count = phase.count as usize;
        let views = &bank.views[start..start + count];
        let total = views
            .iter()
            .fold(0i16, |w, v| w.wrapping_add(i16::from(v.weight)));
        let draw = f.rng.below(i32::from(total)) as i16;
        let mut weight = 0i16;
        let first = views
            .iter()
            .position(|v| {
                weight = weight.wrapping_add(i16::from(v.weight));
                v.weight != 0 && draw < weight
            })
            .unwrap_or(count);
        for step in 0..count {
            let index = start + (first + step) % count;
            let candidate = bank.views[index];
            self.anchor(c, f.ram, candidate.anchor)?;
            let local = pose(candidate.pose);
            [c.local_eye, c.local_target] = local;
            if candidate.weight == 0 {
                continue;
            }
            if !matches!(candidate.flags & 3, 1 | 2) {
                if f.blocked(c.place_shot(local, ORIGIN))? {
                    continue;
                }
                if candidate.motion == 1 {
                    let end = pose(bank.paths[candidate.index as usize].pose);
                    if f.blocked(c.place_shot(end, ORIGIN))? {
                        continue;
                    }
                }
            }
            self.index = index as u8;
            return Ok(());
        }
        self.index = 255;
        self.collision = 1;
        Ok(())
    }
    fn view(&self, f: &Frame<'_, '_>, bank: &Shots) -> View {
        match self.collision {
            0 => bank.views[self.index as usize],
            1 => {
                let mut shot: View = bytemuck::pod_read_unaligned(&f.cameras.fallback[0]);
                if self.index != 255 {
                    let mode = bank.views[self.index as usize].anchor;
                    if mode != 4 {
                        shot.anchor = mode;
                    }
                }
                shot
            }
            _ => bytemuck::pod_read_unaligned(&f.cameras.fallback[1]),
        }
    }

    fn motion(&self, c: &mut Control, f: &Frame<'_, '_>, bank: &Shots, view: View) -> Point {
        let [eye, target] = pose(view.pose);
        let mut tilt = ORIGIN;
        match view.motion {
            2 => {
                let orbit = bank.orbits[view.index as usize];
                let duration = f.frames(orbit.duration);
                let tick = f32::from(self.frame.min(duration));
                let duration = f32::from(duration);
                let distance =
                    (xyz(eye).distance(xyz(target)) + orbit.distance / duration * tick).max(1.);
                c.local_eye = along(target, eye, distance);
                c.local_eye[3] = 0.;
                c.local_target = target;
                if orbit.mode == 0 {
                    tilt[0] = math::wrap(tick * (orbit.pitch / duration * 0.017453292));
                    tilt[1] = math::wrap(tick * (orbit.yaw / duration * 0.017453292));
                }
            }
            1 => {
                let path = bank.paths[view.index as usize];
                let duration = f.frames(path.duration);
                let frame = self.frame.min(duration);
                let [end_eye, end_target] = pose(path.pose);
                for (start, end, local, history) in [
                    (eye, end_eye, &mut c.local_eye, &mut c.eye_history),
                    (
                        target,
                        end_target,
                        &mut c.local_target,
                        &mut c.target_history,
                    ),
                ] {
                    let delta = (xyz(end) - xyz(start)) / f32::from(duration);
                    let goal = (delta * f32::from(frame) + xyz(start))
                        .extend(0.)
                        .to_array();
                    match path.motion {
                        0 => *local = goal,
                        1 | 2 => {
                            *local = interpolate(history, *local, goal, path.rate, path.motion == 2)
                        }
                        3 if frame != duration => {
                            *local = point((xyz(end) - xyz(*local)) * path.rate + xyz(*local))
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if self.collision != 0 {
            c.local_eye = eye;
            c.local_target = target;
        }
        tilt
    }
}

impl Frame<'_, '_> {
    fn blocked(&mut self, [eye, target]: [Point; 2]) -> Result<bool> {
        if self.t.joint != 0 {
            return Ok(false);
        }
        if self.line(target, eye) != 0 {
            return Ok(true);
        }
        let data = self.stage_data.ok_or("Missing RFD shot geometry")?;
        Ok(self.collision.shot_margin(self.terrain, data, &self.probe))
    }
}

impl Control {
    pub(super) fn shot_id(&self) -> u8 {
        bytemuck::cast_ref::<_, Shot>(&self.shot).sequence
    }

    pub(super) fn begin_shot(
        &mut self,
        f: &mut Frame<'_, '_>,
        anchors: u32,
        sequence: u8,
    ) -> Result<()> {
        if self.mode == EVENT {
            return Ok(());
        }
        self.previous_mode = self.mode;
        self.mode = SHOT;
        let [first, second, first_heading, second_heading, alternate] =
            f.ram.read::<[u32; 5]>(anchors)?;
        let shot: &mut Shot = bytemuck::cast_mut(&mut self.shot);
        *shot = Shot {
            first,
            second,
            first_heading,
            second_heading,
            alternate,
            sequence,
            index: shot.index,
            reserved: shot.reserved,
            ..Shot::zeroed()
        };
        self.advance_shot(f)
    }

    fn place_shot(&self, [eye, target]: [Point; 2], tilt: Point) -> [Point; 2] {
        let (pitch, yaw, span) = angles(eye, target);
        let mut rotation = math::pitch_yaw(math::wrap(pitch + tilt[0]), math::wrap(yaw + tilt[1]));
        rotation[3] = point(xyz(target));
        let eye = math::transform(&rotation, [0., 0., span, 1.]);
        let world = math::rotation_y(self.current);
        [eye, target].map(|p| add(math::transform(&world, p), self.anchor))
    }

    pub(super) fn advance_shot(&mut self, f: &mut Frame<'_, '_>) -> Result<()> {
        let mut state: Shot = bytemuck::cast(self.shot);
        let (bank, sequence) = if state.sequence < 23 {
            (self.player, state.sequence)
        } else {
            (2, state.sequence - 23)
        };
        let bank = &f.banks.shots[bank as usize];
        let entry = bank
            .entries
            .get(sequence as usize)
            .ok_or("Invalid RFD shot sequence")?;
        if entry.count == 0 {
            return Ok(());
        }
        let phase_at = |index: u8| {
            bank.phases
                .get(usize::from(entry.first) + usize::from(index))
                .copied()
                .ok_or("RFD camera phase out of range")
        };
        let mut phase = phase_at(state.phase)?;
        if phase.end != 0 && state.elapsed >= f.frames(phase.end) {
            state.phase = state.phase.wrapping_add(1);
            state.frame = 0;
            phase = phase_at(state.phase)?;
        }
        if state.frame == 0 && state.collision < 2 {
            state.select(self, f, bank, phase)?;
        }
        let view = state.view(f, bank);
        if state.elapsed < 32000 {
            state.elapsed += 1;
            state.frame += 1;
        }
        state.anchor(self, f.ram, view.anchor)?;
        let tilt = state.motion(self, f, bank, view);
        let mut world = self.place_shot([self.local_eye, self.local_target], tilt);
        if state.collision < 2 && f.blocked(world)? {
            if state.collision != 0 {
                if f.blocked(world)? {
                    world[0] = f.probe.eye;
                }
            } else {
                match view.flags & 3 {
                    1 => {}
                    2 => world[0] = f.probe.eye,
                    _ => state.collision = 1,
                }
            }
        }
        self.shot = bytemuck::cast(state);
        self.sequence_view(f, world, view.fov)
    }
}

// Shot and event filters keep the fourth component of the difference.
pub(super) fn interpolate(
    history: &mut [Point; 3],
    start: Point,
    end: Point,
    rate: f32,
    filtered: bool,
) -> Point {
    let mut delta = (xyz(end) - xyz(start)) * rate;
    let mut w = 1.;
    if filtered {
        w = end[3] - start[3];
        history.rotate_left(1);
        history[2] = delta.extend(w).to_array();
        delta = delta * 0.5 + xyz(history[1]) * 0.3 + xyz(history[0]) * 0.2;
    }
    (xyz(start) + delta).extend(w).to_array()
}
