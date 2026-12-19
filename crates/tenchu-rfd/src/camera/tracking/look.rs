//! Manual look, aiming, wall peeks and Ninja Vision.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

enum Clip {
    Pivot,
    Display,
    None,
}

impl Control {
    fn remember_pitch(&mut self) {
        let (pitch, yaw, _) = angles(self.eye, self.target);
        self.entry = if math::wrap(self.heading - yaw).abs() < 1.2217305 {
            pitch
        } else {
            0.
        };
    }
    fn enter_look(&mut self, f: &Frame<'_, '_>) -> bool {
        if self.state == 0 {
            match self.mode {
                0 | 6 => self.angles[0] = self.entry,
                37..=40 => {
                    self.remember_pitch();
                    self.angles[0] = self.entry;
                }
                _ => {}
            }
        }
        if self.heading != self.previous_heading {
            if self.angles[1] != 0. {
                self.angles[1] =
                    math::wrap(self.angles[1] - math::wrap(self.heading - self.previous_heading));
            }
            self.target_angles[1] = 0.;
            self.previous_heading = self.heading;
        }
        let index = match self.mode {
            6 => 24,
            21..=35 => [28, 29, 30, 33, 34, 38, 39, 40, 43, 44, 48, 49, 50, 53, 54]
                [(self.mode - 21) as usize],
            18 => 56,
            9 => 58,
            16 => 10,
            36..=42 => f.profile.modes[self.mode as usize].pose,
            _ => 11,
        };
        [self.local_eye, self.local_target] = f.profile.poses[index];
        if matches!(self.mode, 21..=35) {
            let leave = self.buttons & 0x4000 == 0 || self.state == 1;
            self.state = 2;
            !leave
        } else {
            self.state = 1;
            true
        }
    }

    fn leave_look(&mut self, f: &mut Frame<'_, '_>) -> Result<bool> {
        if self.state >= 1 {
            self.state = 0;
            f.ram.write(f.t.actor + 1244, &[0; 2])?;
            self.clip = f.frames(60) as u8;
            self.current = self.heading;
            self.zoom = 0.;
        }
        self.angles = ORIGIN;
        self.target_angles = ORIGIN;
        self.offset = ORIGIN;
        self.place();
        self.pan = 0;
        self.tilt = 0;
        if !matches!(self.mode, 21..=35) {
            return Ok(false);
        }
        self.turn_towards(f.rate(0.5));
        self.clip = f.frames(60) as u8;
        self.eye_history = [ORIGIN; 3];
        self.target_history = [ORIGIN; 3];
        let settings = f.profile.modes[self.mode as usize];
        let mut pose = f.profile.poses[settings.pose];
        let low = matches!(self.mode, 26 | 31);
        if low {
            self.terrain_pitch(f, &mut pose, 2);
        }
        [self.local_eye, self.local_target] = pose;
        let mut world = self.orient();
        let pivot = add(self.base, self.anchor);
        if f.line(pivot, world[0]) != 0 {
            shift(&mut world, f.probe.eye);
        }
        if low {
            let mut check = world;
            if self.clip(f, &mut check, Some(20.))? {
                shift(&mut world, check[0]);
            }
        }
        self.approach(world, f.rate(settings.rate), true);
        self.display(f, self.eye)?;
        Ok(true)
    }

    fn input(&mut self, f: &mut Frame<'_, '_>) -> Result<Clip> {
        let [_, zoom, x, y] = self.sticks.to_le_bytes().map(|v| v as i8);
        let pan = ramp(f, x, &mut self.pan, [2, 5, 20]);
        let tilt = -ramp(f, y, &mut self.tilt, [2, 5, 20]);
        let mut dp = f32::from(self.pan) * if f.pal() { 0.0041887905 } else { 0.0034906585 };
        let mut dt = f32::from(self.tilt) * if f.pal() { 0.0027227134 } else { 0.0022689279 };
        let mut focal = f.t.focal[1];
        if f.t.skills & 0x20 != 0 {
            let direction = -ramp(f, zoom, &mut self.turn, [10, 20, 30]);
            self.zoom += f32::from(self.turn) * if f.pal() { 7.2 } else { 6. } * direction;
            self.zoom = self.zoom.clamp(focal, 3000.);
            if self.zoom != focal {
                let scale = (1. - (self.zoom - focal) / (3000. - focal)).max(0.2);
                dp *= scale;
                dt *= scale;
            }
            focal = self.zoom;
        }
        f.ram.write(self.camera + 80, bytes_of(&focal))?;
        let (clip, yaw, pitch, shift) = match self.mode {
            26 => (
                Clip::Pivot,
                [-2.9670596, FRAC_PI_2],
                [-1.3962635, 1.3962635],
                -100.,
            ),
            31 => (
                Clip::Pivot,
                [-1.7453293, 2.9670596],
                [-1.3962635, 1.3962635],
                -100.,
            ),
            21..=35 => (
                Clip::Pivot,
                [-FRAC_PI_2, FRAC_PI_2],
                [-1.3962635, 1.3962635],
                -150.,
            ),
            18 => (
                Clip::Display,
                [-1.3962635, 1.3962635],
                [-FRAC_PI_4, 1.2217305],
                100.,
            ),
            9 | 41 => (
                Clip::Pivot,
                [-1.7453293, 1.7453293],
                [-0.698_131_7, 0.698_131_7],
                0.,
            ),
            16 | 42 => (
                Clip::None,
                [-1.7453293, 1.7453293],
                [-1.8325957, 0.698_131_7],
                0.,
            ),
            _ => (
                Clip::Display,
                [-1.7453293, 1.7453293],
                [-1.308997, 1.3962635],
                100.,
            ),
        };
        let angles = if matches!(clip, Clip::Display) {
            self.target_angles = ORIGIN;
            &mut self.angles
        } else {
            self.angles = ORIGIN;
            &mut self.target_angles
        };
        turn(&mut angles[1], pan, dp, yaw);
        turn(&mut angles[0], tilt, dt, pitch);
        if shift != 0. {
            self.offset[1] = if shift > 0. && angles[0] < 0. || shift < 0. && angles[0] > 0. {
                angles[0] * shift
            } else {
                0.
            };
            self.place();
        }
        Ok(clip)
    }

    fn orbit_pose(&self) -> [Point; 2] {
        let (pitch, yaw, depth) = angles(self.local_eye, self.local_target);
        let pitch = pitch + self.angles[0];
        let yaw = yaw + self.angles[1];
        let camera = math::multiply(self.transform, math::rotation_y(self.current));
        let mut rotation = math::pitch_yaw(math::wrap(pitch), math::wrap(yaw));
        rotation[3] = point(xyz(self.local_target));
        let mut offset = Vec3::Z * depth;
        let eye = add(
            math::transform(&math::multiply(rotation, camera), point(offset)),
            self.anchor,
        );
        let [x, y, ..] = self.target_angles;
        let mut target = math::pitch_yaw(math::wrap(pitch + x), math::wrap(yaw + y + self.current));
        target[3] = point(xyz(eye));
        if x != 0. || y != 0. {
            offset = normalize(offset) * -200.;
        } else {
            offset *= -1.;
        }
        [eye, math::transform(&target, point(offset))]
    }

    pub(super) fn special(&mut self, f: &mut Frame<'_, '_>) -> Result<bool> {
        let mut looking = self.override_state != 0;
        if looking {
            self.sticks = 0x04040404;
        }
        let mut white = self.buttons & WHITE != 0 && !self.locked(f);
        if white && self.state == 0 && matches!(self.mode, 0..=2 | 6) {
            if self.look < f.frames(8) as u8 {
                if self.look == 0 {
                    self.remember_pitch();
                }
                self.look += 1;
                white = false;
                self.current = self.heading;
            }
        } else {
            self.look = 0;
        }
        if white || matches!(self.mode, 36..=42) {
            looking |= !matches!(self.mode, 5 | 11..=15 | 17 | 43);
            self.current = self.heading;
        }
        if !looking || !self.enter_look(f) {
            return self.leave_look(f);
        }
        let clip = self.input(f)?;
        let mut pose = self.orbit_pose();
        let pivot = add(self.base, self.anchor);
        if matches!(clip, Clip::Pivot) {
            let inset = xyz(pivot) - xyz(pose[0]);
            if f.line(pivot, pose[0]) != 0 {
                shift(&mut pose, f.probe.eye);
            }
            let inset = normalize(inset) * 15.;
            pose = pose.map(|p| point(xyz(p) + inset));
        }
        self.approach(pose, f.rate(0.1), false);
        let mut eye = self.eye;
        if matches!(clip, Clip::Display) {
            let distance = xyz(pivot).distance(xyz(eye));
            if distance > 20. && f.line(along(eye, self.target, distance - 20.), eye) != 0 {
                eye = f.probe.eye;
            }
        }
        self.display(f, eye)?;
        if self.mode == 36 {
            self.pitch = angles(self.eye, self.target).0 + 0.34906584;
        }
        Ok(true)
    }
}

fn shift(pose: &mut [Point; 2], hit: Point) {
    let delta = xyz(pose[0]) - xyz(hit);
    pose[0] = hit;
    pose[1] = (xyz(pose[1]) - delta).extend(hit[3]).to_array();
}

// Apply each limit in order even on a neutral tick.
fn turn(value: &mut f32, direction: f32, step: f32, [low, high]: [f32; 2]) {
    if direction > 0. {
        *value += step;
    }
    if *value > high {
        *value = high;
    }
    if direction < 0. {
        *value -= step;
    }
    if *value < low {
        *value = low;
    }
}
