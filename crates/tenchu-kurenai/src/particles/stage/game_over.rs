//! Continue step 102 creates twenty pairs in task order. Both tasks
//! in a pair use the same private Khaos seed and a fixed 450-unit lens.
use super::{Display, Particle, Recipe, Step, Vec3, layers};
use crate::{game::Request, particles::screen, random::khaos};
use tenchu_assets::kurenai::ui::{Blend, Quad};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct GameOver {
    tasks: Vec<Task>,
    setup: bool,
    pub(super) quads: Vec<Quad>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Task {
    slot: u8,
    kind: u16,
    delay: u16,
    seed: u32,
    pair: [Particle; 2],
}

impl GameOver {
    pub(super) fn compatible(&self) -> bool {
        if self.tasks.is_empty() {
            return !self.setup && self.quads.is_empty();
        }
        self.quads.len() <= 80
            && self.tasks.len() == 40
            && self.tasks.iter().enumerate().all(|(index, task)| {
                usize::from(task.slot) == index / 2
                    && task.kind == [130, 102][index % 2]
                    && task.delay <= u16::from(task.slot) * 26
            })
    }

    pub(super) fn tick(&mut self, requests: &[Request], ctx: &mut Step, display: Option<&Display>) {
        self.quads.clear();
        if requests.contains(&Request::KillGameOver) {
            self.tasks.clear();
            self.setup = false;
            return;
        }
        if self.tasks.is_empty() {
            if requests.contains(&Request::GameOverEffect) {
                for slot in 0..20u8 {
                    for kind in layers::layers(39, 0) {
                        self.tasks.push(Task {
                            slot,
                            kind,
                            delay: u16::from(slot) * 26,
                            seed: u32::from(slot) + 1,
                            pair: Default::default(),
                        });
                    }
                }
                self.setup = true;
            }
            return;
        }
        for task in self.tasks.iter_mut().rev() {
            let r = &ctx.recipes[usize::from(task.kind)];
            if self.setup {
                for p in &mut task.pair {
                    initialize(p, task.kind, task.slot, &mut task.seed, r, ctx);
                }
                continue;
            }
            task.delay = task.delay.saturating_sub(1);
            if task.delay != 0 {
                continue;
            }
            let page = usize::from(r.environment);
            for p in &task.pair {
                let quad = if task.kind == 102 {
                    screen::rotated(p, r, page, Blend::Add)
                } else {
                    screen::normal(p, r, page, Blend::Add)
                };
                self.quads.extend(quad);
            }
            for p in &mut task.pair {
                p.play(task.kind, r, Vec3::ZERO);
                let wind = display.map_or(ctx.wind, |d| d.wind.at(p.position));
                p.position += wind * 0.04;
                if task.kind == 130 {
                    p.wander(ctx.random, ctx.timer);
                }
                p.velocity.y = r.velocity.minimum[1]
                    + (r.velocity.maximum[1] - r.velocity.minimum[1]) * khaos(&mut task.seed);
                p.life -= 1;
                if p.life <= 0 {
                    initialize(p, task.kind, task.slot, &mut task.seed, r, ctx);
                }
            }
        }
        self.setup = false;
    }
}

fn initialize(p: &mut Particle, kind: u16, slot: u8, seed: &mut u32, r: &Recipe, ctx: &mut Step) {
    // The duration, position and velocity overrides happen after ordinary
    // animation setup and leave the original size and material clocks intact.
    p.sample(kind, r, false, ctx.random, ctx.timer);
    *seed = seed.wrapping_mul(u32::from(slot) + 1);
    p.life = (r.duration[0] as f32 + khaos(seed) * (r.duration[1] - r.duration[0]) as f32) as i32;
    let mut sample = |range: &tenchu_assets::kurenai::effects::Range| {
        Vec3::from_array(std::array::from_fn(|i| {
            range.minimum[i] + khaos(seed) * (range.maximum[i] - range.minimum[i])
        }))
    };
    p.position = sample(&r.position);
    p.velocity = sample(&r.velocity);
    p.axis = Vec3::ZERO;
    p.goal.w = 0.;
}
