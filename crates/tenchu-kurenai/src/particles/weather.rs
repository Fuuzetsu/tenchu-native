//! CreateEffect adds the camera-relative emitters before the ordinary
//! gameplay tasks at priority 23000. Each emitter renews even off screen.
use super::{Particle, Recipe, Scene, Step, Vec3, render};
use crate::{
    math::normalized,
    motion::transform,
    player::Player,
    projection::Projection,
    random::{Random, khaos},
    wind::Wind,
};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Weather {
    tasks: Vec<Task>,
    partner: Vec<Task>,
    phase: u8,
    pub(super) fields: u32,
}

#[derive(Clone, Copy)]
struct Camera<'a> {
    view: &'a Projection,
    player: &'a Player,
    wind: &'a Wind,
    second: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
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
        let valid = |tasks: &[Task]| {
            tasks.len() == live.tasks.len()
                && tasks.iter().zip(&live.tasks).all(|(task, other)| {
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
        };
        self.phase <= 2 && valid(&self.tasks) && (self.partner.is_empty() || valid(&self.partner))
    }

    pub(super) fn frames(
        &self,
        paused: bool,
        second: bool,
    ) -> impl Iterator<Item = (u16, Vec3, &[Particle])> {
        let tasks = if second { &self.partner } else { &self.tasks };
        tasks.iter().rev().filter(|t| t.visible).map(move |t| {
            let particles = if paused { &t.particles } else { &t.samples };
            (t.kind, t.parent, particles.as_slice())
        })
    }

    pub(super) fn tick(&mut self, ctx: &mut Step, scene: Scene<'_>) {
        self.fields = self.fields.wrapping_add(1);
        let wind = &scene.display.wind;
        let main = Camera {
            player: scene.player,
            view: &ctx.projection,
            wind,
            second: false,
        };
        let second = scene
            .partner
            .zip(scene.partner_view.as_ref())
            .map(|(p, view)| Camera {
                player: p,
                view,
                wind,
                second: true,
            });
        if second.is_none() {
            self.partner.clear();
        } else if self.partner.is_empty() {
            // At a rejoin the camera starts in the existing weather field.
            self.partner.clone_from(&self.tasks);
        }

        // The secondary camera reuses each fresh source sample. Leaf motion
        // can make extra draws when only P2 sees that leaf. Fork once per
        // tick and hold the latest weather COUNT for these local calls.
        let mut local = *ctx.random;
        let mut count = 0;
        for (index, task) in self.tasks.iter_mut().enumerate().rev() {
            let r = &ctx.recipes[usize::from(task.kind)];
            let active = task.prepare(self.phase, r, main.player);
            let mut other = self
                .partner
                .get_mut(index)
                .zip(second)
                .and_then(|(t, c)| t.prepare(self.phase, r, c.player).then_some((t, c)));
            for i in 0..r.count.min(16) {
                let mut timer = || {
                    count = (ctx.timer)();
                    count
                };
                let renew = active && task.advance(i, r, main, ctx.random, &mut timer);
                if renew {
                    task.particles[i].sample(task.kind, r, false, ctx.random, &mut timer);
                }
                if let Some((t, c)) = &mut other
                    && t.advance(i, r, *c, &mut local, &mut || count)
                {
                    let p = &mut t.particles[i];
                    if renew {
                        let goal = p.goal;
                        p.clone_from(&task.particles[i]);
                        p.goal = goal;
                    } else {
                        // Bone rain can end for one actor before the other.
                        p.sample(t.kind, r, false, &mut local, &mut || count);
                    }
                    t.place(i, r, *c, &ctx.ground, ctx.stage);
                }
                if renew {
                    task.place(i, r, main, &ctx.ground, ctx.stage);
                }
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

impl Task {
    fn prepare(&mut self, phase: u8, r: &Recipe, player: &Player) -> bool {
        if self.disabled {
            return false;
        }
        if self.kind == 268 {
            if phase != 1 && player.actor.action_flags2 & 0x801000000 != 0 {
                self.disabled = true;
                self.visible = false;
                self.particles.clear();
                self.samples.clear();
                return false;
            }
            self.parent = player.model.bone_position(usize::from(self.bone));
        }
        match phase {
            0 => return false,
            1 => self.particles.resize_with(r.count.min(16), || {
                let mut p = Particle::default();
                p.goal = glam::Vec4::W;
                p
            }),
            _ => {
                self.visible = visible(self.kind, player.actor.stage_position);
                if self.visible {
                    self.samples.clone_from(&self.particles);
                } else {
                    self.samples.clear();
                }
            }
        }
        true
    }

    fn place(
        &mut self,
        index: usize,
        r: &Recipe,
        camera: Camera<'_>,
        ground: &crate::ground::Ground<'_>,
        stage: &crate::Stage,
    ) {
        let p = &mut self.particles[index];
        let kind = self.kind;
        let player = camera.player;
        if kind == 268 {
            let matrix = player.model.bone(usize::from(self.bone));
            p.position = transform(matrix, p.position.extend(0.)).truncate();
            return;
        }
        let mut direction = camera.view.target - camera.view.eye;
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
        let center = camera.view.eye + normalized(direction) * distance;
        p.position += center;
        p.previous = p.position;
        p.axis = Vec3::ZERO;
        match kind {
            145 => p.position.y = ground.rain_height(p.position).y - 1.5,
            146 | 147 => {
                for i in [0, 2] {
                    let low = r.position.minimum[i];
                    p.position[i] =
                        center[i] + low + khaos(&mut self.seed) * (r.position.maximum[i] - low);
                }
                p.position.y = ground.height(p.position).y - 10.;
                if stage.attributes[usize::from(player.actor.ground_type)] != 2 {
                    p.position = Vec3::ZERO;
                }
            }
            _ => (),
        }
    }

    /// Return true on the initial sample and at the end of each lifetime.
    fn advance(
        &mut self,
        index: usize,
        r: &Recipe,
        camera: Camera<'_>,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) -> bool {
        let kind = self.kind;
        let p = &mut self.particles[index];
        if p.life == 0 {
            return true;
        }
        let active = self.visible
            && (matches!(kind, 253 | 268) || camera.view.particle_range(p.position))
            && (!matches!(r.primitive, 2 | 29)
                || render::attached_visible(*camera.view, p, self.parent, r));
        if active {
            p.play(kind, r, Vec3::ZERO);
            let wind = match kind {
                146 | 147 | 268 => 0.,
                143 | 144 => 7.,
                134 | 135 | 202 | 203 => 0.3 + (0.4 - 0.3) * random.fraction(timer()),
                25 | 136 | 137 => 0.2,
                131 => 0.08,
                _ => 0.04,
            };
            if wind != 0. {
                p.position += camera.wind.at_camera(p.position, camera.second) * wind;
            }
            if matches!(kind, 134..=137 | 202 | 203) {
                p.fall(r, camera.view.eye, random, timer);
            }
            if kind == 104 {
                p.velocity *= 0.98;
            }
        }
        p.life -= 1;
        p.life <= 0
    }
}
