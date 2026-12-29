//! Menu particle tasks use the gameplay recipes and registers, without
//! character lifetimes, world geometry or item handles.
use super::{Particle, Phase, Projection, Recipe, Vec3, render};
use crate::{math::normalized, menu::Tick, player::View, wind::Wind};
use render::menu::Layer;

pub(crate) const LIGHT: Vec3 = Vec3::new(10., -4200., 5000.);

pub(crate) struct Selector {
    pub wind: Wind,
    sun: Task,
    tasks: Vec<Task>,
}

impl Selector {
    pub fn new() -> Self {
        Self {
            wind: Wind::new(0),
            sun: Task::new(61, Vec3::new(10., -2500., 5000.), 0),
            tasks: vec![Task::new(220, LIGHT, 0), Task::new(221, LIGHT, 0)],
        }
    }

    pub fn switch(&mut self, position: Vec3) {
        for i in 0..3 {
            for kind in [222, 223] {
                // efSpecialDelay overwrites the first i*5 delay in case 254.
                self.tasks.push(Task::new(kind, position, i * 20));
            }
        }
    }

    pub fn tick(&mut self, tick: &mut Tick, view: Projection) {
        self.sun.tick(tick, view, self.wind.speed);
        self.tasks.retain(|task| task.phase != Phase::Done);
        for task in self.tasks.iter_mut().rev() {
            task.tick(tick, view, self.wind.speed);
        }
    }

    pub fn layers(&self) -> Vec<Layer<'_>> {
        self.sun
            .layer()
            .into_iter()
            .chain(self.tasks.iter().rev().filter_map(Task::layer))
            .collect()
    }
}

pub(crate) fn option_view() -> Projection {
    Projection::player(
        View {
            eye: Vec3::ZERO,
            target: Vec3::Z,
            ..Default::default()
        },
        450.,
    )
}

pub(crate) struct Task {
    kind: u16,
    origin: Vec3,
    phase: Phase,
    delay: u16,
    particles: Vec<Particle>,
    samples: Vec<Particle>,
}

impl Task {
    fn new(kind: u16, origin: Vec3, delay: u16) -> Self {
        Self {
            kind,
            origin,
            phase: Phase::Init,
            delay,
            particles: Vec::new(),
            samples: Vec::new(),
        }
    }

    pub fn petals() -> Self {
        Self::new(273, Vec3::ZERO, 0)
    }

    pub fn layer(&self) -> Option<Layer<'_>> {
        if self.samples.is_empty() {
            None
        } else if self.kind == 61 {
            Some(Layer::Sun(self.origin, 1.))
        } else {
            Some(Layer::Samples(self.kind, self.origin, &self.samples))
        }
    }

    pub fn tick(&mut self, tick: &mut Tick, view: Projection, wind: Vec3) {
        let kind = self.kind;
        let r = &tick.art.effects[usize::from(kind)];
        let origin = if matches!(kind, 220 | 221) {
            view.eye + normalized(view.target - view.eye) * 400.
        } else {
            self.origin
        };
        self.samples.clear();
        match self.phase {
            Phase::Init => {
                self.phase = Phase::Set;
                return;
            }
            Phase::Set => {
                for index in 0..r.count {
                    let mut p = Particle::default();
                    p.goal.w = 1.;
                    if kind == 273 {
                        p.delay = index as u16 * 25;
                    }
                    setup(&mut p, kind, origin, r, tick);
                    self.particles.push(p);
                }
                self.phase = Phase::Play;
                return;
            }
            Phase::Play => (),
            _ => return,
        }
        self.delay = self.delay.saturating_sub(1);
        if self.delay != 0 {
            return;
        }
        for p in &mut self.particles {
            if p.delay > 0 {
                p.delay -= 1;
                if p.delay == 0 {
                    setup(p, kind, origin, r, tick);
                }
            }
        }
        // tnTaskEffectPause submits all visible samples before any motion.
        self.samples.clone_from(&self.particles);
        for p in &mut self.particles {
            if p.delay != 0 {
                // Only 273 staggers individual particles. Its first inactive
                // slot exits the entire update after the phase prepass.
                return;
            }
            if p.life == 0 {
                continue;
            }
            let active = (matches!(kind, 61 | 273) || view.particle_range(p.position))
                && (r.primitive != 2 || render::attached_visible(view, p, Vec3::ZERO, r));
            if active {
                p.play(kind, r, Vec3::ZERO);
                match kind {
                    61 => p.position += wind * 0.04,
                    220 | 221 => {
                        p.position += wind * (1. + 0.5 * tick.random.fraction((tick.timer)()));
                        if kind == 220 {
                            p.fall(r, view.eye, tick.random, tick.timer);
                        }
                    }
                    222 | 223 => {
                        p.orbit(origin, 0.15);
                        p.velocity *= 0.95;
                    }
                    273 => {
                        p.wander(tick.random, tick.timer);
                        let fraction = p.life as f32 / r.duration[0] as f32;
                        if fraction < 0.2 {
                            p.color[3] = (f32::from(p.color[3]) * (fraction / 0.2)) as u8;
                        }
                    }
                    _ => unreachable!(),
                }
            } else if kind == 61 {
                self.samples.clear();
            }
            p.life -= 1;
            if p.life == 0 && r.repeat {
                setup(p, kind, origin, r, tick);
            }
        }
        if !r.repeat && self.particles.iter().all(|p| p.life == 0) {
            self.phase = Phase::Done;
        }
    }
}

fn setup(p: &mut Particle, kind: u16, origin: Vec3, r: &Recipe, tick: &mut Tick) {
    p.sample(kind, r, false, tick.random, tick.timer);
    p.position += origin;
    match kind {
        220 => p.axis = Vec3::ZERO,
        222 | 223 => p.color[3] = 0,
        273 => {
            // Rotating particles store the initial angle in auxiliary.z.
            // The normal-based draw treats XYZ as an axis and W as spin.
            p.axis = Vec3::Z * p.angle;
            p.angle = 0.;
            p.goal.w = 0.;
        }
        _ => (),
    }
}
