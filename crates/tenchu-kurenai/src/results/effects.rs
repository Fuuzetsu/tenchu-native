//! Result particles share the gameplay RNG with the item lottery.
use crate::{math::wrap, random::Random};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default)]
pub struct Letter {
    pub vertical: bool,
    pub glyph: i32,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub alpha: f32,
    dx: f32,
    dy: f32,
    speed: f32,
    zoom: f32,
}

impl Letter {
    pub(super) fn tick(&mut self, rng: &mut Random, timer: &mut impl FnMut() -> u16) {
        if self.alpha == 0. && self.speed == 0. {
            self.scale = rng.fraction(timer()) * 0.4 + 0.1;
            self.speed = rng.fraction(timer()) * 2.5 + 0.8;
            self.zoom = rng.fraction(timer()) * 0.008 + 1.004;
            self.vertical = rng.integer(10, timer()) > 4;
            self.glyph = (rng.integer(100, timer()) & 7) * 32;
            if self.vertical {
                self.dx = 0.;
                self.x = rng.fraction(timer()) * 480.;
                if rng.integer(10, timer()) & 1 != 0 {
                    self.y = rng.fraction(timer()) * 128. + 256.;
                    self.dy = -(rng.fraction(timer()) + 0.2);
                } else {
                    self.y = -(rng.fraction(timer()) * 128. + 32.);
                    self.dy = rng.fraction(timer()) + 0.2;
                }
            } else {
                self.dy = 0.;
                self.y = rng.fraction(timer()) * 224.;
                if rng.integer(10, timer()) & 1 != 0 {
                    self.x = -rng.fraction(timer()) * 256.;
                    self.dx = rng.fraction(timer()) * 2. + 0.3;
                } else {
                    self.x = rng.fraction(timer()) * 256. + 512.;
                    self.dx = -(rng.fraction(timer()) * 2. + 0.3);
                }
            }
        }
        self.alpha += self.speed;
        self.x += self.dx;
        self.y += self.dy;
        self.scale *= self.zoom;
        if self.alpha >= 128. {
            self.alpha = 128.;
            self.speed = -(rng.fraction(timer()) + 1.0);
        } else if self.alpha < 0. {
            self.alpha = 0.;
            self.speed = 0.;
        }
    }
}

#[derive(Debug, Default)]
pub struct Leaf {
    pub visible: bool,
    pub position: [f32; 2],
    pub rotation: [f32; 2],
    pub scale: f32,
    velocity: [f32; 2],
    spin: [f32; 2],
    delay: i32,
}

impl Leaf {
    pub(super) fn new(delay: i32) -> Self {
        Self {
            delay,
            ..Self::default()
        }
    }

    pub(super) fn tick(&mut self, rng: &mut Random, timer: &mut impl FnMut() -> u16) {
        self.visible = false;
        if self.delay > 0 {
            self.delay -= 1;
            if self.delay == 0 {
                self.position = [
                    128. * rng.fraction(timer()) - 64.,
                    -20. * rng.fraction(timer()) - 10.,
                ];
                self.velocity = [
                    0.3 + 1.5 * rng.fraction(timer()),
                    0.5 + rng.fraction(timer()),
                ];
                self.rotation = [0., PI * (2. * rng.fraction(timer()))];
                self.spin = [2., 4.].map(|s| s * ((PI / 180.) * (rng.fraction(timer()) - 0.5)));
                self.scale = 1. + 1.5 * rng.fraction(timer());
            }
            return;
        }
        self.position[0] += self.velocity[0];
        self.position[1] += self.velocity[1];
        self.velocity[1] += 0.004;
        self.velocity[0] += 0.02 * rng.fraction(timer());
        if self.position[0] > 640. || self.position[1] > 576. {
            self.delay = rng.integer(60, timer());
            return;
        }
        self.rotation[0] = wrap(self.rotation[0] + self.spin[0]);
        self.rotation[1] = wrap(self.rotation[1] + self.spin[1]);
        self.visible = true;
    }
}

use crate::particles::Particle;
use crate::particles::render::menu::Layer;
use glam::Vec3;
use tenchu_assets::kurenai::save::ResultTables;

#[derive(Debug)]
pub struct MonzenEffect {
    pub kind: u16,
    pub particle: Particle,
    pub flare: f32,
    anchor: Vec3,
    sample: Option<Particle>,
    origin: usize,
    elapsed: i32,
    dim: bool,
}

impl MonzenEffect {
    pub(super) fn stage() -> Vec<Self> {
        // CreateStageEffect allocates one sun and two torches. Equal
        // priority tasks execute in reverse creation order.
        let mut stage = Vec::with_capacity(9);
        for (origin, kind) in [
            (0, 62),
            (1, 118),
            (1, 214),
            (1, 214),
            (1, 214),
            (2, 118),
            (2, 214),
            (2, 214),
            (2, 214),
        ] {
            stage.push(Self {
                kind,
                origin,
                particle: Particle::default(),
                elapsed: 0,
                flare: 0.,
                anchor: Vec3::ZERO,
                sample: None,
                dim: false,
            });
        }
        stage.reverse();
        stage
    }

    pub(super) fn tick(
        &mut self,
        data: &ResultTables,
        ok: bool,
        rng: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        let slot = match self.kind {
            62 => 0,
            118 => 1,
            _ => 2,
        };
        let recipe = &data.monzen_effects[slot];
        self.anchor = data.monzen_origins[self.origin].into();
        let p = &mut self.particle;
        self.sample = (p.life != 0).then(|| p.clone());
        if p.life != 0 {
            p.monzen(self.kind, recipe, &mut self.dim);
            if self.kind == 62 {
                if ok {
                    self.elapsed = 340;
                }
                self.elapsed = self.elapsed.wrapping_add(1);
                self.flare = match self.elapsed {
                    150..=169 => (170 - self.elapsed) as f32 / 20.,
                    170..=330 => 0.,
                    331..=350 => (self.elapsed - 330) as f32 / 20.,
                    _ => 1.,
                };
            }
            p.life -= 1;
        }
        if p.life == 0 {
            self.dim = false;
            p.sample(self.kind, recipe, false, rng, timer);
            p.position += self.anchor;
        }
    }

    pub(super) fn layer(&self) -> Option<Layer<'_>> {
        if self.kind == 62 {
            (self.flare != 0.).then_some(Layer::Sun(self.anchor, self.flare))
        } else {
            Some(Layer::Samples(
                self.kind,
                self.anchor,
                std::slice::from_ref(self.sample.as_ref()?),
            ))
        }
    }
}
