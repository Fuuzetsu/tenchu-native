//! CreateEffect adds the camera-relative emitters before the ordinary
//! gameplay tasks at priority 23000. Each emitter renews even off screen.
use super::{Particle, Recipe, Step, Vec3, render};
use crate::{math::normalized, motion::transform, player::Player, random::khaos, world::Display};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Weather {
    tasks: Vec<Task>,
    phase: u8,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Task {
    kind: u16,
    bone: u8,
    seed: u32,
    parent: Vec3,
    visible: bool,
    disabled: bool,
    particles: Vec<Particle>,
    samples: Vec<Particle>,
}

impl Weather {
    pub(super) fn new(episode: u8) -> Self {
        let mut pool = Self::default();
        let kinds: &[u16] = match episode {
            0..=2 => &[24, 24, 25, 25, 25, 25, 43, 134, 135],
            3 | 4 => &[131],
            5 | 6 => &[136, 137, 146, 147, 104, 204],
            7..=10 => &[132],
            11 | 12 => &[133, 202, 203],
            13 | 14 | 28 | 37 => &[134, 135, 226, 143, 144, 145, 145, 253],
            _ => &[],
        };
        for &kind in kinds {
            pool.add(kind, 0);
        }
        if matches!(episode, 13 | 14 | 28 | 37) {
            for bone in [10, 13, 14, 17, 18, 21, 24] {
                pool.add(268, bone);
            }
        }
        pool
    }

    fn add(&mut self, kind: u16, bone: u8) {
        self.tasks.push(Task {
            kind,
            bone,
            seed: 1,
            parent: Vec3::ZERO,
            visible: false,
            disabled: false,
            particles: Vec::new(),
            samples: Vec::new(),
        });
    }

    pub(super) fn compatible(&self, live: &Self, recipes: &[Recipe]) -> bool {
        self.phase <= 2
            && self.tasks.len() == live.tasks.len()
            && self.tasks.iter().zip(&live.tasks).all(|(task, other)| {
                let count = if self.phase == 2 && !task.disabled {
                    recipes[usize::from(other.kind)].count.min(16)
                } else {
                    0
                };
                task.kind == other.kind
                    && task.bone == other.bone
                    && (!task.disabled || task.kind == 268)
                    && task.particles.len() == count
                    && (task.samples.is_empty() || task.samples.len() == count)
            })
    }

    pub(super) fn frames(&self, paused: bool) -> impl Iterator<Item = (u16, Vec3, &[Particle])> {
        self.tasks.iter().rev().filter(|t| t.visible).map(move |t| {
            let particles = if paused { &t.particles } else { &t.samples };
            (t.kind, t.parent, particles.as_slice())
        })
    }

    pub(super) fn tick(&mut self, ctx: &mut Step, display: &Display, player: &Player) {
        for task in self.tasks.iter_mut().rev() {
            if task.disabled {
                continue;
            }
            if task.kind == 268 {
                if self.phase != 1 && player.actor.action_flags2 & 0x801000000 != 0 {
                    task.disabled = true;
                    task.visible = false;
                    task.particles.clear();
                    task.samples.clear();
                    continue;
                }
                task.parent = player.model.bone_position(usize::from(task.bone));
            }
            let r = &ctx.recipes[usize::from(task.kind)];
            match self.phase {
                0 => (),
                1 => {
                    for _ in 0..r.count.min(16) {
                        let mut p = Particle::default();
                        p.goal = glam::Vec4::W;
                        initialize(&mut p, task.kind, task.bone, &mut task.seed, r, ctx, player);
                        task.particles.push(p);
                    }
                }
                _ => task.play(ctx, display, player, r),
            }
        }
        self.phase = (self.phase + 1).min(2);
    }
}

fn visible(kind: u16, Vec3 { x, z, .. }: Vec3) -> bool {
    let first = 3300. < x && x < 6000. && -13000. < z && z < -9500.;
    match kind {
        24 | 25 => first,
        134 | 135 => {
            !(first
                || 2200. < x && x < 3000. && -8200. < z && z < -7600.
                || 3000. < x && x < 6700. && -5000. < z && z < -1000.)
        }
        136 | 137 => 0. < x && x < 2600. && -7100. < z && z < -4800.,
        104 | 146 | 147 => !(x < 3500. && z < -4000. || 10700. < x && -2300. < z),
        _ => true,
    }
}

fn initialize(
    p: &mut Particle,
    kind: u16,
    bone: u8,
    seed: &mut u32,
    r: &Recipe,
    ctx: &mut Step,
    player: &Player,
) {
    p.sample(kind, r, false, ctx.random, ctx.timer);
    if kind == 268 {
        let matrix = player.model.bone(usize::from(bone));
        p.position = transform(matrix, p.position.extend(0.)).truncate();
        return;
    }
    let mut direction = ctx.projection.target - ctx.projection.eye;
    let distance = match kind {
        24 | 25 | 43 | 131..=133 | 204 | 226 => 200.,
        104 | 145 => 800.,
        253 => {
            if direction.y > 0. {
                direction.y = 0.;
            }
            5000.
        }
        _ => 400.,
    };
    let center = ctx.projection.eye + normalized(direction) * distance;
    p.position += center;
    p.previous = p.position;
    p.axis = Vec3::ZERO;
    match kind {
        145 => p.position.y = ctx.ground.rain_height(p.position).y - 1.5,
        146 | 147 => {
            for i in [0, 2] {
                let low = r.position.minimum[i];
                p.position[i] = center[i] + low + khaos(seed) * (r.position.maximum[i] - low);
            }
            p.position.y = ctx.ground.height(p.position).y - 10.;
            if ctx.stage.attributes[usize::from(player.actor.ground_type)] != 2 {
                p.position = Vec3::ZERO;
            }
        }
        _ => (),
    }
}

impl Task {
    fn play(&mut self, ctx: &mut Step, display: &Display, player: &Player, r: &Recipe) {
        let kind = self.kind;
        self.visible = visible(kind, player.actor.stage_position);
        if self.visible {
            self.samples.clone_from(&self.particles);
        } else {
            self.samples.clear();
        }
        for p in &mut self.particles {
            let active = self.visible
                && (matches!(kind, 253 | 268) || ctx.projection.particle_range(p.position))
                && (!matches!(r.primitive, 2 | 29)
                    || render::attached_visible(ctx.projection, p, self.parent, r));
            if active {
                p.play(kind, r, Vec3::ZERO);
                let wind = match kind {
                    146 | 147 | 268 => 0.,
                    143 | 144 => 7.,
                    134 | 135 | 202 | 203 => 0.3 + (0.4 - 0.3) * ctx.fraction(),
                    25 | 136 | 137 => 0.2,
                    131 => 0.08,
                    _ => 0.04,
                };
                if wind != 0. {
                    p.position += display.wind.at(p.position) * wind;
                }
                if matches!(kind, 134..=137 | 202 | 203) {
                    p.wander(ctx);
                    let low = r.velocity.minimum[1];
                    p.velocity.y = low + (r.velocity.maximum[1] - low) * ctx.fraction();
                    let distance = (p.position - ctx.projection.eye).with_y(0.).length();
                    if distance > 200. {
                        let alpha = 1. - ((distance - 200.) / 200.).clamp(0., 1.);
                        // A zero multiplier deliberately leaves the source alpha intact.
                        if alpha > 0. {
                            p.color[3] = (f32::from(p.color[3]) * alpha) as u8;
                        }
                    }
                }
                if kind == 104 {
                    p.velocity *= 0.98;
                }
            }
            p.life -= 1;
            if p.life <= 0 {
                initialize(p, kind, self.bone, &mut self.seed, r, ctx, player);
            }
        }
    }
}
