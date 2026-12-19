use super::*;

// Sway, tremor and vertical delay share the same bytes of controller state.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Tremor {
    delay: i16,
    elapsed: i16,
    frame: u8,
    direction: u8,
    interval: u8,
    reserved: u8,
}

impl Control {
    fn setup_motion(&mut self, f: &mut Frame<'_, '_>, mode: i32) -> Result<()> {
        let index = match mode {
            9 => 57,
            16 => 6,
            _ => 8,
        };
        [self.local_eye, self.local_target] = f.profile.poses[index];
        self.current = self.heading;
        let resume = self.previous_mode == if mode == 9 { 41 } else { 42 };
        let reset = !resume && (self.view == REGION || mode != 17 && self.previous_mode == SHOT);
        let state: &mut [i16; 16] = bytemuck::cast_mut(&mut self.motion);
        state[0] = 0;
        if mode == 9 {
            state[1] = 0;
            state[2] = 0;
        } else if mode == 16 {
            if !resume {
                state[1] = 0;
            }
            if state[1] == 0 {
                state[2] = 0;
                state[3] = 0;
            }
        }
        if reset {
            self.reset(f, self.anchor, self.current, 1)?;
        }
        self.phase = if resume || reset { 2 } else { 1 };
        Ok(())
    }
    fn sway(&mut self, f: &Frame<'_, '_>) {
        let state: &mut [i16; 16] = bytemuck::cast_mut(&mut self.motion);
        if self.current != self.heading
            || self.previous_subject[0] != self.subject[0]
            || self.previous_subject[2] != self.subject[2]
        {
            state[2] += if state[1] != 0 { 1 } else { -1 };
            if state[2] > 20 || state[2] < -20 {
                state[1] ^= 1;
            }
        }
        self.current = self.heading;
        [self.local_eye, self.local_target] = f.profile.poses[57];
        let offset = f32::from(state[2]) * 0.3;
        for v in [&mut self.local_eye, &mut self.local_target] {
            v[0] += offset;
            v[1] += offset.abs();
        }
    }
    fn tremor(&mut self, f: &mut Frame<'_, '_>) {
        self.current = self.heading;
        let state: &mut [Tremor; 4] = bytemuck::cast_mut(&mut self.motion);
        let phase = &mut state[0];
        if i32::from(phase.elapsed) < self.param + 360 {
            phase.elapsed = phase.elapsed.wrapping_add(1);
        }
        let elapsed = i32::from(phase.elapsed) - self.param;
        if elapsed > 0 {
            let amount = elapsed as f32 * (20. / 360.);
            phase.interval = (8 - elapsed / 72) as u8;
            phase.frame = phase.frame.wrapping_add(1);
            if phase.frame > phase.interval {
                phase.frame = 0;
                let axis = f.rng.below(4) as u8;
                phase.direction = if phase.direction == axis {
                    (axis + 1) % 4
                } else {
                    axis
                };
            }
            match phase.direction {
                0 => self.anchor[0] += amount,
                1 => self.anchor[0] -= amount,
                2 => self.anchor[2] += amount,
                3 => self.anchor[2] -= amount,
                _ => {}
            }
        }
        [self.local_eye, self.local_target] = f.profile.poses[6];
    }

    pub(super) fn motion(&mut self, f: &mut Frame<'_, '_>) -> Result<()> {
        let mode = self.mode;
        self.anchor = self.subject;
        match self.phase {
            0 => {
                self.setup_motion(f, mode)?;
                if mode == 17 {
                    return Ok(());
                }
            }
            1 => {
                self.current = self.heading;
                self.place();
                let state: &mut [i16; 16] = bytemuck::cast_mut(&mut self.motion);
                state[0] = state[0].wrapping_add(1);
                if state[0] > if mode == 17 { 50 } else { 60 } {
                    self.phase += 1;
                } else if mode == 16 {
                    [self.local_eye, self.local_target] = f.profile.poses[7];
                }
            }
            2 if mode == 17 => {
                if self.previous_subject[1] == self.subject[1] {
                    return self.change(f, 0, 0, self.subject, self.heading, false);
                }
                self.current = self.heading;
                return self.follow(f);
            }
            2 => {
                if mode == 9 {
                    self.sway(f);
                } else {
                    self.tremor(f);
                }
                if self.special(f)? {
                    return self.display(f, self.eye);
                }
            }
            _ if mode == 17 => return Ok(()),
            _ => {}
        }
        let world = self.orient();
        self.approach(world, f.rate(f.profile.modes[mode as usize].rate), true);
        if mode == 17 {
            self.radius = 0.;
            let mut pose = [self.eye, self.target];
            self.clip(f, &mut pose, None)?;
            [self.eye, self.target] = pose;
        }
        self.display(f, self.eye)
    }
}
