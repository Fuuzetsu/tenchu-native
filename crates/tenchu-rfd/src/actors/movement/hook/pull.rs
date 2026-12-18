//! The camera's catch-up phase runs the same pull step as the travel
//! phase. The hook's visual endpoint is separate from the landing height.
use super::*;
use crate::{actors::strikes, model::motion};

const PITCH: u32 = 288;
const YAW: u32 = 292;
const CAMERA_MODE: u32 = 768;
const PRE: u32 = 776;
const POST: u32 = 784;
const GOAL: u32 = 860;
const TURN_STEP: u32 = 864;
const PULL_FRAMES: u32 = 1212;
const COMBAT: u32 = 1228;
const TARGET_HEIGHT: u32 = TARGET + 56;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Pull {
    resume: u32,
    projection: u32,
    level: u32,
    advance: u32,
}

impl Movement<'_, '_> {
    pub(in crate::actors::movement) fn level_pitch(&mut self) -> Result<()> {
        let a = self.actor;
        let mut pitch = self.ram.read::<f32>(a + PITCH)? - self.ram.read::<f32>(a + TURN_STEP)?;
        if pitch <= 0. {
            pitch = 0.;
            self.ram.write(a + PRE, bytes_of(&self.check.idle))?;
        }
        self.ram.write(a + PITCH, bytes_of(&pitch))
    }

    fn face_hook(&mut self) -> Result<f32> {
        let a = self.actor;
        let [x, _, z] = self.ram.read::<[f32; 3]>(a + TARGET)?;
        let [cx, _, cz] = self.ram.read::<[f32; 3]>(a + MODEL)?;
        let yaw = target::heading(x - cx, z - cz);
        self.ram.write(a + YAW, bytes_of(&yaw))?;
        Ok(yaw)
    }

    fn pull_direction(&self) -> Result<(Vec3, f32)> {
        let [x, y, z, w] = self.ram.read::<[f32; 4]>(self.actor + TARGET)?;
        let [cx, cy, cz, cw] = self.ram.read::<[f32; 4]>(self.actor + MODEL)?;
        Ok((normalize(Vec3::new(x - cx, y - cy, z - cz)), w - cw))
    }

    fn raise_hook(&mut self) -> Result<()> {
        let a = self.actor;
        let p = model::joint(self.ram, a + 160, 20)?;
        self.ram.write(a + 924, bytes_of(&p.y))?;
        self.ram.write(a + CAMERA_MODE, bytes_of(&13u32))?;
        self.ram.write(a + POST, bytes_of(&self.check.idle))?;
        self.face_hook()?;
        let position = motion::first_point(self.ram, a, 155, self.check.bank[0])?;
        let y = self.ram.read::<f32>(a + MODEL + 4)? - position.map_or(p.y, |v| v[1]);
        self.ram.write(a + MODEL + 4, bytes_of(&y))
    }

    fn start_pull(&mut self, projection: u32) -> Result<()> {
        let a = self.actor;
        flags(self.ram, a + FLAGS, 0, 0x200010)?;
        actions::anchor(self.ram, a, projection)?;
        self.play(155, 12)?;
        let mut p = self.ram.read::<[f32; 4]>(a + TARGET)?;
        self.ram.write(a + TARGET_HEIGHT, bytes_of(&p[1]))?;
        let yaw = self.ram.read::<f32>(a + YAW)?;
        p[0] += yaw.sin() * 30.;
        p[2] += yaw.cos() * 30.;
        self.ram.write(a + TARGET, bytes_of(&p))?;
        let (dir, w) = self.pull_direction()?;
        self.ram
            .write(a + TARGET + 16, bytes_of(&dir.extend(w).to_array()))?;
        let pitch = (-dir.dot(Vec3::Y)).acos();
        self.ram.write(a + GOAL, bytes_of(&[pitch, 0.34906587]))?;
        flags(self.ram, a + STATE, 0, 0x200)?;
        flags(self.ram, a + FLAGS, 0x2000000, 0x40000)?;
        let y = self.ram.read::<f32>(a + MODEL + 4)? + 94.;
        self.ram.write(a + MODEL + 4, bytes_of(&y))?;
        self.ram.write(a + PULL_FRAMES, &[0; 2])?;
        self.phase(1)
    }

    fn pitch_up(&mut self) -> Result<()> {
        let a = self.actor;
        let [goal, step] = self.ram.read::<[f32; 2]>(a + GOAL)?;
        let mut pitch = self.ram.read::<f32>(a + PITCH)? + step;
        self.ram.write(a + TURN_STEP, bytes_of(&(step * 0.9)))?;
        let y = self.ram.read::<f32>(a + MODEL + 4)? - 20.;
        self.ram.write(a + MODEL + 4, bytes_of(&y))?;
        if pitch >= goal {
            pitch = wrap(goal);
            let yaw = self.ram.read::<f32>(a + YAW)?;
            self.ram.write(a + GOAL, bytes_of(&yaw))?;
            self.phase(2)?;
        }
        self.ram.write(a + PITCH, bytes_of(&pitch))
    }

    fn drop_hook(&mut self) -> Result<bool> {
        let a = self.actor;
        if self.ram.read::<u32>(a + 828)? & 0x800 == 0
            || self.stage.probe(self.ram, self.terrain, a, 70.)?.is_some()
        {
            return Ok(false);
        }
        flags(self.ram, a + COMBAT, 0, 8)?;
        self.play(71, 32)?;
        actions::set(self.ram, a, 32)?;
        self.ram.write(a + PITCH, &[0; 4])?;
        flags(self.ram, a + FLAGS, 0x200000, 0)?;
        let p = self.ram.read(a + CENTER)?;
        self.stage
            .correct_ceiling(self.ram, a, p, false, self.check.bounds)?;
        Ok(true)
    }

    fn arrive(&mut self, height: f32, level: u32) -> Result<()> {
        let a = self.actor;
        flags(self.ram, a + FLAGS, 0xc0, 0)?;
        flags(self.ram, a + COMBAT, 0, 8)?;
        flags(self.ram, a + STATE, 32, 0)?;
        let ground = self.stage.probe(self.ram, self.terrain, a, 50.)?;
        if ground.is_none_or(|d| d < -50.) {
            if !self.grapple(height)? {
                actions::set(self.ram, a, 28)?;
                self.ram.write(a + CAMERA_MODE, bytes_of(&12u32))?;
            }
            flags(self.ram, a + FLAGS, 0x10, 0x40000)?;
            flags(self.ram, a + STATE, 0, 0x200)?;
        } else {
            flags(self.ram, a + STATE, 0x200, 0)?;
            self.ram.write(a + CAMERA_MODE, &[0; 4])?;
            self.play(70, 4)?;
            let phase = self.ram.read::<i16>(a + PHASE)?;
            self.phase(phase.wrapping_add(1))?;
        }
        let pitch = self.ram.read::<f32>(a + PITCH)?;
        self.ram.write(a + GOAL, bytes_of(&[pitch, 0.69813174]))?;
        self.ram.write(a + PRE, bytes_of(&level))?;
        grapple::retire_held(self.ram, a)
    }

    fn travel(&mut self, level: u32) -> Result<()> {
        let a = self.actor;
        let mut frames = self.ram.read::<i16>(a + PULL_FRAMES)?.wrapping_add(1);
        self.ram.write(a + PULL_FRAMES, bytes_of(&frames))?;
        if frames >= 10 && self.drop_hook()? {
            return Ok(());
        }
        let (dir, w) = self.pull_direction()?;
        let step = (dir * 20.).extend(w).to_array();
        let item = self.ram.read::<u32>(a + ITEM)?;
        self.ram.write(item + grapple::STEP, bytes_of(&step))?;
        if self.ram.read::<u32>(a + FLAGS)? & BLOCKED != 0 {
            let yaw = self.face_hook()?;
            let pitch = wrap((-dir.dot(Vec3::Y)).acos());
            self.ram.write(a + PITCH, bytes_of(&pitch))?;
            if wrap(yaw - self.ram.read::<f32>(a + GOAL)?).abs() > std::f32::consts::FRAC_PI_6 {
                frames = 5000;
            }
            frames = frames.wrapping_add(1);
            self.ram.write(a + PULL_FRAMES, bytes_of(&frames))?;
        }
        if self.ram.read::<u32>(a + COMBAT)? & 0x2000000 != 0 || step[1] >= -0.05 || frames > 120 {
            flags(self.ram, a + STATE, 32, 0)?;
            flags(self.ram, a + FLAGS, 0xc0, 0)?;
            actions::set(self.ram, a, 28)?;
            self.ram.write(a + CAMERA_MODE, bytes_of(&12u32))?;
            flags(self.ram, a + STATE, 0, 0x200)?;
            flags(self.ram, a + FLAGS, 0, 0x40000)?;
            flags(self.ram, a + COMBAT, 0, 8)?;
            return grapple::retire_held(self.ram, a);
        }
        strikes::offset(self.ram, a, step)?;
        self.ram.write(a + MODEL + 12, bytes_of(&1f32))?;
        let joint = model::joint(self.ram, a + 160, 4)?;
        let height = self.ram.read::<f32>(a + TARGET_HEIGHT)?;
        if height >= joint.y {
            self.arrive(height, level)?;
        }
        Ok(())
    }

    pub(in crate::actors::movement) fn pull(&mut self, hooks: u32) -> Result<u32> {
        let hook: Pull = self.ram.read(hooks)?;
        let a = self.actor;
        let phase = self.ram.read::<i16>(a + PHASE)?;
        match (hook.resume, phase) {
            (0, 0) => {
                self.raise_hook()?;
                return Ok(1);
            }
            (1, _) => self.start_pull(hook.projection)?,
            (0, 1) => self.pitch_up()?,
            (0, 2) if self.ram.read::<u32>(a + FLAGS)? & 4 == 0 => {
                flags(self.ram, a + FLAGS, 0x60000, 0x100000)?;
                self.phase(3)?;
                self.ram.write(a + PULL_FRAMES, &[0; 2])?;
                if self.number != 4 {
                    let offset = self.ram.read::<f32>(a + GOAL)?.sin() * 30.;
                    fall::start(self.ram, a, offset, offset)?;
                    self.ram.write(a + POST, bytes_of(&hook.advance))?;
                }
            }
            (0, 3 | 4) => {
                if phase == 3
                    && self.ram.read::<f32>(a + 872)? > self.ram.read::<f32>(self.camera()? + 68)?
                {
                    flags(self.ram, a + FLAGS, 0x2000080, 0)?;
                    self.phase(4)?;
                }
                self.travel(hook.level)?;
            }
            (0, 5) if self.ram.read::<u32>(a + FLAGS)? & 8 != 0 => {
                flags(self.ram, a + FLAGS, 0x200000, 0)?;
                self.ram.write(a + PITCH, &[0; 4])?;
                self.finish_action(10)?;
            }
            _ => {}
        }
        Ok(0)
    }
}
