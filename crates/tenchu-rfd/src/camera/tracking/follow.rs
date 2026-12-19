use super::*;
use std::f32::consts::FRAC_PI_2;

impl Control {
    pub(super) fn terrain_pitch(
        &self,
        f: &mut Frame<'_, '_>,
        pose: &mut [Point; 2],
        profile: usize,
    ) -> f32 {
        let [height, minimum, reach, max_pitch] = f.cameras.pitch[profile];
        let mut sample = self.subject;
        sample[0] += self.current.sin() * -reach;
        sample[2] += self.current.cos() * -reach;
        sample[3] = 1.;
        let mut distance = reach;
        let level = if profile == 1 {
            reach * 2.
        } else {
            sample[1] -= height;
            let mut origin = self.subject;
            origin[1] -= height;
            if f.line(origin, sample) != 0 {
                sample = f.probe.eye;
                distance = horizontal(origin, sample);
                if distance < minimum {
                    return 0.;
                }
                sample[0] += self.current.sin() * 3.;
                sample[2] += self.current.cos() * 3.;
            }
            sample[1] = self.subject[1] - distance;
            f.probe.level(f.collision, f.terrain, sample, distance)
        };
        let delta = (level - self.subject[1]).clamp(-distance, distance);
        let mut pitch = max_pitch * (delta / distance);
        if self.view == 3 && pitch < 0. {
            pitch = 0.;
        }
        pose[0] = pitch_eye(pose[0], pose[1], pitch);
        pitch
    }

    fn follow_heading(&mut self, f: &Frame<'_, '_>) {
        let initial = self.current;
        if self.buttons & 0x8000 != 0 && !self.locked(f) {
            self.turn_towards(f.rate(0.2));
            return;
        }
        if self.mode != 0 {
            self.idle = 0;
        }
        match self.mode {
            0 => {}
            1 | 2 => {
                let angle = math::wrap(self.heading - self.current);
                let turn = if angle.abs() < FRAC_PI_2 {
                    Some(angle * if f.pal() { 0.036 } else { 0.03 })
                } else if angle.abs() < 3.054326 {
                    // Between 90 and 175 degrees the remaining angle shrinks
                    // again, leaving the last five degrees untouched.
                    let delta = if angle < 0. {
                        math::wrap(-1.4835298 - math::wrap(angle + FRAC_PI_2))
                    } else {
                        math::wrap(1.4835298 - math::wrap(angle - FRAC_PI_2))
                    };
                    Some(delta * f.rate(0.02))
                } else {
                    None
                };
                if let Some(turn) = turn {
                    self.current = math::wrap(self.current + math::wrap(turn));
                }
            }
            5..=8 | 18..=35 => {
                self.turn_towards(f.rate(0.2));
                return;
            }
            _ => return,
        }
        if !self.locked(f) {
            let axis = self.sticks as i8;
            let sign = ramp(f, axis, &mut self.turn, [15, 30, 60]);
            if sign != 0. {
                self.idle = 0;
                let step = f32::from(self.turn) * f.rate(0.000_872_664_6 * sign);
                self.current = math::wrap(initial + step);
            }
        }
    }
    fn follow_pose(&mut self, f: &mut Frame<'_, '_>) -> Result<[Point; 2]> {
        let settings = f.profile.modes[self.mode as usize];
        let mut index = if self.mode == 2 { 0 } else { settings.pose };
        self.transition = 0;
        if self.view == 2 && index == 0 {
            index = 1;
        }
        let mut pose = f.profile.poses[index];
        if self.pose < 0 {
            self.clip = 0;
            [self.local_eye, self.local_target] = pose;
            if self.pose == -2 {
                [self.eye, self.target] = self.orient();
            }
        }
        self.pose = index as i32;
        let mut pitch = 0.;
        match self.mode {
            0..=4 | 6..=8 => {
                self.pitch = angles(self.eye, self.target).0 - angles(pose[0], pose[1]).0;
                pitch = self.terrain_pitch(f, &mut pose, 0);
            }
            11 | 12 | 17 => {
                self.terrain_pitch(f, &mut pose, 1);
                self.clip = 1;
                self.pitch = 0.;
            }
            13..=15 => pose[0] = pitch_eye(pose[0], pose[1], self.pitch),
            _ => self.pitch = 0.,
        }
        if settings.track && f.profile.modes[self.previous_mode as usize].transition == 2 {
            for (v, start) in pose.iter_mut().zip([self.local_eye, self.local_target]) {
                *v = ((xyz(*v) - xyz(start)) * settings.step + xyz(start))
                    .extend(0.)
                    .to_array();
            }
        }
        let mut world = self.world(self.current, &mut pose);
        [self.local_eye, self.local_target] = pose;
        let pivot = add(self.base, self.anchor);
        let full = horizontal(pivot, world[0]);
        if self.clip(f, &mut world, None)?
            && !matches!(self.mode, 11..=13 | 17 | 43)
            && !(self.mode == 2 && index == 2)
        {
            let yaw = angles(world[0], world[1]).1;
            let distance = horizontal(pivot, world[0]).min(full);
            let weight = distance / full;
            pose[0] = along(pose[1], pose[0], distance);
            let mut close = f.profile.poses[23];
            close[0] = pitch_eye(close[0], close[1], pitch);
            close[0] = along(close[1], close[0], distance);
            for (v, origin) in pose.iter_mut().zip(close) {
                *v = along(origin, *v, xyz(*v).distance(xyz(origin)) * weight);
            }
            world = self.world(yaw, &mut pose);
            let mut length = xyz(pivot).distance(xyz(world[0]));
            if length > 10. {
                length -= 10.;
            }
            world[1] = along(world[0], world[1], length);
        }
        Ok(world)
    }

    pub(super) fn follow(&mut self, f: &mut Frame<'_, '_>) -> Result<()> {
        if self.special(f)? {
            return Ok(());
        }
        self.follow_heading(f);
        let world = self.follow_pose(f)?;
        self.approach(
            world,
            f.rate(f.profile.modes[self.mode as usize].rate),
            false,
        );
        if matches!(self.mode, 18..=20) {
            self.clip = f.frames(60) as u8;
        }
        // The first four blocked running frames retain the simulated eye.
        // Even after that delay, a solid obstruction changes only the display.
        let mut eye = self.eye;
        if self.clip != 0 {
            self.clip -= 1;
            self.blocked = 0;
        } else {
            match f.line(self.target, self.eye) {
                1 if self.mode == 2 && self.blocked < 4 => self.blocked += 1,
                1 => {
                    if self.mode != 2 {
                        self.blocked = 0;
                    }
                    eye = f.probe.eye;
                }
                0 => self.blocked = 0,
                _ => {
                    let length = xyz(self.eye).distance(xyz(self.target));
                    let hit = xyz(f.probe.eye).distance(xyz(self.target));
                    eye = along(self.target, f.probe.eye, length - (length - hit) * 0.04);
                    self.eye = eye;
                    self.blocked = 0;
                }
            }
        }
        self.display(f, eye)
    }
}
fn horizontal(a: Point, b: Point) -> f32 {
    let dx = a[0] - b[0];
    let dz = a[2] - b[2];
    (dx * dx + dz * dz).sqrt()
}
