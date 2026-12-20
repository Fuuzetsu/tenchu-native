//! The three vortices and the falling leaves draw in task order. The
//! removal tick still spends random numbers and may submit a final quad.
use super::*;
use crate::{
    effects::{Frame as Effects, Material, Point},
    math::{self, IDENTITY, Matrix},
    random::Random,
};
use tenchu_assets::darkness::hud::Defeat;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Emitter {
    scene: u32,
    closing: u32,
    phase: u32,
    timer: i32,
    center: [f32; 4],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Leaf {
    owner: u32,
    motion: u32,
    drift: u32,
    position: [f32; 4],
    rotation: [f32; 3],
    height: f32,
    velocity: f32,
    acceleration: f32,
    frames: i32,
    radius: f32,
    angle: f32,
    speed: f32,
    rates: [f32; 3],
    spin: [i32; 3],
}

impl Leaf {
    fn start(owner: u32, mode: u32, rng: &mut Random, art: &Defeat) -> Self {
        let mut leaf = Self {
            owner,
            ..Self::zeroed()
        };
        let [x, y, z] = match mode {
            0 => {
                let x = rng.unit() * 1200. - 400.;
                let z = rng.unit() * 1600. - 700.;
                [x, -(rng.unit() * 50. + 350.), z]
            }
            1 => {
                let x = rng.unit() * 1000. - 300.;
                let z = rng.unit() * 1500. - 700.;
                [x, -(rng.unit() * 200.), z]
            }
            2 => {
                let x = rng.unit() * 100. + 600.;
                let z = -(rng.unit() * 700.);
                [x, -(rng.unit() * 350. + 200.), z]
            }
            _ => [0., (rng.unit() * 200. - 100.) - 300., 0.],
        };
        leaf.position = [x, 0., z, 1.];
        leaf.height = y;
        leaf.drift = match mode {
            0 | 1 => 10,
            2 => 11,
            _ => 0,
        };
        leaf.motion = if leaf.drift == 0 { 10 } else { 20 };
        leaf.radius = if rng.unit() < 0.2 {
            rng.unit() * 140. + 50.
        } else {
            rng.unit() * 120. + 5.
        };
        leaf.angle = rng.unit() * 360.;
        let [base, spread] = art.leaf_speed[(leaf.radius / 10.) as usize];
        leaf.speed = -(rng.unit() * spread + base) * 3.;
        leaf.rotation[0] = std::f32::consts::FRAC_PI_2;
        leaf
    }

    fn advance(&mut self, rng: &mut Random) -> bool {
        if self.drift == 0 {
            self.angle += self.speed;
            if self.angle > 360. {
                self.angle -= 360.;
            } else if self.angle < 0. {
                self.angle += 360.;
            }
        } else {
            self.position[0] -= if self.drift == 10 {
                rng.unit()
            } else {
                rng.unit() * 2. + 2.
            };
            self.position[1] = self.height;
        }
        for i in 0..3 {
            self.spin[i] -= 1;
            if self.spin[i] < 0 {
                self.spin[i] = rng.below(70) + 60;
                self.rates[i] = rng.unit() * 8. - 4.;
            }
            self.rotation[i] = math::wrap(self.rotation[i] + self.rates[i] * 0.017_453_292);
        }
        match self.motion {
            10 => {
                self.velocity = 1.5;
                self.frames = rng.below(20) + 40;
                self.motion = 11;
            }
            20 => {
                self.velocity = rng.unit() * 0.2 + 1.2;
                self.acceleration = -rng.unit() * 0.005;
                self.frames = rng.below(30) + 60;
                self.motion = 21;
            }
            12 | 22 => {
                self.frames = rng.below(10) + 20;
                self.motion += 1;
            }
            _ => {}
        }
        self.frames -= 1;
        if matches!(self.motion, 11 | 21) {
            if self.motion == 21 {
                self.velocity += self.acceleration;
            }
            self.height += self.velocity;
            if self.frames < 0 || self.height > -30. || (self.height > -50. && rng.below(10) < 3) {
                self.motion += 1;
            }
            return false;
        }
        self.velocity -= self.velocity / 12.;
        self.height += self.velocity;
        if self.frames >= 0 {
            return false;
        }
        if self.motion == 13 {
            if self.height > -30. || rng.below(10) < 5 {
                (self.velocity, self.frames) = if rng.below(22) < 5 {
                    (-1.1, rng.below(40) + 60)
                } else {
                    (0.006, rng.below(50) + 80)
                };
                self.motion = 11;
            } else {
                self.motion = 10;
            }
            return false;
        }
        if rng.below(60) < 4 {
            (self.velocity, self.acceleration, self.frames) = if rng.below(30) < 5 {
                (-0.8, rng.unit() * 0.02 - 0.01, rng.below(40) + 40)
            } else {
                (0.012, rng.unit() * 0.01 - 0.005, rng.below(50) + 80)
            };
            self.motion = 21;
        } else {
            self.motion = 20;
        }
        self.height > 5.
    }

    fn quad(&self, art: &Defeat, vortex: Option<Matrix>, view: [f32; 3]) -> [Point; 4] {
        let [x, y, z] = self.rotation;
        let mut basis = math::multiply(
            math::multiply(math::rotation_z(z), math::rotation_y(y)),
            math::rotation_x(x),
        );
        let position = if let Some(world) = vortex {
            basis = math::multiply(basis, world);
            let theta = self.angle * 0.017_453_292;
            [
                theta.cos() * self.radius,
                self.height,
                theta.sin() * self.radius,
                1.,
            ]
        } else {
            self.position
        };
        let mut shift = IDENTITY;
        shift[3] = position;
        let model = math::multiply(basis, shift);
        let face = math::transform(&model, art.leaf_points[4]);
        let side = view[0] * face[0] + view[1] * face[1] + view[2] * face[2];
        std::array::from_fn(|i| {
            let [x, y, z, _] = math::transform(&model, art.leaf_points[i]);
            Point {
                position: [x, -y, z],
                color: if side < 0. { 0x80404040 } else { 0x80101010 },
                uv: [i % 2, i / 2].map(|j| [0.5, 63.5][j] / 256.),
            }
        })
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn start_leaves(&mut self, shot: u32) -> Result<()> {
        let target = self.ram.read::<[f32; 4]>(shot + 64)?;
        for offset in self.host.files.hud.defeat.vortices {
            let mut center = std::array::from_fn(|i| target[i] + offset[i]);
            center[3] = offset[3];
            let job = self.child(9, *b"tumu", 16, 144)?;
            self.ram.write(
                job + 32,
                bytes_of(&Emitter {
                    scene: self.task,
                    center,
                    ..Emitter::zeroed()
                }),
            )?;
        }
        let job = self.child(10, *b"kare", 16, 64)?;
        self.ram.write(
            job + 32,
            bytes_of(&Emitter {
                scene: self.task,
                ..Emitter::zeroed()
            }),
        )
    }
    fn spawn_leaf(&mut self, mode: u32) -> Result<()> {
        let job = self.child(11, *b"leaf", 18, 228)?;
        let state = Leaf::start(
            self.task,
            mode,
            &mut self.host.rng,
            &self.host.files.hud.defeat,
        );
        self.ram.write(job + 32, bytes_of(&state))
    }
    pub(super) fn emitter(&mut self) -> Result<()> {
        let mut e: Emitter = self.ram.read(self.task + 32)?;
        if e.phase == 2 {
            return Tasks::destroy(self.ram, self.task);
        }
        let vortex = self.kind == 9;
        if e.phase == 0 {
            let (count, mode) = if vortex { (80, 5) } else { (100, 1) };
            for _ in 0..count {
                self.spawn_leaf(mode)?;
            }
            e.phase = 1;
            if vortex {
                return self.ram.write(self.task + 32, bytes_of(&e));
            }
        }
        if vortex {
            e.center[0] -= e.center[3];
        }
        if e.closing != 0 {
            e.phase = 2;
        } else {
            e.closing = self.ram.read::<u8>(e.scene + FINISHED)?.into();
            if vortex {
                let mut matrix = IDENTITY;
                matrix[3] = [e.center[0], e.center[1], e.center[2], 1.];
                self.ram.write(self.task + 64, bytes_of(&matrix))?;
            } else {
                e.timer -= 1;
                if e.timer < 0 {
                    e.timer = 3;
                    self.spawn_leaf(0)?;
                    if self.host.rng.below(10) < 6 {
                        self.spawn_leaf(2)?;
                    }
                }
            }
        }
        self.ram.write(self.task + 32, bytes_of(&e))
    }
    pub(super) fn leaf(&mut self) -> Result<()> {
        let mut leaf: Leaf = self.ram.read(self.task + 32)?;
        let remove = leaf.advance(&mut self.host.rng);
        let closing = self.ram.read::<u32>(leaf.owner + 36)? != 0;
        if remove || closing {
            Tasks::destroy(self.ram, self.task)?;
        }
        if closing {
            return Ok(());
        }
        let vortex = if leaf.drift == 0 {
            Some(self.ram.read(leaf.owner + 64)?)
        } else {
            None
        };
        let eye = self.ram.read::<[f32; 3]>(self.frame.camera)?;
        let target = self.ram.read::<[f32; 3]>(self.frame.camera + 64)?;
        let view = std::array::from_fn(|i| target[i] - eye[i]);
        let quad = leaf.quad(&self.host.files.hud.defeat, vortex, view);
        let fx: Effects = self.ram.read(self.frame.effects)?;
        let mut list = fx.view(self.ram, 0)?;
        list.enqueue(0., Material::Alpha(45), IDENTITY, quad);
        fx.append(self.ram, &list)?;
        self.ram.write(self.task + 32, bytes_of(&leaf))
    }
}
