//! Stage 3 screens and transom. The timers advance only while the event
//! is playing, including a random delay before each screen starts to fall.
use super::*;
use glam::Vec4;

const PANEL: u32 = 32;
const FLOOR: u32 = 440;
const VELOCITY: u32 = 444;
const SPIN: u32 = 460;
const YAW: u32 = 476;
const TIMER: u32 = 480;
const PHASE: u32 = 482;
const ROTATION: u32 = 128;

impl<S: ReadAt> Props<'_, '_, S> {
    pub(super) fn create_panel(&mut self, kind: u32, position: u32) -> Result<u32> {
        let (label, file) = if kind == TRANSOM {
            (*b"ranm", 322)
        } else {
            (*b"husm", 313)
        };
        let t = self.task(label, 484, self.s.update, self.s.alternate, 17)?;
        self.load(t + PANEL, file)?;
        let at = self.ram.read::<[f32; 4]>(position)?;
        self.ram.write(t + PANEL + POSITION, bytes_of(&at))?;
        let delay = if kind == TRANSOM {
            0
        } else {
            self.host.rng.below(20) as i16
        };
        self.ram.write(t + TIMER, bytes_of(&[delay + 100, 0]))?;
        Ok(t)
    }
    fn shake(&mut self, at: u32) -> Result<()> {
        for camera in self.s.cameras {
            if camera != 0 {
                self.host
                    .request(self.ram, op::StartShake, [camera, 1, 0, at])?;
            }
        }
        Ok(())
    }
    fn read_vector(&self, addr: u32) -> Result<Vec4> {
        Ok(Vec4::from_array(self.ram.read(addr)?))
    }
    fn vector(&mut self, addr: u32, v: Vec4) -> Result<()> {
        self.ram.write(addr, bytes_of(&v.to_array()))
    }
    fn fall(&mut self, t: u32, kind: u32, clock: i16) -> Result<()> {
        let at = t + PANEL + POSITION;
        let rot = t + PANEL + ROTATION;
        let mut position = self.read_vector(at)?;
        let mut rotation = self.read_vector(rot)?;
        match self.ram.read::<u16>(t + PHASE)? {
            0 if kind == TRANSOM => {
                self.ram.write(t + FLOOR, bytes_of(&(position.y + 200.)))?;
                self.vector(t + VELOCITY, Vec4::ZERO)?;
                let z = (self.host.rng.unit() - 0.5) * 3.3;
                self.vector(t + SPIN, Vec4::new(0., 0., z, 0.))?;
                self.phase(t + PHASE, 1)?;
            }
            0 if clock <= 100 => {
                self.shake(at)?;
                let yaw = self.host.rng.unit() - 0.5;
                self.ram.write(t + FLOOR, bytes_of(&position.y))?;
                self.ram.write(t + YAW, bytes_of(&yaw))?;
                self.ram.write(rot + 4, bytes_of(&yaw))?;
                self.vector(t + VELOCITY, Vec4::new(0., -5., -20., 0.))?;
                self.vector(t + SPIN, Vec4::new(-0.02, -yaw * 0.1, 0., 0.))?;
                self.phase(t + PHASE, 1)?;
            }
            1 => {
                let floor = self.ram.read::<f32>(t + FLOOR)?;
                let mut v = self.read_vector(t + VELOCITY)?;
                let mut spin = self.read_vector(t + SPIN)?;
                if kind == TRANSOM {
                    v.y += 0.1;
                    position += v;
                    if position.y > floor {
                        position.y = floor;
                        v.y *= -0.1;
                    }
                    spin.z *= 0.9;
                    rotation += spin;
                } else {
                    v.z += (self.host.rng.unit() - 0.1) * 0.05;
                    v = (v.truncate() * 0.8).extend(v.w);
                    v.y += 0.2;
                    position += v;
                    if position.y > floor {
                        position.y = floor;
                    }
                    spin.x += 0.004;
                    spin.y *= 0.9;
                    rotation += spin;
                    let start = self.ram.read::<f32>(t + YAW)?;
                    if rotation.x > std::f32::consts::FRAC_PI_2 {
                        rotation.x = std::f32::consts::FRAC_PI_2;
                    }
                    if rotation.y < 0. && start < 0. || rotation.y > 0. && start > 0. {
                        rotation.y = 0.;
                    }
                }
                self.vector(t + VELOCITY, v)?;
                self.vector(at, position)?;
                self.vector(t + SPIN, spin)?;
                self.vector(rot, rotation)?;
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn panel(&mut self, kind: u32, t: u32) -> Result<u32> {
        let model = t + PANEL;
        let clock = self.ram.read::<i16>(t + TIMER)?;
        if kind != SHOW_PANEL && (self.s.end != 0 || clock == 0) {
            self.host
                .request(self.ram, op::DropAppearance, [model, self.s.cloth, 0, 0])?;
            Tasks::destroy(self.ram, t)?;
            return Ok(0);
        }
        if self.s.event != 3 || self.s.mission != 2 {
            return Ok(0);
        }
        if kind != SHOW_PANEL {
            self.fall(t, kind, clock)?;
        }
        if clock >= 40 || clock % 4 >= 2 {
            self.draw(model)?;
        }
        if kind == SHOW_PANEL {
            return Ok(0);
        }
        let left = clock - 1;
        self.ram.write(t + TIMER, bytes_of(&left))?;
        let p = self.read_vector(model + POSITION)?;
        let points = self.s.effects;
        if kind == TRANSOM && left >= 40 && left % 10 == 0 {
            self.vector(points, p - Vec4::X * 450.)?;
            self.vector(points + 16, p + Vec4::X * 450.)?;
            return Ok(if left == 40 { 8 } else { 7 });
        }
        if kind == SLIDING && left == 80 {
            self.vector(points, p + Vec4::new(0., 40., -100., 0.))?;
            self.vector(points + 16, Vec4::Y)?;
            return Ok(6);
        }
        Ok(0)
    }
}
