//! Ayame's five flowers. The leading flower cues the camera change, the
//! other four play keyed paths. Contact and wave emission run in task order.
mod fall;
mod float;
use super::*;
use crate::{
    math::{Matrix, wrap},
    random::Random,
};
use std::f32::consts::PI;

const RAD: f32 = 0.017_453_292;
const DEG: f32 = 57.295_776;
const MODEL: u32 = 388;
const SPREAD: u32 = 0;
const SPIRAL: u32 = 1;
const DESCEND: u32 = 2;
const PATH: u32 = 3;
const FLOAT: u32 = 4;
const REMOVE: u32 = 5;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Flower {
    scene: u32,
    index: u32,
    path: u32,
    action: u32,
    step: u32,
    position: [f32; 4],
    rotation: [f32; 4],
    angle: f32,
    phase: f32,
    speed: f32,
    orbit_speed: f32,
    span: f32,
    radius: f32,
    old_radius: f32,
    offset: f32,
    timer: i32,
    duration: i32,
    contact: u32,
    key: u32,
    start: [f32; 4],
    delta: [f32; 3],
    path_angle: f32,
    tumble: [f32; 3],
    tumble_time: [i32; 3],
    drift: [f32; 3],
    spin: f32,
    turn: f32,
    tilt: [f32; 3],
    target: [f32; 3],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Wave {
    scene: u32,
    flower: u32,
    preset: u32,
    delay: i32,
    follow: u32,
    done: u32,
    x: f32,
    z: f32,
}

impl Flower {
    fn new(scene: u32, index: u32, path: u32, heading: f32, rng: &mut Random) -> Self {
        let radius = rng.unit() * 3. + 17.;
        let direction = index as f32 * 72. + rng.unit() * 30.;
        let angle = wrap((heading + direction) * RAD);
        let mut flower = Self {
            scene,
            index,
            path,
            radius,
            angle,
            position: [0., -970., 0., 1.],
            rotation: [0., angle, 0., 1.],
            ..Self::zeroed()
        };
        flower.place();
        for i in 0..3 {
            flower.tumble[i] = (rng.unit() * 12. - 6.) * RAD;
            flower.tumble_time[i] = rng.below(20) + 4;
        }
        flower
    }
    fn place(&mut self) {
        self.position[0] = self.angle.cos() * self.radius;
        self.position[2] = self.angle.sin() * self.radius;
    }
    fn tumble(&mut self, rng: &mut Random) {
        for i in 0..3 {
            self.tumble_time[i] -= 1;
            if self.tumble_time[i] < 0 {
                self.tumble[i] = (rng.unit() - 0.5) * 12. * RAD;
                self.tumble_time[i] = rng.below(20) + 4;
            }
            self.rotation[i] = wrap(self.rotation[i] + self.tumble[i]);
        }
    }
    fn switch(&mut self, action: u32) {
        self.action = action;
        self.step = 0;
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn spawn_flowers(&mut self, scene: u32) -> Result<()> {
        let heading = self.host.rng.unit() * 360.;
        for (i, path) in [0, 5, 7, 8, 9].into_iter().enumerate() {
            let id = self.child(12, *b"flwr", 0x2000 + i as i16, MODEL + 408)?;
            let flower = Flower::new(scene, i as u32, path, heading, &mut self.host.rng);
            self.ram.write(id + 32, bytes_of(&flower))?;
            let path = self.ram.read(self.frame.files + 490 * 4)?;
            let model = id + MODEL;
            self.host.request(
                self.ram,
                op::InitFileProp,
                [model, self.frame.device, path, 0],
            )?;
            self.host
                .request(self.ram, op::BaseMotion, [model, self.frame.motion, 0, 0])?;
            self.ram.write(scene + 76 + i as u32 * 4, bytes_of(&id))?;
        }
        Ok(())
    }

    fn draw_flower(&mut self, f: &Flower) -> Result<()> {
        let model = self.task + MODEL;
        crate::model::submit::lights(self.ram, model, [1, 2, 0, 0, 0])?;
        self.ram.write(model + 112, bytes_of(&f.position))?;
        self.ram.write(model + 128, bytes_of(&f.rotation))?;
        self.advance(model)?;
        let mut transform: Matrix = self.ram.read(model + 288)?;
        for row in &mut transform[..3] {
            for v in &mut row[..3] {
                *v *= 12.;
            }
        }
        self.ram.write(model + 288, bytes_of(&transform))?;
        self.host
            .request(self.ram, op::ResetJoints, [model, 0, 0, 0])?;
        self.ram.write(model + 144, bytes_of(&f.position))?;
        self.draw(model, 0x1002, false)
    }

    pub(super) fn flower(&mut self) -> Result<()> {
        let mut f: Flower = self.ram.read(self.task + 32)?;
        if f.action == REMOVE {
            if f.step != 0 {
                self.drop_model(self.task + MODEL)?;
                return Tasks::destroy(self.ram, self.task);
            }
            f.step = 1;
        } else if self.ram.read::<u8>(f.scene + FINISHED)? != 0 {
            f.switch(REMOVE);
        } else {
            match f.action {
                SPREAD => f.spread(
                    &mut self.host.rng,
                    self.ram.read::<u32>(f.scene + 60)? & 1 != 0,
                ),
                SPIRAL => {
                    if f.spiral() {
                        bits(self.ram, f.scene + 60, 0, 2)?;
                    }
                }
                DESCEND => f.descend(&mut self.host.rng),
                PATH => f.follow(
                    &self.host.files.hud.defeat.paths[f.path as usize],
                    &mut self.host.rng,
                )?,
                FLOAT => self.float(&mut f)?,
                _ => return Err("Invalid RFD flower action".into()),
            }
            self.draw_flower(&f)?;
        }
        self.ram.write(self.task + 32, bytes_of(&f))
    }

    fn splash(
        &mut self,
        scene: u32,
        preset: u32,
        delay: i32,
        [x, _, z, _]: [f32; 4],
    ) -> Result<()> {
        let wave = Wave {
            scene,
            flower: self.task,
            preset,
            delay,
            follow: u32::from(delay != 0),
            done: 0,
            x,
            z,
        };
        let id = self.child(13, *b"wave", 0x1500, 64)?;
        self.ram.write(id + 32, bytes_of(&wave))
    }

    pub(super) fn wave(&mut self) -> Result<()> {
        let mut wave: Wave = self.ram.read(self.task + 32)?;
        if wave.done != 0 || self.ram.read::<u8>(wave.scene + FINISHED)? != 0 {
            return Tasks::destroy(self.ram, self.task);
        }
        wave.delay -= 1;
        if wave.delay <= 0 {
            if wave.follow != 0 {
                let f: Flower = self.ram.read(wave.flower + 32)?;
                wave.x = f.position[0];
                wave.z = f.position[2];
            }
            let column = (wave.x / 4.) as i32 + 32;
            let row = 32 - (wave.z / 4.) as i32;
            if (0..64).contains(&column) && (0..64).contains(&row) {
                let [length, amplitude, period, speed, decay] =
                    self.host.files.hud.defeat.waves[wave.preset as usize];
                self.ram.write(
                    wave.scene + 112,
                    bytes_of(&[
                        column as u32,
                        row as u32,
                        amplitude,
                        period,
                        length,
                        speed,
                        decay,
                    ]),
                )?;
                bits(self.ram, wave.scene + 60, 0, 0x10000)?;
            }
            wave.done = 1;
        }
        self.ram.write(self.task + 32, bytes_of(&wave))
    }
}
