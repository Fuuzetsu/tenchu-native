use super::*;

type Point = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Orbit {
    step: u32,
    scene: u32,
    coast: i32,
    reserved: u32,
    stop: f32,
    angle: f32,
    speed: f32,
    unused: u32,
    target: Point,
    start: Point,
    end: Point,
    middle: Point,
    center: Point,
    eye: Point,
    destination: Point,
}

impl Orbit {
    fn setup(&mut self) {
        self.eye = self.start;
        self.destination = self.end;
        self.middle = std::array::from_fn(|i| (self.start[i] + self.end[i]) / 2.);
        let slope = -(self.end[2] - self.start[2]) / (self.end[1] - self.start[1]);
        self.center = [
            -12.,
            (self.start[2] - self.middle[2]) * slope + self.middle[1],
            self.start[2],
            1.,
        ];
        let radius = self.start[1] - self.center[1];
        // The original walks back from the first whole degree past the end.
        let mut theta = 0.;
        for degrees in 90..270 {
            theta = degrees as f32 * 0.017_453_292;
            if self.end[1] > self.center[1] + theta.sin() * radius {
                break;
            }
        }
        while self.center[1] + theta.sin() * radius < self.end[1] {
            theta -= 0.000_000_15;
        }
        self.stop = theta * 57.295_776;
        self.coast = ((self.stop - 90.) / self.speed) as i32 - 120;
        self.angle = 90.;
        self.step = 1;
    }
    fn advance(&mut self) {
        let theta = self.angle * 0.017_453_292;
        let radius = self.start[1] - self.center[1];
        self.eye = [
            12.,
            theta.sin() * radius + self.center[1],
            theta.cos() * radius + self.center[2],
            1.,
        ];
        self.coast -= 1;
        if self.coast < 0 && self.speed > 0.0001 {
            self.speed -= self.speed / 130.;
        }
        self.angle += self.speed;
        if self.angle >= self.stop {
            self.step = 2;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Flowers {
    step: u32,
    scene: u32,
    angle: f32,
    reserved: u32,
    delay: i32,
    start: Point,
    target: Point,
    eye: Point,
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn look(&mut self, eye: Point, target: Point) -> Result<()> {
        self.ram.write(self.frame.camera + 64, bytes_of(&target))?;
        self.ram.write(self.frame.camera, bytes_of(&eye))
    }
    pub(super) fn start_orbit(&mut self) -> Result<u32> {
        let orbit = Orbit {
            scene: self.task,
            start: [12., -90., -136., 1.],
            end: [12., -333., -806., 1.],
            target: [12., -83., 0., 1.],
            speed: 0.1,
            ..Orbit::zeroed()
        };
        let id = self.child(3, *b"G1ca", 128, 176)?;
        self.ram.write(id + 32, bytes_of(&orbit))?;
        self.look(orbit.eye, orbit.target)?;
        Ok(id)
    }
    pub(super) fn orbit(&mut self) -> Result<()> {
        let mut shot: Orbit = self.ram.read(self.task + 32)?;
        if self.ram.read::<u8>(shot.scene + FINISHED)? != 0 {
            return Tasks::destroy(self.ram, self.task);
        }
        if shot.step == 0 {
            shot.setup();
        } else if shot.step == 1 {
            shot.advance();
            self.look(shot.eye, shot.target)?;
        }
        self.ram.write(self.task + 32, bytes_of(&shot))
    }
    pub(super) fn start_flowers(&mut self) -> Result<()> {
        let eye = [0., -815., 0., 1.];
        let shot = Flowers {
            scene: self.task,
            eye,
            start: eye,
            target: [0., -1015., 1., 1.],
            ..Flowers::zeroed()
        };
        let id = self.child(4, *b"cam2", 8, 100)?;
        self.ram.write(id + 32, bytes_of(&shot))?;
        self.look(eye, eye)
    }
    pub(super) fn flower_camera(&mut self) -> Result<u32> {
        let mut shot: Flowers = self.ram.read(self.task + 32)?;
        if self.ram.read::<u8>(shot.scene + FINISHED)? != 0 {
            Tasks::destroy(self.ram, self.task)?;
            return Ok(0);
        }
        let mut spawn = 0;
        if shot.step == 0 {
            spawn = shot.scene;
            shot.delay = 3;
            shot.step = 1;
        }
        if shot.step == 1 {
            shot.delay -= 1;
            if shot.delay == 0 {
                bits(self.ram, shot.scene + 60, 0, 1)?;
                shot.step = 10;
            }
        }
        if shot.step == 10 {
            shot.angle += 1.8;
            let angle = crate::math::wrap(shot.angle * 0.017_453_292);
            if shot.angle >= 90. {
                shot.step = 20;
            }
            shot.eye[1] = angle.sin() * 295. + shot.start[1];
            self.look(shot.eye, shot.target)?;
        } else if shot.step == 20 && self.ram.read::<u32>(shot.scene + 60)? & 2 != 0 {
            shot.target = [0., 0., 0., 1.];
            shot.eye = [0., -600., 1., 1.];
            self.look(shot.eye, shot.target)?;
            shot.step = 21;
        }
        self.ram.write(self.task + 32, bytes_of(&shot))?;
        Ok(spawn)
    }
}
