//! Rikimaru's results smoke and the WIND task shared with the rainstorm.
use super::{Random, View};
use crate::{
    effects::{Material, Point},
    math::{self, Matrix},
};
use glam::Vec3;
use tenchu_assets::darkness::ambient::Ambient;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Wind {
    frames: i16,
    target: Vec3,
    velocity: Vec3,
    step: Vec3,
    pub regional: bool,
    region: Option<usize>,
}

impl Wind {
    pub fn new(regional: bool, rng: &mut Random) -> Self {
        let mut wind = Self {
            regional,
            ..Default::default()
        };
        wind.choose(rng);
        wind
    }

    fn choose(&mut self, rng: &mut Random) {
        self.frames = rng.below(100) as i16 + 100;
        self.target = Vec3::new(
            (rng.unit() - 0.5) * 40.,
            rng.unit() * 0.2,
            (rng.unit() - 0.5) * 40.,
        );
        // Later targets add to the previous acceleration.
        for i in 0..3 {
            self.step[i] += if self.target[i] > self.velocity[i] {
                0.2
            } else {
                -0.2
            };
        }
    }

    pub fn advance(&mut self, rng: &mut Random, hero: Option<Vec3>) {
        if !(0..=300).contains(&self.frames) {
            self.frames = 0;
        }
        self.frames -= 1;
        if self.frames < 0 {
            self.choose(rng);
        }
        for i in 0..3 {
            if (self.step[i] > 0. && self.velocity[i] <= self.target[i])
                || (self.step[i] <= 0. && self.velocity[i] >= self.target[i])
            {
                self.velocity[i] += self.step[i];
            }
        }
        self.region = hero.and_then(region);
    }
}

fn region(p: Vec3) -> Option<usize> {
    let limits = [
        [500., 2500., -12000., -10500.],
        [3500., 5000., -11000., -9000.],
        [3500., 5000., -2000., 0.],
        [3500., 4500., -5200., -4200.],
        [4500., 5500., -5200., -4200.],
        [2000., 3500., -6500., -4500.],
        [1500., 3500., -10000., -8000.],
    ];
    limits
        .into_iter()
        .position(|[x0, x1, z0, z1]| p.x > x0 && p.x < x1 && p.z > z0 && p.z < z1)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Particle {
    p: Vec3,
    life: i16,
    delay: i16,
    radius: f32,
}

impl Particle {
    fn reset(y: f32, rng: &mut Random) -> Self {
        let x = (rng.unit() - 0.5) * 300. * 2.;
        let y = rng.unit() * -220. + y - 10.;
        let z = (rng.unit() - 0.5) * 300. * 2.;
        Self {
            p: Vec3::new(x, y, z),
            life: 255,
            delay: rng.below(20) as i16,
            radius: 3.,
        }
    }

    fn advance(&mut self, rng: &mut Random, velocity: Vec3, y: f32) -> bool {
        if self.delay >= 0 {
            self.delay -= 1;
            return false;
        }
        self.life -= 2;
        if self.life < 0 {
            *self = Self::reset(y, rng);
            return false;
        }
        self.p += velocity;
        self.p.y -= 1.;
        for v in [&mut self.p.x, &mut self.p.z] {
            if *v < -300. {
                *v = 300.;
            } else if *v > 300. {
                *v = -300.;
            }
        }
        let height = self.p.y - y;
        if height < -500. {
            self.p.y = y + 10.;
        } else if height > 300. {
            self.p.y = y - 100.;
        }
        if self.radius <= 6. {
            self.radius += 0.2;
        }
        true
    }

    fn draw(&self, view: &mut View) {
        let r = 32. * self.radius;
        let mut world = view.facing(self.p);
        world[3][3] = 1.;
        let points: [Point; 4] = std::array::from_fn(|i| Point {
            position: [[-r, r][i % 2], [-r, r][i / 2], 0.],
            color: 0x18606060,
            uv: [[7., 56.][i % 2] / 256., [199., 247.][i / 2] / 256.],
        });
        let corners = points.map(|v| {
            let [x, y, z] = v.position;
            math::transform(&world, [x, y, z, 1.])
        });
        if let Some(depth) = view.quad_depth4(corners) {
            view.enqueue(depth, Material::Add(44), world, points);
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct SceneSmoke {
    pub wind: u32,
    pub anchor: u32,
    center: Vec3,
    bounds: Option<[f32; 4]>,
    particles: [Particle; 32],
}

impl SceneSmoke {
    pub fn new(anchor: u32, wind: u32, rng: &mut Random) -> Self {
        Self {
            wind,
            anchor,
            center: Vec3::ZERO,
            bounds: None,
            particles: std::array::from_fn(|_| {
                let mut p = Particle::reset(0., rng);
                p.delay = 0;
                p.radius += rng.unit() * 3.;
                p
            }),
        }
    }

    pub fn follow(&mut self, anchor: Vec3, eye: Vec3, yaw: f32) {
        let delta = anchor - eye;
        let distance = if delta.x * delta.x + delta.z * delta.z < 90000. {
            100.
        } else {
            -100.
        };
        self.center = anchor;
        self.center.x += yaw.sin() * distance;
        self.center.z += yaw.cos() * distance;
    }

    pub fn projection(&self, view: Matrix) -> Matrix {
        let mut shift = math::IDENTITY;
        shift[3] = [self.center.x, 0., self.center.z, 1.];
        math::multiply(math::multiply(math::IDENTITY, shift), view)
    }

    pub fn advance(&mut self, view: &mut View, rng: &mut Random, wind: &Wind, ambient: &Ambient) {
        let center = self.center;
        self.bounds = wind.region.map(|i| {
            let [x0, x1, _, z1, z0] = ambient.smoke_regions[i];
            [
                x0 - 100. - center.x,
                x1 + 100. - center.x,
                z0 - 100. - center.z,
                z1 + 100. - center.z,
            ]
        });
        for p in &mut self.particles {
            if p.advance(rng, wind.velocity, center.y) && !hidden(p.p, self.bounds) {
                p.draw(view);
            }
        }
    }

    pub fn redraw(&self, view: &mut View) {
        // This callback ignores the spawn delay and stops after slot 23.
        for p in &self.particles[..24] {
            if !hidden(p.p, self.bounds) {
                p.draw(view);
            }
        }
    }
}

fn hidden(p: Vec3, bounds: Option<[f32; 4]>) -> bool {
    bounds.is_some_and(|[x0, x1, z0, z1]| {
        p.y < -200. && p.y > -700. && p.x > x0 && p.x < x1 && p.z > z0 && p.z < z1
    })
}

#[test]
fn horizontal_wrap_discards_the_excess_and_delay_zero_waits_one_tick() {
    let mut rng = Random(123);
    let mut p = Particle {
        p: Vec3::new(299., -500., -295.),
        life: 255,
        delay: 0,
        radius: 6.,
    };
    let speed = Vec3::new(11., 0., -10.);
    assert!(!p.advance(&mut rng, speed, 0.));
    assert!(p.advance(&mut rng, speed, 0.));
    assert_eq!(p.p, Vec3::new(-300., 10., 300.));
    assert_eq!(p.radius, 6.2);
}
